use super::guard::Guard;
use super::targets::{self, Expanded, Filter, Strategy, Unit};
use super::{error_code, system, ItemResult, Scope};
use std::ffi::CString;
use std::fs::Metadata;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use walkdir::{DirEntry, WalkDir};

const ORPHANS_ID: &str = "flatpak-orphans";
const BROWSER_CACHE_ID: &str = "browser-cache";

pub struct Context {
    pub is_root: bool,
    pub uid: u32,
    pub now: SystemTime,
    pub excludes: Vec<PathBuf>,
    pub kernels: std::collections::HashSet<String>,
    pub keep_locales: std::collections::HashSet<String>,
    pub overwrite: bool,
    pacman_keep: std::cell::OnceCell<Option<std::collections::HashSet<String>>>,
    home: PathBuf,
    running: std::cell::RefCell<std::collections::HashMap<usize, bool>>,
    open_files: std::cell::OnceCell<Vec<PathBuf>>,
    pacsaves: std::cell::OnceCell<std::collections::HashSet<PathBuf>>,
    pacman_busy: bool,
    roots: Vec<(String, PathBuf)>,
    orphan_roots: Vec<PathBuf>,
}

fn language_code(raw: &str) -> Option<String> {
    let lang = targets::locale_language(raw.trim());
    ((2..=3).contains(&lang.len()) && lang.bytes().all(|b| b.is_ascii_lowercase())).then_some(lang)
}

fn system_languages() -> std::collections::HashSet<String> {
    let mut out: std::collections::HashSet<String> = ["en"].iter().map(|s| s.to_string()).collect();
    let mut add = |value: &str| out.extend(value.split(':').filter_map(language_code));
    for var in ["LANG", "LANGUAGE", "LC_ALL", "LC_MESSAGES"] {
        if let Ok(v) = std::env::var(var) {
            add(&v);
        }
    }
    for file in ["/etc/locale.conf", "/etc/default/locale"] {
        if let Ok(text) = std::fs::read_to_string(file) {
            for line in text.lines() {
                if let Some((key, value)) = line.split_once('=') {
                    if matches!(key.trim(), "LANG" | "LANGUAGE" | "LC_MESSAGES" | "LC_ALL") {
                        add(value.trim().trim_matches('"').trim_matches('\''));
                    }
                }
            }
        }
    }
    out
}

impl Context {
    pub fn new(guard: &Guard, mut excludes: Vec<PathBuf>) -> Context {
        let home = guard.home();
        excludes.extend([
            home.join(".cache/com.sheolware.hans"),
            home.join(".cache/dev.centaurs.hans"),
            home.join(".cache/hans-cleaner"),
            home.join(".local/share/com.sheolware.hans"),
            home.join(".local/share/dev.centaurs.hans"),
            home.join(".hans-cleaner"),
        ]);
        Context {
            is_root: super::is_root(),
            uid: super::uid(),
            now: SystemTime::now(),
            excludes,
            kernels: targets::installed_kernels(),
            keep_locales: system_languages(),
            overwrite: false,
            pacman_keep: Default::default(),
            home: home.to_path_buf(),
            running: Default::default(),
            open_files: Default::default(),
            pacsaves: Default::default(),
            pacman_busy: Path::new(targets::PACMAN_LOCK).exists(),
            roots: targets::all_roots(guard),
            orphan_roots: Vec::new(),
        }
    }

    pub fn selected(mut self, ids: &[String], guard: &Guard, scope: Scope) -> Context {
        if !ids.iter().any(|id| id == ORPHANS_ID) {
            return self;
        }
        if let Some(Strategy::Paths(specs)) = targets::strategy(ORPHANS_ID) {
            if let Expanded::Units(units) = targets::expand(&specs, guard, scope) {
                self.orphan_roots = units.into_iter().map(|u| u.path).collect();
            }
        }
        self
    }

    pub fn keep_languages(mut self, list: &[String]) -> Context {
        self.keep_locales.extend(list.iter().filter_map(|item| language_code(item)));
        self
    }

    fn locale_removable(&self, entry: &DirEntry, unit: &Unit) -> bool {
        let Ok(rest) = entry.path().strip_prefix(&unit.path) else {
            return false;
        };
        let Some(first) = rest.components().next() else {
            return false;
        };
        let name = first.as_os_str().to_string_lossy();
        targets::is_locale_name(&name)
            && !self.keep_locales.contains(&targets::locale_language(&name))
    }

    pub fn others(&self, id: &str) -> Vec<PathBuf> {
        self.roots
            .iter()
            .filter(|(owner, _)| owner != id)
            .map(|(_, p)| p.clone())
            .collect()
    }

    pub fn claimed_elsewhere(&self, id: &str, path: &Path) -> bool {
        if id != ORPHANS_ID && self.orphan_roots.iter().any(|o| path.starts_with(o)) {
            return true;
        }
        let mine = targets::rank(id);
        self.roots
            .iter()
            .any(|(owner, p)| owner != id && p.as_path() == path && targets::rank(owner) < mine)
    }

    pub fn browser_open(&self, id: &str, path: &Path) -> Option<usize> {
        if id != BROWSER_CACHE_ID {
            return None;
        }
        let names = super::browsers::cache_owner(&self.home, path)?;
        let key = names.as_ptr() as usize;
        let running = *self
            .running
            .borrow_mut()
            .entry(key)
            .or_insert_with(|| super::browsers::any_running(names));
        running.then_some(key)
    }

    fn pacman_keep(&self) -> Option<&std::collections::HashSet<String>> {
        self.pacman_keep
            .get_or_init(|| {
                if Path::new(targets::PACMAN_CACHE).is_dir() {
                    targets::pacman_keep()
                } else {
                    None
                }
            })
            .as_ref()
    }

    fn pacsave_removable(&self, path: &Path) -> bool {
        self.pacsaves.get_or_init(targets::removable_pacsaves).contains(path)
    }

    pub fn download_leftover(&self, entry: &DirEntry, meta: &Metadata) -> bool {
        let old = meta
            .modified()
            .ok()
            .and_then(|m| self.now.duration_since(m).ok())
            .map(|age| age >= Duration::from_secs(3600))
            .unwrap_or(false);
        !self.pacman_busy
            && old
            && (entry.depth() > 0 || entry.file_name().to_string_lossy().starts_with("download-"))
    }

    fn open_files(&self) -> &[PathBuf] {
        self.open_files.get_or_init(|| {
            let me = std::process::id().to_string();
            let mut out = Vec::new();
            let Ok(procs) = std::fs::read_dir("/proc") else {
                return out;
            };
            for proc_entry in procs.flatten() {
                let pid = proc_entry.file_name();
                let pid = pid.to_string_lossy();
                if pid == me || !pid.bytes().all(|b| b.is_ascii_digit()) {
                    continue;
                }
                let Ok(fds) = std::fs::read_dir(proc_entry.path().join("fd")) else {
                    continue;
                };
                for fd in fds.flatten() {
                    let Ok(target) = std::fs::read_link(fd.path()) else { continue };
                    let text = target.to_string_lossy();
                    if !text.starts_with('/') || text.starts_with("/proc/") || text.starts_with("/dev/") {
                        continue;
                    }
                    out.push(PathBuf::from(text.trim_end_matches(" (deleted)")));
                }
            }
            out.sort();
            out.dedup();
            out
        })
    }

    pub fn busy(&self, unit: &Unit) -> Busy {
        if !matches!(unit.filter, Filter::Any | Filter::OlderThanHours(_) | Filter::PacmanCache) {
            return Busy::Children(Vec::new());
        }
        let open = self.open_files().iter().filter(|p| p.starts_with(&unit.path));
        if unit.delete_root {
            return if open.count() > 0 { Busy::Whole } else { Busy::Children(Vec::new()) };
        }
        let mut children: Vec<PathBuf> = open
            .filter_map(|p| p.strip_prefix(&unit.path).ok()?.components().next().map(|c| unit.path.join(c)))
            .collect();
        children.sort();
        children.dedup();
        Busy::Children(children)
    }

    pub fn excluded(&self, path: &Path) -> bool {
        self.excludes.iter().any(|x| path.starts_with(x))
    }
}

pub enum Busy {
    Whole,
    Children(Vec<PathBuf>),
}

pub fn writable(path: &Path) -> Result<(), &'static str> {
    let c = CString::new(path.as_os_str().as_bytes()).map_err(|_| "unsupported")?;
    if unsafe { libc::access(c.as_ptr(), libc::W_OK) } == 0 {
        Ok(())
    } else {
        Err(error_code(&std::io::Error::last_os_error()))
    }
}

pub fn check_unit(unit: &Unit) -> Result<(), &'static str> {
    let target = if unit.delete_root {
        unit.path.parent().unwrap_or(&unit.path)
    } else {
        &unit.path
    };
    writable(target)?;
    if !unit.delete_root {
        std::fs::read_dir(&unit.path).map_err(|e| error_code(&e))?;
    }
    Ok(())
}

pub fn walk<'a>(
    unit: &'a Unit,
    others: &'a [PathBuf],
    ctx: &'a Context,
) -> impl Iterator<Item = DirEntry> + 'a {
    let mut exact: std::collections::HashSet<&'a Path> = std::collections::HashSet::new();
    let mut holders: std::collections::HashSet<&'a Path> = std::collections::HashSet::new();
    for o in others.iter().filter(|o| o.as_path() != unit.path.as_path() && o.starts_with(&unit.path)) {
        exact.insert(o.as_path());
        for a in o.ancestors() {
            if a == unit.path.as_path() || !holders.insert(a) {
                break;
            }
        }
    }
    let mut wd = WalkDir::new(&unit.path)
        .follow_links(false)
        .follow_root_links(false)
        .same_file_system(true);
    if let Some(depth) = unit.max_depth {
        wd = wd.max_depth(depth);
    }
    wd.into_iter()
        .filter_entry(move |e| {
            if e.depth() == 0 {
                return true;
            }
            let path = e.path();
            if ctx.excluded(path) {
                return false;
            }
            if e.depth() == 1 {
                let name = e.file_name().to_string_lossy();
                if unit.exclude.iter().any(|x| name.starts_with(x)) {
                    return false;
                }
            }
            if targets::is_deep_filter(unit.filter) && e.file_type().is_dir() {
                let name = e.file_name().to_string_lossy();
                if name.starts_with('.') || targets::DEEP_SKIP_DIRS.contains(&name.as_ref()) {
                    return false;
                }
            }
            unit.delete_root
                || !(exact.contains(path) || (e.file_type().is_dir() && holders.contains(path)))
        })
        .filter_map(Result::ok)
        .take_while(|_| !super::cancelled())
}

pub fn count_live(files: u64) {
    LIVE_ITEM.fetch_add(files, std::sync::atomic::Ordering::Relaxed);
}

pub fn item_finished(r: Option<&ItemResult>) {
    LIVE_ITEM.store(0, std::sync::atomic::Ordering::Relaxed);
    let files = r.filter(|r| r.error.is_none()).map(|r| r.files).unwrap_or(0);
    LIVE_DONE.fetch_add(files, std::sync::atomic::Ordering::Relaxed);
}

fn unused_for(meta: &Metadata, hours: u64, now: SystemTime, check_atime: bool) -> bool {
    let limit = Duration::from_secs(hours * 3600);
    let old = |t: SystemTime| {
        now.duration_since(t)
            .map(|age| age >= limit)
            .unwrap_or(false)
    };
    let ctime = UNIX_EPOCH + Duration::from_secs(meta.ctime().max(0) as u64);
    meta.modified().map(old).unwrap_or(false)
        && (!check_atime || meta.accessed().map(old).unwrap_or(true))
        && old(ctime)
}

pub fn file_eligible(entry: &DirEntry, meta: &Metadata, unit: &Unit, ctx: &Context) -> bool {
    let ft = entry.file_type();
    if ft.is_dir() || !(ft.is_file() || ft.is_symlink()) {
        return false;
    }
    if entry.depth() == 0 && !unit.delete_root {
        return false;
    }
    if !ctx.is_root && meta.uid() != ctx.uid {
        return false;
    }
    if !unit.delete_root {
        if let Some(rule) = &unit.rule {
            if !rule.accepts(entry.path(), false) {
                return false;
            }
        }
    }
    match unit.filter {
        Filter::Any => true,
        Filter::CustomDeep => ft.is_file(),
        Filter::OlderThanHours(h) => unused_for(meta, h, ctx.now, true),
        Filter::BrokenDesktop => entry.depth() == 1 && targets::is_broken_desktop(entry.path()),
        Filter::StaleKernel => {
            entry.depth() == 1 && targets::is_stale_kernel_file(entry.path(), &ctx.kernels)
        }
        Filter::Locale => entry.depth() >= 2 && ctx.locale_removable(entry, unit),
        Filter::DeepJunk => {
            let name = entry.file_name().to_string_lossy();
            ft.is_file() && targets::is_deep_junk_name(&name) && (!name.starts_with("._") || meta.len() <= 4096)
        }
        Filter::PacmanCache => {
            let name = entry.file_name().to_string_lossy();
            entry.depth() == 1
                && ft.is_file()
                && name.contains(".pkg.tar")
                && (name.ends_with(".part")
                    || ctx.pacman_keep().map(|k| !k.contains(name.as_ref())).unwrap_or(false))
        }
        Filter::DeepBackup => {
            ft.is_file()
                && targets::is_deep_backup_name(&entry.file_name().to_string_lossy())
                && unused_for(meta, 168, ctx.now, true)
        }
        Filter::PacmanDownload => ctx.download_leftover(entry, meta),
        Filter::Pacsave => {
            ft.is_file()
                && targets::is_pacsave_name(&entry.file_name().to_string_lossy())
                && ctx.pacsave_removable(entry.path())
        }
    }
}

pub fn counts_as_entry(entry: &DirEntry, meta: &Metadata, unit: &Unit, ctx: &Context) -> bool {
    matches!(unit.filter, Filter::PacmanDownload)
        && entry.depth() == 0
        && entry.file_type().is_dir()
        && dir_eligible(entry, meta, unit, ctx)
}

pub fn dir_eligible(entry: &DirEntry, meta: &Metadata, unit: &Unit, ctx: &Context) -> bool {
    if !entry.file_type().is_dir() {
        return false;
    }
    if entry.depth() == 0 && !unit.delete_root {
        return false;
    }
    if !ctx.is_root && meta.uid() != ctx.uid {
        return false;
    }
    if !unit.delete_root {
        if let Some(rule) = &unit.rule {
            if !rule.accepts(entry.path(), true) {
                return false;
            }
        }
    }
    match unit.filter {
        Filter::Any => true,
        Filter::CustomDeep => false,
        Filter::OlderThanHours(h) => unused_for(meta, h, ctx.now, false),
        Filter::Locale => entry.depth() >= 1 && ctx.locale_removable(entry, unit),
        Filter::PacmanDownload => ctx.download_leftover(entry, meta),
        Filter::Pacsave => false,
        Filter::BrokenDesktop
        | Filter::StaleKernel
        | Filter::DeepJunk
        | Filter::DeepBackup
        | Filter::PacmanCache => false,
    }
}

static LIVE_DONE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static LIVE_ITEM: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

static LIVE_PATH: std::sync::Mutex<Option<PathBuf>> = std::sync::Mutex::new(None);
static LIVE_TICK: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

pub fn reset_live() {
    LIVE_DONE.store(0, std::sync::atomic::Ordering::Relaxed);
    LIVE_ITEM.store(0, std::sync::atomic::Ordering::Relaxed);
    if let Ok(mut p) = LIVE_PATH.lock() {
        *p = None;
    }
}

pub fn note_path(path: &Path) {
    if !LIVE_TICK.fetch_add(1, std::sync::atomic::Ordering::Relaxed).is_multiple_of(16) {
        return;
    }
    if let Ok(mut p) = LIVE_PATH.try_lock() {
        *p = Some(path.to_path_buf());
    }
}

pub fn note_root(path: &Path) {
    if let Ok(mut p) = LIVE_PATH.lock() {
        *p = Some(path.to_path_buf());
    }
}

pub fn live_path() -> Option<PathBuf> {
    LIVE_PATH.lock().ok().and_then(|p| p.clone())
}

pub fn live_files() -> u64 {
    LIVE_DONE.load(std::sync::atomic::Ordering::Relaxed) + LIVE_ITEM.load(std::sync::atomic::Ordering::Relaxed)
}

pub fn name_rejects(entry: &DirEntry, unit: &Unit) -> bool {
    let file = entry.file_type().is_file();
    let name = || entry.file_name().to_string_lossy();
    match unit.filter {
        Filter::DeepJunk => !(file && targets::is_deep_junk_name(&name())),
        Filter::DeepBackup => !(file && targets::is_deep_backup_name(&name())),
        Filter::Pacsave => !(file && targets::is_pacsave_name(&name())),
        Filter::PacmanCache => !(file && entry.depth() == 1 && name().contains(".pkg.tar")),
        _ => false,
    }
}

fn scan_paths(id: &str, units: &[Unit], ctx: &Context) -> ItemResult {
    let mut r = ItemResult::new(id);
    let others = ctx.others(id);
    let mut first_error: Option<&'static str> = None;
    let mut ok_units = 0;
    let mut open = std::collections::HashSet::new();
    let mut in_use = 0u64;
    for unit in units {
        if ctx.excluded(&unit.path) || (!targets::is_deep_filter(unit.filter) && ctx.claimed_elsewhere(id, &unit.path)) {
            ok_units += 1;
            continue;
        }
        if let Some(browser) = ctx.browser_open(id, &unit.path) {
            open.insert(browser);
            ok_units += 1;
            continue;
        }
        if let Err(code) = check_unit(unit) {
            first_error.get_or_insert(code);
            continue;
        }
        ok_units += 1;
        let skip = match ctx.busy(unit) {
            Busy::Whole => {
                in_use += 1;
                continue;
            }
            Busy::Children(list) => list,
        };
        in_use += skip.len() as u64;
        let mut others = others.clone();
        others.extend(skip);
        note_root(&unit.path);
        for entry in walk(unit, &others, ctx) {
            note_path(entry.path());
            if name_rejects(&entry, unit) {
                continue;
            }
            let Ok(meta) = entry.metadata() else { continue };
            if file_eligible(&entry, &meta, unit, ctx) {
                r.bytes += meta.len();
                r.files += 1;
                LIVE_ITEM.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            } else if counts_as_entry(&entry, &meta, unit, ctx) {
                r.files += 1;
                LIVE_ITEM.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            }
        }
    }
    if let Some(code) = first_error {
        if ok_units == 0 {
            r.error = Some(code.to_string());
        } else {
            r.failure = Some(code.to_string());
        }
    }
    in_use += open.len() as u64;
    if in_use > 0 {
        r.failed += in_use;
        if r.files == 0 {
            r.error = Some("appopen".to_string());
        } else {
            r.failure = Some("appopen".to_string());
        }
    }
    r
}

pub fn combine_dynamic(id: &str, paths: Option<ItemResult>, edits: super::custom::EditOutcome) -> ItemResult {
    let had_paths = paths.is_some();
    let mut r = paths.unwrap_or_else(|| ItemResult::new(id));
    if r.error.as_deref() == Some("missing") && edits.found {
        r.error = None;
    }
    if !had_paths && !edits.found {
        r.error = Some("missing".to_string());
    }
    r.files += edits.entries;
    r.bytes += edits.bytes;
    r.failed += edits.failed;
    if let Some(code) = edits.error {
        if r.files == 0 && r.bytes == 0 {
            r.error = Some(code.to_string());
        } else if r.failure.is_none() {
            r.failure = Some(code.to_string());
        }
    }
    for p in edits.paths {
        if r.paths.len() < super::MAX_LISTED {
            r.paths.push(p);
        }
    }
    r
}

fn scan_dynamic(id: &str, scope: Scope, guard: &Guard, ctx: &Context) -> Option<ItemResult> {
    let specs = match targets::strategy(id) {
        Some(Strategy::Paths(specs)) => specs,
        _ => Vec::new(),
    };
    let home = scope.includes_home().then(|| {
        let paths = targets::in_scope(&specs, Scope::Home).then(|| match targets::expand(&specs, guard, Scope::Home) {
            Expanded::Missing => ItemResult::with_error(id, "missing"),
            Expanded::Units(units) => scan_paths(id, &units, ctx),
        });
        let edits = super::custom::run_edits(id, guard.home(), super::custom::EditMode::Scan, &|p| ctx.excluded(p));
        combine_dynamic(id, paths, edits)
    });
    let system = (scope.includes_system() && targets::in_scope(&specs, Scope::System)).then(|| {
        match targets::expand(&specs, guard, Scope::System) {
            Expanded::Missing => ItemResult::with_error(id, "missing"),
            Expanded::Units(units) => scan_paths(id, &units, ctx),
        }
    });
    super::merge_results(home, system)
}

pub fn scan_one(id: &str, scope: Scope, guard: &Guard, ctx: &Context) -> Option<ItemResult> {
    if let Some(code) = super::custom::blocked(id, guard.home()) {
        return scope
            .includes_home()
            .then(|| ItemResult::with_error(id, code));
    }
    if super::custom::is_dynamic(id) {
        return scan_dynamic(id, scope, guard, ctx);
    }
    match targets::strategy(id) {
        None => scope
            .includes_home()
            .then(|| ItemResult::with_error(id, "unsupported")),
        Some(Strategy::Manual) => scope
            .includes_home()
            .then(|| ItemResult::with_error(id, "notimpl")),
        Some(Strategy::System(kind)) => system::scan(id, kind, scope),
        Some(Strategy::Browser(task)) => scope
            .includes_home()
            .then(|| super::browsers::run(id, task, guard, ctx, super::browsers::Mode::Scan)),
        Some(Strategy::Paths(specs)) => {
            if !targets::in_scope(&specs, scope) {
                return None;
            }
            Some(match targets::expand(&specs, guard, scope) {
                Expanded::Missing => ItemResult::with_error(id, "missing"),
                Expanded::Units(units) => scan_paths(id, &units, ctx),
            })
        }
    }
}

pub fn scan(
    ids: &[String],
    scope: Scope,
    excludes: Vec<PathBuf>,
    keep_locales: &[String],
) -> Result<Vec<Option<ItemResult>>, String> {
    let guard = Guard::new(true).ok_or_else(|| "home directory not found".to_string())?;
    let ctx = Context::new(&guard, excludes)
        .keep_languages(keep_locales)
        .selected(ids, &guard, scope);
    Ok(ids
        .iter()
        .map(|id| {
            if super::cancelled() {
                return None;
            }
            let r = scan_one(id, scope, &guard, &ctx);
            item_finished(r.as_ref());
            r
        })
        .collect())
}
