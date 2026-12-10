use super::safefs::{self, fill_random, DirCache};
use super::{command, command_exists, human_size, is_root, uid};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::hash::Hasher;
use std::io::Read;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::os::unix::ffi::OsStrExt;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;
use walkdir::WalkDir;

#[derive(Serialize, Deserialize, Clone)]
pub struct FoundFile {
    pub path: String,
    pub size: u64,
    pub group: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct ToolResult {
    pub output: String,
    pub stats: [String; 3],
    pub items: Vec<FoundFile>,
}

impl ToolResult {
    fn text(output: String, stats: [String; 3]) -> ToolResult {
        ToolResult { output, stats, items: Vec::new() }
    }
}

fn elapsed(start: Instant) -> String {
    format!("{:.1}s", start.elapsed().as_secs_f64())
}

fn run_logged(log: &mut String, program: &str, args: &[&str]) -> bool {
    log.push_str(&format!("$ {} {}\n", program, args.join(" ")));
    match super::run(command(program).args(args), super::ACTION_SECS, None)
    {
        Ok(out) => {
            log.push_str(&String::from_utf8_lossy(&out.stdout));
            log.push_str(&String::from_utf8_lossy(&out.stderr));
            if !out.status.success() {
                log.push_str(&format!("exit status: {}\n", out.status));
            }
            out.status.success()
        }
        Err(e) if e.kind() == std::io::ErrorKind::TimedOut => {
            log.push_str("stopped: the command did not finish in time\n");
            false
        }
        Err(e) => {
            log.push_str(&format!("failed to start: {}\n", e));
            false
        }
    }
}

pub fn trim() -> Result<ToolResult, String> {
    if !is_root() {
        return Err("Root access is required for fstrim".to_string());
    }
    if !command_exists("fstrim") {
        return Err("fstrim is not installed".to_string());
    }
    let start = Instant::now();
    let out = super::run(command("fstrim").arg("-av"), super::ACTION_SECS, None)
        .map_err(|e| e.to_string())?;
    let mut text = String::from_utf8_lossy(&out.stdout).to_string();
    text.push_str(&String::from_utf8_lossy(&out.stderr));
    if !out.status.success() && text.trim().is_empty() {
        return Err(format!("fstrim failed: {}", out.status));
    }
    let trimmed = text.lines().filter(|l| l.contains("trimmed")).count();
    Ok(ToolResult::text(
        text,
        [
            if out.status.success() { "✓".to_string() } else { "partial".to_string() },
            trimmed.to_string(),
            elapsed(start),
        ],
    ))
}

fn skip_dir(name: &str) -> bool {
    name.starts_with('.') || name == "node_modules" || name == "snap"
}

type HomeFile = (PathBuf, u64, u64, u64);

fn home_files(min_size: u64, skip_hidden: bool) -> Result<(Vec<HomeFile>, bool), String> {
    let home = super::home_dir().ok_or_else(|| "home directory not found".to_string())?;
    let mut files = Vec::new();
    let walker = WalkDir::new(&home)
        .follow_links(false)
        .same_file_system(true)
        .into_iter()
        .filter_entry(|e| {
            e.depth() == 0
                || !e.file_type().is_dir()
                || !(skip_hidden && skip_dir(&e.file_name().to_string_lossy()))
        });
    for entry in walker.filter_map(Result::ok) {
        if cancelled() {
            return Ok((files, true));
        }
        if !entry.file_type().is_file() {
            continue;
        }
        let Ok(meta) = entry.metadata() else { continue };
        if meta.len() >= min_size {
            files.push((entry.into_path(), meta.len(), meta.dev(), meta.ino()));
        }
    }
    Ok((files, false))
}

const STOPPED_NOTE: &str = "Stopped by the user. The results below are incomplete.\n\n";

pub fn large_files(progress: &dyn Fn(u32)) -> Result<ToolResult, String> {
    let start = Instant::now();
    let (mut files, stopped) = home_files(50 * 1024 * 1024, false)?;
    progress(100);
    files.sort_by_key(|f| std::cmp::Reverse(f.1));
    files.truncate(100);
    let total: u64 = files.iter().map(|f| f.1).sum();
    let note = if stopped { STOPPED_NOTE } else { "" };
    let output = if files.is_empty() {
        format!("{}No files larger than 50 MB in your home folder.", note)
    } else {
        let list = files
            .iter()
            .map(|(p, size, _, _)| format!("{:>8}  {}", human_size(*size), p.display()))
            .collect::<Vec<_>>()
            .join("\n");
        format!("{}{}", note, list)
    };
    let items = files
        .iter()
        .map(|(p, size, _, _)| FoundFile { path: p.to_string_lossy().to_string(), size: *size, group: None, tag: None })
        .collect();
    Ok(ToolResult {
        output,
        stats: [
            human_size(total),
            files.len().to_string(),
            if stopped { "stopped".to_string() } else { elapsed(start) },
        ],
        items,
    })
}

fn hash_file(path: &Path, limit: Option<u64>) -> Option<u64> {
    if cancelled() {
        return None;
    }
    let mut file = File::open(path).ok()?;
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    let mut buf = vec![0u8; 64 * 1024];
    let mut read_total = 0u64;
    loop {
        let n = file.read(&mut buf).ok()?;
        if n == 0 {
            break;
        }
        hasher.write(&buf[..n]);
        read_total += n as u64;
        if cancelled() {
            return None;
        }
        if limit.map(|l| read_total >= l).unwrap_or(false) {
            break;
        }
    }
    Some(hasher.finish())
}

fn same_content(a: &Path, b: &Path) -> bool {
    let (Ok(mut fa), Ok(mut fb)) = (File::open(a), File::open(b)) else { return false };
    let mut ba = vec![0u8; 64 * 1024];
    let mut bb = vec![0u8; 64 * 1024];
    loop {
        if cancelled() {
            return false;
        }
        let (Ok(na), Ok(nb)) = (fa.read(&mut ba), fb.read(&mut bb)) else { return false };
        if na != nb || ba[..na] != bb[..nb] {
            return false;
        }
        if na == 0 {
            return true;
        }
    }
}

pub fn looks_like_copy(path: &Path) -> bool {
    let stem = path.file_stem().map(|s| s.to_string_lossy().to_lowercase()).unwrap_or_default();
    let stem = stem.trim();
    let words = ["copy", "kopya", "kopie", "copie", "copia", "kopia", "копия", "副本", "コピー"];
    if words.iter().any(|w| stem.contains(w)) {
        return true;
    }
    fn short(t: &str) -> Option<&str> {
        let rest = t.trim_end_matches(|c: char| c.is_ascii_digit());
        (1..=2).contains(&(t.len() - rest.len())).then_some(rest)
    }
    if let Some(rest) = stem.strip_suffix(')').and_then(short) {
        return rest.ends_with('(');
    }
    short(stem).is_some_and(|rest| rest.len() > 1 && (rest.ends_with('_') || rest.ends_with(" -") || rest.ends_with('-') || rest.ends_with(' ')))
}

fn keep_rank(path: &Path) -> (bool, i64, usize, usize, PathBuf) {
    let modified = std::fs::symlink_metadata(path).map(|m| m.mtime()).unwrap_or(i64::MAX);
    (looks_like_copy(path), modified, path.components().count(), path.as_os_str().len(), path.to_path_buf())
}

pub fn duplicates(progress: &dyn Fn(u32)) -> Result<ToolResult, String> {
    let start = Instant::now();
    let (files, mut stopped) = home_files(1024 * 1024, true)?;
    progress(10);
    let mut by_size: HashMap<u64, Vec<PathBuf>> = HashMap::new();
    let mut seen_inodes: HashSet<(u64, u64)> = HashSet::new();
    for (path, size, dev, ino) in files {
        if seen_inodes.insert((dev, ino)) {
            by_size.entry(size).or_default().push(path);
        }
    }
    let mut groups: Vec<(u64, Vec<PathBuf>)> = Vec::new();
    let candidates_by_size: Vec<(u64, Vec<PathBuf>)> = by_size.into_iter().filter(|(_, p)| p.len() > 1).collect();
    let total_bytes: u64 = candidates_by_size.iter().map(|(s, p)| s * p.len() as u64).sum::<u64>().max(1);
    let mut done_bytes = 0u64;
    let mut last = 10u32;
    for (size, paths) in candidates_by_size {
        if stopped || cancelled() {
            stopped = true;
            break;
        }
        done_bytes += size * paths.len() as u64;
        let mut by_head: HashMap<u64, Vec<PathBuf>> = HashMap::new();
        for p in paths {
            if let Some(h) = hash_file(&p, Some(64 * 1024)) {
                by_head.entry(h).or_default().push(p);
            }
        }
        for candidates in by_head.into_values().filter(|p| p.len() > 1) {
            let mut by_full: HashMap<u64, Vec<PathBuf>> = HashMap::new();
            for p in candidates {
                if let Some(h) = hash_file(&p, None) {
                    by_full.entry(h).or_default().push(p);
                }
            }
            for mut same in by_full.into_values().filter(|p| p.len() > 1) {
                let first = same[0].clone();
                same.retain(|p| *p == first || same_content(&first, p));
                if same.len() > 1 {
                    same.sort_by_cached_key(|p| keep_rank(p));
                    groups.push((size, same));
                }
            }
        }
        let pct = 10 + (done_bytes.saturating_mul(90) / total_bytes).min(89) as u32;
        if pct != last {
            last = pct;
            progress(pct);
        }
    }
    stopped |= cancelled();
    progress(100);
    groups.sort_by_key(|(size, paths)| std::cmp::Reverse(size * (paths.len() as u64 - 1)));
    let wasted: u64 = groups.iter().map(|(s, p)| s * (p.len() as u64 - 1)).sum();
    let extra: usize = groups.iter().map(|(_, p)| p.len() - 1).sum();
    let note = if stopped { STOPPED_NOTE } else { "" };
    let output = if groups.is_empty() {
        format!("{}No duplicate files of 1 MB or more found in your home folder.", note)
    } else {
        note.to_string()
            + &groups
            .iter()
            .take(60)
            .map(|(size, paths)| {
                let list = paths
                    .iter()
                    .map(|p| format!("  {}", p.display()))
                    .collect::<Vec<_>>()
                    .join("\n");
                format!("{} x{}\n{}", human_size(*size), paths.len(), list)
            })
            .collect::<Vec<_>>()
            .join("\n\n")
    };
    let mut items = Vec::new();
    for (index, (size, paths)) in groups.iter().take(200).enumerate() {
        for p in paths {
            items.push(FoundFile { path: p.to_string_lossy().to_string(), size: *size, group: Some(index as u32), tag: None });
        }
    }
    Ok(ToolResult {
        output,
        stats: [
            human_size(wasted),
            extra.to_string(),
            if stopped { "stopped".to_string() } else { elapsed(start) },
        ],
        items,
    })
}

fn snap_rank(name: &str) -> u8 {
    if name == "snapd" {
        4
    } else if name == "bare" || name.starts_with("core") {
        3
    } else if name.starts_with("gnome-")
        || name.starts_with("gtk-")
        || name.starts_with("kde-")
        || name.starts_with("mesa-")
    {
        2
    } else {
        1
    }
}

fn snap_mounts() -> Vec<String> {
    let text = std::fs::read_to_string("/proc/mounts").unwrap_or_default();
    let mut mounts: Vec<String> = text
        .lines()
        .filter_map(|l| l.split_whitespace().nth(1))
        .map(|m| m.replace("\\040", " "))
        .filter(|m| m.starts_with("/snap/") || m.starts_with("/var/snap") || m.starts_with("/var/lib/snapd"))
        .collect();
    mounts.sort_by_key(|m| std::cmp::Reverse(m.len()));
    mounts
}

pub fn purge_snapd() -> Result<ToolResult, String> {
    if !is_root() {
        return Err("Root access is required to remove snapd".to_string());
    }
    if !command_exists("apt-get") || !command_exists("dpkg") {
        return Err("Snapd removal is only supported on apt-based systems".to_string());
    }
    if !command_exists("snap") {
        return Err("snapd is not installed".to_string());
    }
    let start = Instant::now();
    let mut log = String::new();

    let listing = super::run(command("snap").arg("list"), super::PROBE_SECS, None).map_err(|e| e.to_string())?;
    if !listing.status.success() {
        return Err("Could not list installed snaps. Is snapd running?".to_string());
    }
    let mut snaps: Vec<String> = String::from_utf8_lossy(&listing.stdout)
        .lines()
        .skip(1)
        .filter_map(|l| l.split_whitespace().next().map(str::to_string))
        .collect();
    snaps.sort_by_key(|s| snap_rank(s));
    let total = snaps.len();

    let mut pending = snaps;
    for _ in 0..3 {
        if pending.is_empty() {
            break;
        }
        let mut failed = Vec::new();
        for name in pending {
            if !run_logged(&mut log, "snap", &["remove", "--purge", &name]) {
                failed.push(name);
            }
        }
        pending = failed;
    }
    if !pending.is_empty() {
        log.push_str(&format!(
            "\nStopped: these snaps could not be removed: {}\nsnapd was left installed.\n",
            pending.join(", ")
        ));
        return Err(log);
    }

    run_logged(&mut log, "systemctl", &["stop", "snapd.service", "snapd.socket", "snapd.seeded.service"]);
    run_logged(&mut log, "systemctl", &["disable", "snapd.service", "snapd.socket", "snapd.seeded.service"]);

    for mount in snap_mounts() {
        if !run_logged(&mut log, "umount", &[&mount]) {
            run_logged(&mut log, "umount", &["-l", &mount]);
        }
    }

    if !run_logged(&mut log, "apt-get", &["purge", "-y", "snapd"]) {
        log.push_str("\napt-get purge failed. snapd is still installed.\n");
        return Err(log);
    }

    let pref = "Package: snapd\nPin: release a=*\nPin-Priority: -10\n";
    match std::fs::write("/etc/apt/preferences.d/nosnap.pref", pref) {
        Ok(()) => log.push_str("Wrote /etc/apt/preferences.d/nosnap.pref\n"),
        Err(e) => log.push_str(&format!("Could not write /etc/apt/preferences.d/nosnap.pref: {}\n", e)),
    }

    Ok(ToolResult::text(log, ["✓".to_string(), format!("{} snaps", total), elapsed(start)]))
}

const SHRED_FORBIDDEN: &[&str] = &[
    "/etc", "/boot", "/usr", "/bin", "/sbin", "/lib", "/lib32", "/lib64", "/libx32", "/opt",
    "/srv", "/proc", "/sys", "/dev", "/var/lib", "/efi", "/snap",
];

static CANCELLED_UP_TO: AtomicU64 = AtomicU64::new(0);

thread_local! {
    static RUN_ID: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

static LAST_RUN: AtomicU64 = AtomicU64::new(0);

pub fn begin_run(run: u64) {
    let run = run.max(1);
    LAST_RUN.fetch_max(run, Ordering::SeqCst);
    RUN_ID.with(|r| r.set(run));
}

pub fn cancel_run(run: u64) {
    CANCELLED_UP_TO.fetch_max(run, Ordering::SeqCst);
}

pub fn run_cancelled(run: u64) -> bool {
    run <= CANCELLED_UP_TO.load(Ordering::SeqCst)
}

pub fn cancel() {
    cancel_run(LAST_RUN.load(Ordering::SeqCst));
}

fn cancelled() -> bool {
    let run = RUN_ID.with(|r| r.get());
    run != 0 && run <= CANCELLED_UP_TO.load(Ordering::SeqCst)
}

fn forbidden_folder(real: &Path, home: Option<&Path>) -> Option<&'static str> {
    if real == Path::new("/") || SHRED_FORBIDDEN.iter().any(|p| real.starts_with(p)) {
        return Some("system path");
    }
    if let Some(home) = home {
        if real == home || home.starts_with(real) {
            return Some("your whole home folder cannot be shredded");
        }
    }
    None
}

enum Shred {
    Done,
    Skipped,
    Stopped,
}

struct Meter<'a> {
    total: u64,
    done: u64,
    last: u32,
    report: &'a dyn Fn(u32),
}

impl Meter<'_> {
    fn add(&mut self, n: u64) {
        self.done = self.done.saturating_add(n);
        let pct = (self.done.saturating_mul(100) / self.total.max(1)).min(100) as u32;
        if pct != self.last {
            self.last = pct;
            (self.report)(pct);
        }
    }
}

fn overwrite_pass(file: &mut File, len: u64, buf: &mut [u8], random: Option<&mut u64>, meter: &mut Meter) -> std::io::Result<bool> {
    use std::io::{Seek, SeekFrom, Write};
    file.seek(SeekFrom::Start(0))?;
    let mut state = random;
    if state.is_none() {
        buf.fill(0);
    }
    let mut left = len;
    while left > 0 {
        if cancelled() {
            return Ok(false);
        }
        let n = left.min(buf.len() as u64) as usize;
        if let Some(st) = state.as_deref_mut() {
            fill_random(&mut buf[..n], st);
        }
        file.write_all(&buf[..n])?;
        left -= n as u64;
        meter.add(n as u64);
    }
    file.sync_data()?;
    Ok(true)
}

fn shred_file(log: &mut String, cache: &mut DirCache, path: &Path, me: u32, buf: &mut [u8], state: &mut u64, meter: &mut Meter) -> Shred {
    let raw = path.display().to_string();
    let Ok(meta) = std::fs::symlink_metadata(path) else { return Shred::Skipped };
    if meta.file_type().is_symlink() {
        return match safefs::unlink(cache, path, false) {
            Ok(()) => {
                log.push_str(&format!("removed link {}\n", raw));
                Shred::Done
            }
            Err(e) => {
                log.push_str(&format!("skipped {}: {}\n", raw, e));
                Shred::Skipped
            }
        };
    }
    if !meta.file_type().is_file() {
        log.push_str(&format!("skipped {}: not a regular file\n", raw));
        return Shred::Skipped;
    }
    if !is_root() && meta.uid() != me {
        log.push_str(&format!("skipped {}: not owned by you\n", raw));
        return Shred::Skipped;
    }
    if meta.nlink() > 1 {
        log.push_str(&format!("skipped {}: file has other hard links\n", raw));
        return Shred::Skipped;
    }
    let mut opened = safefs::open_nofollow(cache, path, libc::O_WRONLY);
    if matches!(&opened, Err(e) if e.raw_os_error() == Some(libc::EACCES))
        && meta.uid() == me
        && safefs::make_writable(cache, path, false).is_ok()
    {
        opened = safefs::open_nofollow(cache, path, libc::O_WRONLY);
    }
    let mut file = match opened {
        Ok(f) => f,
        Err(e) => {
            log.push_str(&format!("skipped {}: {}\n", raw, e));
            return Shred::Skipped;
        }
    };
    let same = file
        .metadata()
        .map(|m| m.is_file() && m.dev() == meta.dev() && m.ino() == meta.ino() && m.nlink() == 1)
        .unwrap_or(false);
    if !same {
        log.push_str(&format!("skipped {}: the file changed while it was being shredded\n", raw));
        return Shred::Skipped;
    }
    let len = meta.len();
    for pass in 0..4 {
        let random = if pass < 3 { Some(&mut *state) } else { None };
        match overwrite_pass(&mut file, len, buf, random, meter) {
            Ok(true) => {}
            Ok(false) => {
                log.push_str(&format!("stopped {}: partly overwritten and not deleted\n", raw));
                return Shred::Stopped;
            }
            Err(e) => {
                log.push_str(&format!("skipped {}: {}\n", raw, e));
                return Shred::Skipped;
            }
        }
    }
    let _ = file.set_len(0);
    let _ = file.sync_all();
    drop(file);
    let hidden = std::ffi::OsString::from(format!(".hans-shred-{:016x}", *state));
    let target = safefs::rename_within(cache, path, &hidden).unwrap_or_else(|_| path.to_path_buf());
    match safefs::unlink(cache, &target, false) {
        Ok(()) => {
            log.push_str(&format!("shredded {} ({})\n", raw, human_size(len)));
            Shred::Done
        }
        Err(e) => {
            log.push_str(&format!("overwritten but not deleted {}: {}\n", raw, e));
            Shred::Skipped
        }
    }
}

fn shred_target(raw: &str, meta: &std::fs::Metadata) -> Option<PathBuf> {
    let path = PathBuf::from(raw);
    if meta.file_type().is_symlink() || !meta.is_dir() {
        let parent = std::fs::canonicalize(path.parent()?).ok()?;
        return Some(parent.join(path.file_name()?));
    }
    std::fs::canonicalize(&path).ok()
}

pub fn shred(paths: Vec<String>, progress: &dyn Fn(u32)) -> Result<ToolResult, String> {
    let start = Instant::now();
    let me = uid();
    let home = super::home_dir().and_then(|h| std::fs::canonicalize(h).ok());
    let mut log = String::new();
    let mut files: Vec<PathBuf> = Vec::new();
    let mut folders: Vec<PathBuf> = Vec::new();
    for raw in &paths {
        let Ok(meta) = std::fs::symlink_metadata(raw) else {
            log.push_str(&format!("skipped {}: not found\n", raw));
            continue;
        };
        let Some(real) = shred_target(raw, &meta) else {
            log.push_str(&format!("skipped {}: cannot resolve path\n", raw));
            continue;
        };
        if let Some(reason) = forbidden_folder(&real, home.as_deref()) {
            log.push_str(&format!("skipped {}: {}\n", raw, reason));
            continue;
        }
        if meta.is_dir() {
            if !is_root() && meta.uid() != me {
                log.push_str(&format!("skipped {}: not owned by you\n", raw));
                continue;
            }
            let mut cache = DirCache::default();
            for entry in WalkDir::new(&real).follow_links(false).same_file_system(true) {
                let entry = match entry {
                    Ok(e) => e,
                    Err(e) => {
                        let at = e.path().map(|p| p.display().to_string()).unwrap_or_else(|| raw.clone());
                        log.push_str(&format!("skipped {}: cannot read ({})\n", at, e));
                        continue;
                    }
                };
                if entry.file_type().is_dir() {
                    if entry.metadata().map(|m| m.uid() == me && m.mode() & 0o300 != 0o300).unwrap_or(false) {
                        let _ = safefs::make_writable(&mut cache, entry.path(), true);
                    }
                    folders.push(entry.into_path());
                } else {
                    files.push(entry.into_path());
                }
            }
        } else {
            files.push(real);
        }
    }
    let total: u64 = files
        .iter()
        .map(|f| std::fs::symlink_metadata(f).map(|m| if m.is_file() { m.len() * 4 } else { 0 }).unwrap_or(0) + 1)
        .sum();
    let mut meter = Meter { total, done: 0, last: 0, report: progress };
    let mut done = 0usize;
    let mut stopped = false;
    let mut cache = DirCache::default();
    let mut buf = vec![0u8; CHUNK];
    let mut state: u64 = seed();
    for file in &files {
        if cancelled() {
            stopped = true;
            break;
        }
        let before = meter.done;
        let size = std::fs::symlink_metadata(file).map(|m| if m.is_file() { m.len() * 4 } else { 0 }).unwrap_or(0);
        match shred_file(&mut log, &mut cache, file, me, &mut buf, &mut state, &mut meter) {
            Shred::Done => done += 1,
            Shred::Skipped => {}
            Shred::Stopped => {
                stopped = true;
                break;
            }
        }
        let expected = before + size + 1;
        meter.add(expected.saturating_sub(meter.done));
    }
    if stopped {
        log.push_str("\nStopped by the user. Files that were not shredded yet were left in place.\n");
    } else {
        for dir in folders.iter().rev() {
            if let Err(e) = safefs::unlink(&mut cache, dir, true) {
                if e.raw_os_error() != Some(libc::ENOENT) {
                    log.push_str(&format!("folder not removed {}: {}\n", dir.display(), e));
                }
            }
        }
    }
    if !stopped && done == 0 && log.contains("skipped ") {
        return Err(log.trim().to_string());
    }
    let partial = log.contains("skipped ") || log.contains("not removed ") || log.contains("not deleted ");
    let status = if stopped {
        "stopped"
    } else if partial {
        "partial"
    } else {
        "✓"
    };
    Ok(ToolResult::text(log, [status.to_string(), done.to_string(), elapsed(start)]))
}

fn seed() -> u64 {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0);
    let mut bytes = [0u8; 8];
    let urandom = File::open("/dev/urandom").and_then(|mut f| f.read_exact(&mut bytes));
    let extra = if urandom.is_ok() { u64::from_le_bytes(bytes) } else { 0 };
    (nanos ^ extra ^ ((std::process::id() as u64) << 32)) | 1
}

const TMPFS_MAGIC: i64 = 0x0102_1994;
const RAMFS_MAGIC: i64 = 0x8584_58f6;
const CHUNK: usize = 1024 * 1024;
const FILE_LIMIT: u64 = 1024 * 1024 * 1024;

static ACTIVE_WIPE: std::sync::Mutex<Option<PathBuf>> = std::sync::Mutex::new(None);

struct WipeDir(PathBuf);

impl Drop for WipeDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
        if let Ok(mut active) = ACTIVE_WIPE.lock() {
            *active = None;
        }
        if let Some(marker) = wipe_marker() {
            let _ = std::fs::remove_file(marker);
        }
    }
}

fn wipe_marker() -> Option<PathBuf> {
    let state = std::env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| super::home_dir().map(|h| h.join(".local").join("state")))?;
    Some(state.join("hans-cleaner").join("wipe-in-progress"))
}

fn pid_alive(pid: u32) -> bool {
    super::process_alive(&Path::new("/proc").join(pid.to_string()))
}

fn remove_wipe_dir(dir: &Path) {
    let Some(name) = dir.file_name().and_then(|n| n.to_str()) else { return };
    let Some(pid) = name.strip_prefix(".hans-wipe-").and_then(|p| p.parse::<u32>().ok()) else { return };
    if pid != std::process::id() && pid_alive(pid) {
        return;
    }
    let Ok(meta) = std::fs::symlink_metadata(dir) else { return };
    if !meta.is_dir() || meta.uid() != uid() {
        return;
    }
    let only_fill = std::fs::read_dir(dir)
        .map(|entries| {
            entries.flatten().all(|e| {
                e.file_name().to_str().map(|n| n.starts_with("fill-")).unwrap_or(false)
                    && e.file_type().map(|t| t.is_file()).unwrap_or(false)
            })
        })
        .unwrap_or(false);
    if only_fill {
        let _ = std::fs::remove_dir_all(dir);
    }
}

fn remove_stale_wipes(folder: &Path) {
    let Ok(entries) = std::fs::read_dir(folder) else { return };
    for entry in entries.flatten() {
        if entry.file_name().to_string_lossy().starts_with(".hans-wipe-") {
            remove_wipe_dir(&entry.path());
        }
    }
}

pub fn recover_interrupted_wipe() {
    let Some(marker) = wipe_marker() else { return };
    let Ok(text) = std::fs::read_to_string(&marker) else { return };
    let dir = PathBuf::from(text.trim());
    if dir.is_absolute() {
        remove_wipe_dir(&dir);
        if let Some(parent) = dir.parent() {
            remove_stale_wipes(parent);
        }
    }
    if !dir.exists() {
        let _ = std::fs::remove_file(marker);
    }
}

pub fn abort_running() {
    cancel();
    super::search::kill_all();
    let active = ACTIVE_WIPE.lock().ok().and_then(|mut a| a.take());
    if let Some(dir) = active {
        let _ = std::fs::remove_dir_all(&dir);
        if let Some(marker) = wipe_marker() {
            let _ = std::fs::remove_file(marker);
        }
    }
}

pub fn wipe_free_space(target: Option<String>, progress: &dyn Fn(u32)) -> Result<ToolResult, String> {
    use std::io::Write;
    if is_root() {
        return Err("Run Hans Cleaner as your own user to wipe free space. As root it would also fill the space the system keeps in reserve.".to_string());
    }
    let start = Instant::now();
    let folder = target
        .map(PathBuf::from)
        .or_else(super::home_dir)
        .ok_or_else(|| "home directory not found".to_string())?;
    let mut folder = std::fs::canonicalize(&folder).map_err(|e| e.to_string())?;
    if !folder.is_dir() {
        return Err("not a folder".to_string());
    }
    {
        use std::os::unix::fs::MetadataExt;
        let writable = std::ffi::CString::new(folder.as_os_str().as_bytes())
            .map(|c| unsafe { libc::access(c.as_ptr(), libc::W_OK) } == 0)
            .unwrap_or(false);
        if !writable {
            let home = super::home_dir().and_then(|h| std::fs::canonicalize(h).ok());
            let same = home.as_ref().and_then(|h| Some(std::fs::metadata(h).ok()?.dev() == std::fs::metadata(&folder).ok()?.dev())).unwrap_or(false);
            match home {
                Some(h) if same => folder = h,
                _ => return Err("You cannot write to this drive as your own user, so its free space cannot be wiped.".to_string()),
            }
        }
    }
    let c_path = std::ffi::CString::new(folder.as_os_str().as_bytes()).map_err(|e| e.to_string())?;
    let mut fs: libc::statfs = unsafe { std::mem::zeroed() };
    if unsafe { libc::statfs(c_path.as_ptr(), &mut fs) } != 0 {
        return Err("statvfs failed".to_string());
    }
    let fs_type = fs.f_type as i64;
    if fs_type == TMPFS_MAGIC || fs_type == RAMFS_MAGIC {
        return Err("This folder is in memory (tmpfs), not on a disk. There is nothing to wipe.".to_string());
    }
    remove_stale_wipes(&folder);
    let free_at_start = (fs.f_bavail as u64).saturating_mul(fs.f_bsize as u64).max(1);
    let work = folder.join(format!(".hans-wipe-{}", std::process::id()));
    std::fs::create_dir(&work).map_err(|e| format!("cannot write to this folder: {}", e))?;
    let guard = WipeDir(work.clone());
    if let Ok(mut active) = ACTIVE_WIPE.lock() {
        *active = Some(work.clone());
    }
    if let Some(marker) = wipe_marker() {
        if let Some(parent) = marker.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(&marker, work.as_os_str().as_bytes());
    }
    let mut buf = vec![0u8; CHUNK];
    let mut state: u64 = seed();
    let mut written: u64 = 0;
    let mut index = 0u32;
    let mut stopped = false;
    let mut chunk = CHUNK;
    let mut last_report = 0u32;
    'files: loop {
        index += 1;
        let path = work.join(format!("fill-{:05}", index));
        let mut file = match std::fs::OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(f) => f,
            Err(e) if e.raw_os_error() == Some(libc::ENOSPC) || e.raw_os_error() == Some(libc::EDQUOT) => break,
            Err(e) => return Err(format!("cannot write to this folder: {}", e)),
        };
        let mut in_file: u64 = 0;
        loop {
            if cancelled() {
                stopped = true;
                let _ = file.sync_data();
                break 'files;
            }
            fill_random(&mut buf[..chunk], &mut state);
            match file.write_all(&buf[..chunk]) {
                Ok(()) => {
                    written += chunk as u64;
                    in_file += chunk as u64;
                    let pct = ((written.saturating_mul(100)) / free_at_start).min(99) as u32;
                    if pct != last_report {
                        last_report = pct;
                        progress(pct);
                    }
                    if in_file >= FILE_LIMIT {
                        let _ = file.sync_data();
                        continue 'files;
                    }
                }
                Err(e) if matches!(e.raw_os_error(), Some(libc::ENOSPC) | Some(libc::EDQUOT) | Some(libc::EFBIG)) => {
                    if chunk > 4096 {
                        chunk = 4096;
                        continue;
                    }
                    let _ = file.sync_data();
                    if e.raw_os_error() == Some(libc::EFBIG) {
                        chunk = CHUNK;
                        continue 'files;
                    }
                    break 'files;
                }
                Err(e) => {
                    drop(guard);
                    return Err(format!("write failed: {}", e));
                }
            }
        }
    }
    drop(guard);
    progress(100);
    let output = if stopped {
        format!("Stopped by the user after {}. The temporary files were removed.\n", human_size(written))
    } else {
        format!(
            "Overwrote {} of free space in {} and removed the temporary files.\n",
            human_size(written),
            folder.display()
        )
    };
    Ok(ToolResult::text(
        output,
        [human_size(written), if stopped { "stopped".to_string() } else { "✓".to_string() }, elapsed(start)],
    ))
}

#[cfg(test)]
mod keep_tests {
    use super::looks_like_copy;
    use std::path::Path;

    #[test]
    fn copies_are_recognised_by_name() {
        for p in ["a/big-copy.bin", "a/photo (1).jpg", "a/photo(2).jpg", "a/report - Copy.pdf", "a/rapor kopyası.pdf", "a/x_2.iso", "a/Copy of notes.txt"] {
            assert!(looks_like_copy(Path::new(p)), "{}", p);
        }
        for p in ["a/big.bin", "a/photo.jpg", "a/IMG_2041.jpg", "a/ubuntu-24.04.iso", "a/report.pdf", "a/track01.flac"] {
            assert!(!looks_like_copy(Path::new(p)), "{}", p);
        }
    }
}
