pub mod browsers;
pub mod cleaner;
pub mod cli;
pub mod custom;
pub mod guard;
pub mod helper;
pub mod integration;
pub mod leftovers;
pub mod safefs;
pub mod scanner;
pub mod search;
pub mod filesearch;
pub mod hosts;
pub mod packages;
pub mod startup;
pub mod sysinfo;
pub mod system;
pub mod update;
pub mod targets;
pub mod tools;
pub mod trash;

#[cfg(test)]
mod sandbox_tests;

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Serialize, Deserialize, Default, Clone)]
pub struct ItemResult {
    pub id: String,
    pub bytes: u64,
    pub files: u64,
    pub error: Option<String>,
    pub failed: u64,
    pub failure: Option<String>,
    pub paths: Vec<String>,
}

impl ItemResult {
    pub fn new(id: &str) -> Self {
        ItemResult {
            id: id.to_string(),
            ..Default::default()
        }
    }

    pub fn with_error(id: &str, code: &str) -> Self {
        ItemResult {
            id: id.to_string(),
            error: Some(code.to_string()),
            ..Default::default()
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug)]
pub enum Scope {
    All,
    Home,
    System,
}

impl Scope {
    pub fn includes_home(self) -> bool {
        self != Scope::System
    }

    pub fn includes_system(self) -> bool {
        self != Scope::Home
    }
}

fn error_rank(code: &str) -> u8 {
    match code {
        "missing" => 0,
        "unsupported" => 1,
        "notimpl" => 2,
        _ => 3,
    }
}

pub fn merge_results(a: Option<ItemResult>, b: Option<ItemResult>) -> Option<ItemResult> {
    match (a, b) {
        (None, None) => None,
        (Some(x), None) | (None, Some(x)) => Some(x),
        (Some(mut x), Some(y)) => {
            match (&x.error, &y.error) {
                (Some(e), None) => {
                    let mut y = y;
                    if e == "denied" && y.failure.is_none() {
                        y.failure = Some(e.clone());
                    }
                    return Some(y);
                }
                (None, Some(e)) => {
                    if e == "denied" && x.failure.is_none() {
                        x.failure = Some(e.clone());
                    }
                    return Some(x);
                }
                (Some(ex), Some(ey)) => {
                    return Some(if error_rank(ey) > error_rank(ex) {
                        y
                    } else {
                        x
                    });
                }
                (None, None) => {}
            }
            x.bytes += y.bytes;
            x.files += y.files;
            x.failed += y.failed;
            if x.failure.is_none() {
                x.failure = y.failure;
            }
            x.paths.extend(y.paths);
            Some(x)
        }
    }
}

pub const MAX_LISTED: usize = 300;

pub fn process_alive(proc_dir: &Path) -> bool {
    std::fs::read_to_string(proc_dir.join("stat"))
        .ok()
        .and_then(|stat| stat.rsplit_once(") ").map(|(_, rest)| !rest.starts_with(['Z', 'X'])))
        .unwrap_or(false)
}

static CANCEL_GEN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static ACTIVE_GEN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

pub fn cancel_operation() {
    CANCEL_GEN.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
}

pub fn begin_operation() {
    ACTIVE_GEN.store(CANCEL_GEN.load(std::sync::atomic::Ordering::SeqCst), std::sync::atomic::Ordering::SeqCst);
}

pub fn cancelled() -> bool {
    CANCEL_GEN.load(std::sync::atomic::Ordering::Relaxed) != ACTIVE_GEN.load(std::sync::atomic::Ordering::Relaxed)
}

pub fn is_root() -> bool {
    unsafe { libc::geteuid() == 0 }
}

pub fn uid() -> u32 {
    unsafe { libc::geteuid() }
}

pub fn error_code(err: &std::io::Error) -> &'static str {
    match err.raw_os_error() {
        Some(libc::EACCES) => "denied",
        Some(libc::EPERM) => "immutable",
        Some(libc::EROFS) => "readonly",
        Some(libc::EBUSY) | Some(libc::ETXTBSY) => "busy",
        Some(libc::ENOENT) => "missing",
        _ => "unsupported",
    }
}

pub fn which(name: &str) -> Option<PathBuf> {
    const FALLBACK: &[&str] = &[
        "/usr/local/sbin",
        "/usr/local/bin",
        "/usr/sbin",
        "/usr/bin",
        "/sbin",
        "/bin",
    ];
    let mut dirs: Vec<PathBuf> = std::env::var_os("PATH")
        .map(|paths| std::env::split_paths(&paths).collect())
        .unwrap_or_default();
    dirs.extend(FALLBACK.iter().map(PathBuf::from));
    dirs.into_iter()
        .map(|dir| dir.join(name))
        .find(|p| p.is_file())
}

pub fn command_exists(name: &str) -> bool {
    which(name).is_some()
}

pub const PROBE_SECS: Option<u64> = Some(60);
pub const ACTION_SECS: Option<u64> = None;

pub fn run(
    cmd: &mut std::process::Command,
    secs: Option<u64>,
    input: Option<&[u8]>,
) -> std::io::Result<std::process::Output> {
    use std::io::{Read, Write};
    use std::process::Stdio;
    use std::time::{Duration, Instant};
    fn timed_out() -> std::io::Error {
        std::io::Error::new(std::io::ErrorKind::TimedOut, "command timed out")
    }
    fn reader<R: Read + Send + 'static>(pipe: Option<R>) -> std::sync::mpsc::Receiver<Vec<u8>> {
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let mut buf = Vec::new();
            if let Some(mut p) = pipe {
                let _ = p.read_to_end(&mut buf);
            }
            let _ = tx.send(buf);
        });
        rx
    }
    cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
    if input.is_some() {
        cmd.stdin(Stdio::piped());
    }
    let mut child = cmd.spawn()?;
    let out_reader = reader(child.stdout.take());
    let err_reader = reader(child.stderr.take());
    if let (Some(data), Some(mut stdin)) = (input, child.stdin.take()) {
        let data = data.to_vec();
        std::thread::spawn(move || {
            let _ = stdin.write_all(&data);
        });
    }
    let deadline = secs.map(|s| Instant::now() + Duration::from_secs(s));
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => {}
            Err(e) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(e);
            }
        }
        if deadline.map(|d| Instant::now() >= d).unwrap_or(false) {
            let _ = child.kill();
            let _ = child.wait();
            return Err(timed_out());
        }
        std::thread::sleep(Duration::from_millis(50));
    };
    let grace = Duration::from_secs(10);
    let stdout = out_reader.recv_timeout(grace).map_err(|_| timed_out())?;
    let stderr = err_reader.recv_timeout(grace).map_err(|_| timed_out())?;
    Ok(std::process::Output {
        status,
        stdout,
        stderr,
    })
}

pub fn home_dir() -> Option<PathBuf> {
    dirs::home_dir()
}

pub fn command(name: &str) -> std::process::Command {
    let mut cmd = std::process::Command::new(which(name).unwrap_or_else(|| PathBuf::from(name)));
    cmd.env("LC_ALL", "C")
        .env("LANG", "C")
        .env("DEBIAN_FRONTEND", "noninteractive")
        .stdin(std::process::Stdio::null());
    cmd
}

pub fn expand_excludes(raw: &[String], home: &Path) -> Vec<PathBuf> {
    raw.iter()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .filter_map(|s| {
            let p = if s == "~" {
                home.to_path_buf()
            } else if let Some(rest) = s.strip_prefix("~/") {
                home.join(rest)
            } else {
                PathBuf::from(s)
            };
            if !p.is_absolute() {
                return None;
            }
            Some(std::fs::canonicalize(&p).unwrap_or(p))
        })
        .collect()
}

pub const KEEP_FILE_BACKUPS: usize = 20;

fn backup_stamp(file: &str, base: &str) -> Option<(u128, u64)> {
    let rest = file.strip_prefix(base)?.strip_prefix('.')?;
    let (stamp, n) = match rest.split_once('-') {
        Some((a, b)) => (a, b.parse().ok()?),
        None => (rest, 0),
    };
    if stamp.is_empty() || !stamp.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    Some((stamp.parse().ok()?, n))
}

pub fn prune_file_backups(dir: &Path, base: &str, keep: usize) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut list: Vec<((u128, u64), PathBuf)> = entries
        .flatten()
        .filter(|e| e.file_type().map(|t| t.is_file()).unwrap_or(false))
        .filter_map(|e| backup_stamp(&e.file_name().to_string_lossy(), base).map(|k| (k, e.path())))
        .collect();
    list.sort_by(|a, b| b.0.cmp(&a.0));
    for (_, path) in list.into_iter().skip(keep) {
        let _ = std::fs::remove_file(path);
    }
}

pub fn human_size(bytes: u64) -> String {
    if bytes == 0 {
        return "0 B".to_string();
    }
    let units = ["B", "KiB", "MiB", "GiB", "TiB"];
    let mut value = bytes as f64;
    let mut i = 0;
    while value >= 1024.0 && i < units.len() - 1 {
        value /= 1024.0;
        i += 1;
    }
    if value >= 10.0 {
        format!("{:.0} {}", value, units[i])
    } else {
        format!("{:.1} {}", value, units[i])
    }
}
