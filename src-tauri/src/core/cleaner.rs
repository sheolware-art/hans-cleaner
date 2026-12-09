use super::guard::Guard;
use super::safefs::{self, DirCache};
use super::scanner::{self, Busy, Context};
use super::targets::{self, Expanded, Strategy, Unit};
use super::{error_code, system, ItemResult, Scope};
use std::collections::HashMap;
use std::fs::Metadata;
use std::io;
use std::path::{Path, PathBuf};

pub const SYSTEM_BACKUP_ROOT: &str = "/var/backups/hans-cleaner";

pub struct CleanOptions {
    pub dry_run: bool,
    pub protect: bool,
    pub backup_root: Option<PathBuf>,
    pub excludes: Vec<PathBuf>,
    pub keep_locales: Vec<String>,
    pub overwrite: bool,
    pub backup_id: Option<String>,
}

pub fn user_backup_root() -> Option<PathBuf> {
    super::home_dir().map(|h| h.join(".hans-cleaner").join("backup"))
}

fn session_name(id: Option<&str>) -> Option<String> {
    let id = id?.trim();
    let ok = !id.is_empty() && id.len() <= 40 && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
    ok.then(|| format!("backup-{}", id))
}

pub fn new_backup_dir(root: &Path, id: Option<&str>) -> Result<PathBuf, String> {
    use std::os::unix::fs::PermissionsExt;
    let name = session_name(id).unwrap_or_else(|| {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let mut name = format!("backup-{}", stamp);
        let mut n = 1;
        while root.join(&name).exists() {
            name = format!("backup-{}-{}", stamp, n);
            n += 1;
        }
        name
    });
    let dir = root.join(name).join("files");
    std::fs::create_dir_all(&dir).map_err(|e| format!("cannot create backup folder: {}", e))?;
    let _ = std::fs::set_permissions(root, std::fs::Permissions::from_mode(0o700));
    Ok(dir)
}

const REPLACED_LIST: &str = "replaced.list";
const BEFORE_RESTORE: &str = ".hans-before-restore";

pub fn note_replaced(files_dir: &Path, path: &Path) {
    use std::io::Write;
    let Some(top) = files_dir.parent() else { return };
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(top.join(REPLACED_LIST)) {
        let _ = writeln!(f, "{}", path.to_string_lossy());
    }
}

pub fn copy_to_backup(files_dir: &Path, path: &Path) -> io::Result<()> {
    let dest = files_dir.join(path.strip_prefix("/").unwrap_or(path));
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::copy(path, &dest)?;
    note_replaced(files_dir, path);
    Ok(())
}

fn set_aside(path: &Path) -> bool {
    if std::fs::symlink_metadata(path).is_err() {
        return true;
    }
    let base = format!("{}{}", path.to_string_lossy(), BEFORE_RESTORE);
    let mut target = PathBuf::from(&base);
    let mut n = 1;
    while std::fs::symlink_metadata(&target).is_ok() {
        target = PathBuf::from(format!("{}-{}", base, n));
        n += 1;
    }
    std::fs::rename(path, target).is_ok()
}

fn prepare_replaced(top: &Path, guard: &Guard) -> (Vec<PathBuf>, u32) {
    let text = std::fs::read_to_string(top.join(REPLACED_LIST)).unwrap_or_default();
    let mut blocked = Vec::new();
    let mut in_use = 0u32;
    for line in text.lines().map(str::trim).filter(|l| l.starts_with('/')) {
        let path = PathBuf::from(line);
        if !guard.allows(&path) {
            continue;
        }
        if super::browsers::in_use(guard.home(), &path) {
            blocked.push(path);
            in_use += 1;
            continue;
        }
        let mut aside = vec![path.clone()];
        let is_side_file = ["-wal", "-shm", "-journal"].iter().any(|s| line.ends_with(s));
        if !is_side_file {
            for s in ["-wal", "-shm", "-journal"] {
                aside.push(PathBuf::from(format!("{}{}", line, s)));
            }
        }
        for p in aside {
            if !set_aside(&p) {
                blocked.push(p);
            }
        }
    }
    (blocked, in_use)
}

const KEEP_BACKUPS: usize = 5;
const MAX_BACKUP_AGE_SECS: u64 = 30 * 24 * 3600;

pub fn prune_backups(root: &Path) {
    let Ok(entries) = std::fs::read_dir(root) else {
        return;
    };
    let now = std::time::SystemTime::now();
    let mut list: Vec<(std::time::SystemTime, PathBuf)> = entries
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().starts_with("backup-"))
        .filter(|e| e.file_type().map(|t| t.is_dir()).unwrap_or(false))
        .filter_map(|e| {
            e.metadata()
                .ok()
                .and_then(|m| m.modified().ok())
                .map(|t| (t, e.path()))
        })
        .collect();
    list.sort_by_key(|(t, _)| std::cmp::Reverse(*t));
    for (index, (modified, path)) in list.into_iter().enumerate() {
        let age = now
            .duration_since(modified)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        if index > 0 && (index >= KEEP_BACKUPS || age > MAX_BACKUP_AGE_SECS) {
            let _ = std::fs::remove_dir_all(&path);
        }
    }
}

pub fn remove_once(cache: &mut DirCache, path: &Path, backup: Option<&Path>, overwrite: bool) -> io::Result<()> {
    match backup {
        Some(dir) => {
            let rel = path.strip_prefix("/").unwrap_or(path);
            safefs::move_out(cache, path, &dir.join(rel))
        }
        None if overwrite => safefs::overwrite_then_unlink(cache, path),
        None => safefs::unlink(cache, path, false),
    }
}

fn unlock_parent(path: &Path) -> bool {
    use std::os::unix::fs::{MetadataExt, PermissionsExt};
    if super::is_root() {
        return false;
    }
    let Some(parent) = path.parent() else {
        return false;
    };
    let Ok(meta) = std::fs::symlink_metadata(parent) else {
        return false;
    };
    if !meta.is_dir() || meta.uid() != super::uid() {
        return false;
    }
    let mode = meta.permissions().mode();
    if mode & 0o300 == 0o300 {
        return false;
    }
    std::fs::set_permissions(parent, std::fs::Permissions::from_mode(mode | 0o700)).is_ok()
}

fn remove_file(cache: &mut DirCache, path: &Path, backup: Option<&Path>, overwrite: bool) -> io::Result<()> {
    match remove_once(cache, path, backup, overwrite) {
        Err(e) if e.raw_os_error() == Some(libc::EACCES) && unlock_parent(path) => {
            remove_once(cache, path, backup, overwrite)
        }
        other => other,
    }
}

fn remove_dir(cache: &mut DirCache, path: &Path) {
    if safefs::unlink(cache, path, true).is_err() && unlock_parent(path) {
        let _ = safefs::unlink(cache, path, true);
    }
}

struct Tally {
    result: ItemResult,
    codes: HashMap<&'static str, u64>,
}

impl Tally {
    fn new(id: &str) -> Tally {
        Tally {
            result: ItemResult::new(id),
            codes: HashMap::new(),
        }
    }

    fn fail(&mut self, code: &'static str) {
        self.result.failed += 1;
        *self.codes.entry(code).or_insert(0) += 1;
    }

    fn removed(&mut self, path: &Path, meta: &Metadata, list: bool) {
        self.result.bytes += meta.len();
        self.result.files += 1;
        scanner::count_live(1);
        if list && self.result.paths.len() < super::MAX_LISTED {
            self.result.paths.push(path.to_string_lossy().to_string());
        }
    }

    fn removed_entry(&mut self, path: &Path, list: bool) {
        self.result.files += 1;
        scanner::count_live(1);
        if list && self.result.paths.len() < super::MAX_LISTED {
            self.result.paths.push(path.to_string_lossy().to_string());
        }
    }

    fn finish(mut self, unit_error: Option<&'static str>) -> ItemResult {
        let main = self
            .codes
            .iter()
            .max_by_key(|(_, n)| **n)
            .map(|(c, _)| *c)
            .or(unit_error);
        if self.result.files == 0 {
            self.result.error = main.map(str::to_string);
        } else {
            self.result.failure = main.map(str::to_string);
        }
        self.result
    }
}

fn clean_units(
    id: &str,
    units: &[Unit],
    guard: &Guard,
    ctx: &Context,
    dry_run: bool,
    backup: Option<&Path>,
) -> ItemResult {
    let mut tally = Tally::new(id);
    let others = ctx.others(id);
    let mut unit_error: Option<&'static str> = None;
    let mut open = std::collections::HashSet::new();
    for unit in units {
        if ctx.excluded(&unit.path) || (!targets::is_deep_filter(unit.filter) && ctx.claimed_elsewhere(id, &unit.path)) {
            continue;
        }
        if let Some(browser) = ctx.browser_open(id, &unit.path) {
            if open.insert(browser) {
                tally.fail("appopen");
            }
            continue;
        }
        if let Err(code) = scanner::check_unit(unit) {
            unit_error.get_or_insert(code);
            continue;
        }
        let skip = match ctx.busy(unit) {
            Busy::Whole => {
                tally.fail("appopen");
                continue;
            }
            Busy::Children(list) => list,
        };
        for _ in &skip {
            tally.fail("appopen");
        }
        let mut others = others.clone();
        others.extend(skip);
        let mut dirs: Vec<(PathBuf, bool)> = Vec::new();
        let mut cache = DirCache::default();
        scanner::note_root(&unit.path);
        for entry in scanner::walk(unit, &others, ctx) {
            scanner::note_path(entry.path());
            let Ok(meta) = entry.metadata() else { continue };
            let path = entry.path();
            if scanner::file_eligible(&entry, &meta, unit, ctx) {
                if !guard.allows(path) {
                    tally.fail("protected");
                    continue;
                }
                if dry_run {
                    tally.removed(path, &meta, true);
                    continue;
                }
                match remove_file(&mut cache, path, backup, ctx.overwrite || unit.shred) {
                    Ok(()) => tally.removed(path, &meta, false),
                    Err(e) if e.raw_os_error() == Some(libc::ENOENT) => {}
                    Err(e) => tally.fail(error_code(&e)),
                }
            } else if scanner::dir_eligible(&entry, &meta, unit, ctx) && guard.allows(path) {
                let counted = scanner::counts_as_entry(&entry, &meta, unit, ctx);
                if dry_run {
                    if counted {
                        tally.removed_entry(path, true);
                    }
                } else {
                    dirs.push((path.to_path_buf(), counted));
                }
            }
        }
        for (dir, counted) in dirs.iter().rev() {
            remove_dir(&mut cache, dir);
            if *counted && std::fs::symlink_metadata(dir).is_err() {
                tally.removed_entry(dir, false);
            }
        }
    }
    tally.finish(unit_error)
}

pub fn clean(
    ids: &[String],
    scope: Scope,
    opts: &CleanOptions,
) -> Result<Vec<Option<ItemResult>>, String> {
    let guard = Guard::new(opts.protect).ok_or_else(|| "home directory not found".to_string())?;
    let mut ctx = Context::new(&guard, opts.excludes.clone())
        .keep_languages(&opts.keep_locales)
        .selected(ids, &guard, scope);
    ctx.overwrite = opts.overwrite;
    let backup = match (&opts.backup_root, opts.dry_run) {
        (Some(root), false) => Some(new_backup_dir(root, opts.backup_id.as_deref())?),
        _ => None,
    };
    let results = ids
        .iter()
        .map(|id| {
            if super::cancelled() {
                return None;
            }
            let r = (|| {
                if let Some(code) = super::custom::blocked(id, guard.home()) {
                    return scope
                        .includes_home()
                        .then(|| ItemResult::with_error(id, code));
                }
                if super::custom::is_dynamic(id) {
                    let specs = match targets::strategy(id) {
                        Some(Strategy::Paths(specs)) => specs,
                        _ => Vec::new(),
                    };
                    let run = |part: Scope| match targets::expand(&specs, &guard, part) {
                        Expanded::Missing => ItemResult::with_error(id, "missing"),
                        Expanded::Units(units) => clean_units(id, &units, &guard, &ctx, opts.dry_run, backup.as_deref()),
                    };
                    let home = scope.includes_home().then(|| {
                        let paths = targets::in_scope(&specs, Scope::Home).then(|| run(Scope::Home));
                        let mode = if opts.dry_run {
                            super::custom::EditMode::Dry
                        } else {
                            super::custom::EditMode::Apply { backup: backup.as_deref() }
                        };
                        let edits = super::custom::run_edits(id, guard.home(), mode, &|p| ctx.excluded(p));
                        super::scanner::combine_dynamic(id, paths, edits)
                    });
                    let system = (scope.includes_system() && targets::in_scope(&specs, Scope::System)).then(|| run(Scope::System));
                    return super::merge_results(home, system);
                }
                match targets::strategy(id) {
                    None => scope
                        .includes_home()
                        .then(|| ItemResult::with_error(id, "unsupported")),
                    Some(Strategy::Manual) => scope
                        .includes_home()
                        .then(|| ItemResult::with_error(id, "notimpl")),
                    Some(Strategy::System(kind)) => {
                        if backup.is_some() {
                            system::scan(id, kind, scope)
                                .map(|_| ItemResult::with_error(id, "nobackup"))
                        } else {
                            system::clean(id, kind, scope, opts.dry_run)
                        }
                    }
                    Some(Strategy::Browser(task)) => scope.includes_home().then(|| {
                        super::browsers::run(
                            id,
                            task,
                            &guard,
                            &ctx,
                            super::browsers::Mode::Clean {
                                dry_run: opts.dry_run,
                                backup: backup.as_deref(),
                            },
                        )
                    }),
                    Some(Strategy::Paths(specs)) => {
                        if !targets::in_scope(&specs, scope) {
                            return None;
                        }
                        Some(match targets::expand(&specs, &guard, scope) {
                            Expanded::Missing => ItemResult::with_error(id, "missing"),
                            Expanded::Units(units) => {
                                clean_units(id, &units, &guard, &ctx, opts.dry_run, backup.as_deref())
                            }
                        })
                    }
                }
            })();
            scanner::item_finished(r.as_ref());
            r
        })
        .collect();
    if let Some(dir) = backup {
        if let Some(top) = dir.parent() {
            let empty = std::fs::read_dir(&dir)
                .map(|mut d| d.next().is_none())
                .unwrap_or(false);
            if empty {
                let _ = std::fs::remove_dir_all(top);
            }
        }
        if let Some(root) = &opts.backup_root {
            prune_backups(root);
        }
    }
    Ok(results)
}

pub struct BackupInfo {
    pub name: String,
    pub created: u64,
    pub bytes: u64,
}

pub fn list_backups(root: &Path) -> Result<Vec<BackupInfo>, String> {
    if !root.exists() {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    let entries = std::fs::read_dir(root).map_err(|e| e.to_string())?;
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.join("files").is_dir() {
            continue;
        }
        let created = entry
            .metadata()
            .ok()
            .and_then(|m| m.modified().ok())
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let bytes = walkdir::WalkDir::new(&path)
            .follow_links(false)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_type().is_file())
            .filter_map(|e| e.metadata().ok())
            .map(|m| m.len())
            .sum();
        out.push(BackupInfo {
            name: entry.file_name().to_string_lossy().to_string(),
            created,
            bytes,
        });
    }
    out.sort_by_key(|b| std::cmp::Reverse(b.created));
    Ok(out)
}

pub fn restore_backup(root: &Path, name: &str) -> Result<u32, String> {
    if name.is_empty() || name.contains('/') || name.contains("..") {
        return Err("invalid backup name".to_string());
    }
    let top = root.join(name);
    let dir = top.join("files");
    if !dir.is_dir() {
        return Err("backup not found".to_string());
    }
    let guard = Guard::new(true).ok_or_else(|| "home directory not found".to_string())?;
    let (blocked, in_use) = prepare_replaced(&top, &guard);
    let mut restored = 0u32;
    let mut skipped = 0u32;
    let mut failed = 0u32;
    for entry in walkdir::WalkDir::new(&dir)
        .follow_links(false)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        if entry.file_type().is_dir() {
            continue;
        }
        let Ok(rel) = entry.path().strip_prefix(&dir) else {
            continue;
        };
        let dest = Path::new("/").join(rel);
        if blocked.iter().any(|b| dest == *b || dest.to_string_lossy().starts_with(&format!("{}-", b.to_string_lossy()))) {
            failed += 1;
            continue;
        }
        if !guard.allows(&dest) && !super::leftovers::restorable(&top, &dest) {
            failed += 1;
            continue;
        }
        match safefs::move_in(entry.path(), &dest) {
            Ok(()) => restored += 1,
            Err(e) if e.raw_os_error() == Some(libc::EEXIST) => skipped += 1,
            Err(_) => failed += 1,
        }
    }
    let leftovers: Vec<PathBuf> = walkdir::WalkDir::new(&top)
        .follow_links(false)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_dir())
        .map(|e| e.into_path())
        .collect();
    for d in leftovers.iter().rev() {
        let _ = std::fs::remove_dir(d);
    }
    if restored == 0 && in_use > 0 {
        return Err("close the browser first, then restore again".to_string());
    }
    if restored == 0 && (failed > 0 || skipped > 0) {
        return Err(format!(
            "nothing restored ({} already exist, {} failed)",
            skipped, failed
        ));
    }
    Ok(restored)
}
