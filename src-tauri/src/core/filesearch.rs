use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use walkdir::WalkDir;

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Query {
    pub root: Option<String>,
    pub name: String,
    pub ext: String,
    pub min_size: Option<u64>,
    pub max_size: Option<u64>,
    pub newer_days: Option<u64>,
    pub older_days: Option<u64>,
    pub newer_mins: Option<u64>,
    pub older_mins: Option<u64>,
    pub time_field: String,
    pub kind: String,
    pub hidden: bool,
    pub regex: bool,
    pub case_sensitive: bool,
    pub invert: bool,
    pub empty: bool,
    pub readable: bool,
    pub writable: bool,
    pub executable: bool,
    pub owner: String,
    pub group: String,
    pub as_root: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Hit {
    pub path: String,
    pub size: u64,
    pub modified: u64,
    pub dir: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Found {
    pub hits: Vec<Hit>,
    pub scanned: u64,
    pub truncated: bool,
    pub stopped: bool,
    pub root: String,
}

pub const MAX_HITS: usize = 2000;
const SKIP: &[&str] = &["/proc", "/sys", "/dev", "/run", "/tmp/.X11-unix"];

static RUN: AtomicU64 = AtomicU64::new(0);
static SCANNED: AtomicU64 = AtomicU64::new(0);

pub fn begin() -> u64 {
    SCANNED.store(0, Ordering::Relaxed);
    RUN.fetch_add(1, Ordering::SeqCst) + 1
}

pub fn cancel() {
    RUN.fetch_add(1, Ordering::SeqCst);
}

pub fn scanned() -> u64 {
    SCANNED.load(Ordering::Relaxed)
}

pub struct Pattern {
    sensitive: bool,
    parts: Vec<String>,
    anchored_start: bool,
    anchored_end: bool,
}

impl Pattern {
    #[cfg(test)]
    pub fn new(text: &str) -> Option<Pattern> {
        Self::with_case(text, false)
    }

    pub fn with_case(text: &str, sensitive: bool) -> Option<Pattern> {
        let t = if sensitive { text.trim().to_string() } else { text.trim().to_lowercase() };
        if t.is_empty() {
            return None;
        }
        if !t.contains(['*', '?']) {
            return Some(Pattern { parts: vec![t], anchored_start: false, anchored_end: false, sensitive });
        }
        Some(Pattern {
            sensitive,
            anchored_start: !t.starts_with('*'),
            anchored_end: !t.ends_with('*'),
            parts: t.split('*').filter(|p| !p.is_empty()).map(String::from).collect(),
        })
    }

    fn part_at(hay: &[char], part: &[char], at: usize) -> bool {
        at + part.len() <= hay.len() && part.iter().zip(&hay[at..]).all(|(p, h)| *p == '?' || p == h)
    }

    fn find(hay: &[char], part: &[char], from: usize) -> Option<usize> {
        (from..=hay.len().saturating_sub(part.len())).find(|&i| Self::part_at(hay, part, i))
    }

    pub fn matches(&self, name: &str) -> bool {
        let hay: Vec<char> = if self.sensitive { name.chars().collect() } else { name.to_lowercase().chars().collect() };
        if self.parts.is_empty() {
            return true;
        }
        if self.parts.len() == 1 && !self.anchored_start && !self.anchored_end {
            let p: Vec<char> = self.parts[0].chars().collect();
            return Self::find(&hay, &p, 0).is_some();
        }
        let mut pos = 0;
        for (i, part) in self.parts.iter().enumerate() {
            let p: Vec<char> = part.chars().collect();
            let last = i == self.parts.len() - 1;
            if i == 0 && self.anchored_start {
                if !Self::part_at(&hay, &p, 0) {
                    return false;
                }
                pos = p.len();
            } else if last && self.anchored_end {
                if hay.len() < p.len() || hay.len() - p.len() < pos {
                    return false;
                }
                return Self::part_at(&hay, &p, hay.len() - p.len());
            } else {
                match Self::find(&hay, &p, pos) {
                    Some(at) => pos = at + p.len(),
                    None => return false,
                }
            }
        }
        !self.anchored_end || pos == hay.len()
    }
}

fn extensions(text: &str) -> Vec<String> {
    text.split([',', ' ', ';'])
        .map(|e| e.trim().trim_start_matches("*.").trim_start_matches('.').to_lowercase())
        .filter(|e| !e.is_empty())
        .collect()
}

enum NameRule {
    Glob(Pattern),
    Regex(regex::Regex),
}

impl NameRule {
    fn matches(&self, name: &str) -> bool {
        match self {
            NameRule::Glob(p) => p.matches(name),
            NameRule::Regex(r) => r.is_match(name),
        }
    }
}

fn name_rule(q: &Query) -> Result<Option<NameRule>, String> {
    if q.name.trim().is_empty() {
        return Ok(None);
    }
    if q.regex {
        return regex::RegexBuilder::new(q.name.trim())
            .case_insensitive(!q.case_sensitive)
            .size_limit(1 << 20)
            .build()
            .map(|r| Some(NameRule::Regex(r)))
            .map_err(|_| "bad-regex".to_string());
    }
    Ok(Pattern::with_case(&q.name, q.case_sensitive).map(NameRule::Glob))
}

fn id_by_name(file: &str, name: &str) -> Option<u32> {
    let name = name.trim();
    if let Ok(n) = name.parse::<u32>() {
        return Some(n);
    }
    std::fs::read_to_string(file).ok()?.lines().find_map(|l| {
        let f: Vec<&str> = l.split(':').collect();
        (f.first() == Some(&name)).then(|| f.get(2)?.parse().ok()).flatten()
    })
}

fn can(path: &Path, mode: libc::c_int) -> bool {
    use std::os::unix::ffi::OsStrExt;
    let Ok(c) = std::ffi::CString::new(path.as_os_str().as_bytes()) else { return false };
    unsafe { libc::access(c.as_ptr(), mode) == 0 }
}

fn is_empty_dir(path: &Path) -> bool {
    std::fs::read_dir(path).map(|mut d| d.next().is_none()).unwrap_or(false)
}

fn secs(t: SystemTime) -> u64 {
    t.duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

pub fn search(q: &Query, home: &Path) -> Result<Found, String> {
    let run = begin();
    let root = match q.root.as_deref().map(str::trim).filter(|r| !r.is_empty()) {
        Some("~") => home.to_path_buf(),
        Some(r) if r.starts_with("~/") => home.join(&r[2..]),
        Some(r) => PathBuf::from(r),
        None => home.to_path_buf(),
    };
    if !root.is_absolute() {
        return Err("invalid".to_string());
    }
    let root = std::fs::canonicalize(&root).map_err(|_| "missing".to_string())?;
    if !root.is_dir() {
        return Err("missing".to_string());
    }
    let rule = name_rule(q)?;
    let owner = match q.owner.trim() {
        "" => None,
        o => Some(id_by_name("/etc/passwd", o).ok_or("bad-owner")?),
    };
    let group = match q.group.trim() {
        "" => None,
        g => Some(id_by_name("/etc/group", g).ok_or("bad-owner")?),
    };
    let exts = extensions(&q.ext);
    let now = SystemTime::now();
    let span = |days: Option<u64>, mins: Option<u64>| match (days, mins) {
        (None, None) => None,
        (d, m) => Some(now - Duration::from_secs(d.unwrap_or(0) * 86400 + m.unwrap_or(0) * 60)),
    };
    let newer = span(q.newer_days, q.newer_mins);
    let older = span(q.older_days, q.older_mins);
    let want_files = q.kind != "folders";
    let want_dirs = q.kind == "folders" || q.kind == "both";
    let mut hits = Vec::new();
    let mut truncated = false;
    let mut stopped = false;
    let walker = WalkDir::new(&root).follow_links(false).same_file_system(true).into_iter().filter_entry(|e| {
        if e.depth() == 0 {
            return true;
        }
        let p = e.path();
        if SKIP.iter().any(|s| p == Path::new(s)) {
            return false;
        }
        q.hidden || !e.file_name().to_string_lossy().starts_with('.')
    });
    for entry in walker.filter_map(Result::ok) {
        if entry.depth() == 0 {
            continue;
        }
        let n = SCANNED.fetch_add(1, Ordering::Relaxed);
        if n.is_multiple_of(256) && RUN.load(Ordering::SeqCst) != run {
            stopped = true;
            break;
        }
        let ft = entry.file_type();
        let is_dir = ft.is_dir();
        if (is_dir && !want_dirs) || (!is_dir && !want_files) || ft.is_symlink() {
            continue;
        }
        let name = entry.file_name().to_string_lossy();
        if let Some(r) = &rule {
            if r.matches(&name) == q.invert {
                continue;
            }
        }
        if !exts.is_empty() && !is_dir {
            let lower = name.to_lowercase();
            if !exts.iter().any(|e| lower.ends_with(&format!(".{}", e))) {
                continue;
            }
        }
        let Ok(meta) = entry.metadata() else { continue };
        let size = if is_dir { 0 } else { meta.len() };
        if !is_dir && (q.min_size.map(|m| size < m).unwrap_or(false) || q.max_size.map(|m| size > m).unwrap_or(false)) {
            continue;
        }
        if q.empty && !(if is_dir { is_empty_dir(entry.path()) } else { size == 0 }) {
            continue;
        }
        {
            use std::os::unix::fs::MetadataExt;
            if owner.map(|u| meta.uid() != u).unwrap_or(false) || group.map(|g| meta.gid() != g).unwrap_or(false) {
                continue;
            }
        }
        let path = entry.path();
        if (q.readable && !can(path, libc::R_OK)) || (q.writable && !can(path, libc::W_OK)) || (q.executable && !can(path, libc::X_OK)) {
            continue;
        }
        let modified = match q.time_field.as_str() {
            "accessed" => meta.accessed().unwrap_or(UNIX_EPOCH),
            "changed" => {
                use std::os::unix::fs::MetadataExt;
                UNIX_EPOCH + Duration::from_secs(meta.ctime().max(0) as u64)
            }
            _ => meta.modified().unwrap_or(UNIX_EPOCH),
        };
        if newer.map(|t| modified < t).unwrap_or(false) || older.map(|t| modified > t).unwrap_or(false) {
            continue;
        }
        if hits.len() >= MAX_HITS {
            truncated = true;
            break;
        }
        hits.push(Hit { path: entry.path().to_string_lossy().to_string(), size, modified: secs(modified), dir: is_dir });
    }
    hits.sort_by(|a, b| b.size.cmp(&a.size).then(b.modified.cmp(&a.modified)));
    Ok(Found { hits, scanned: scanned(), truncated, stopped, root: root.to_string_lossy().to_string() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn name_patterns() {
        let p = Pattern::new("report").unwrap();
        assert!(p.matches("Annual_Report_2024.pdf"));
        assert!(!p.matches("notes.txt"));
        let g = Pattern::new("*.iso").unwrap();
        assert!(g.matches("ubuntu.ISO"));
        assert!(!g.matches("ubuntu.iso.part"));
        let s = Pattern::new("img_????.jpg").unwrap();
        assert!(s.matches("IMG_2024.jpg"));
        assert!(!s.matches("IMG_24.jpg"));
        let m = Pattern::new("back*up*").unwrap();
        assert!(m.matches("backup-old"));
        assert!(m.matches("back_and_up"));
        assert!(!m.matches("xbackup"));
        assert!(Pattern::new("  ").is_none());
        assert_eq!(extensions(".mp4, *.MKV avi"), vec!["mp4", "mkv", "avi"]);
    }
}

#[cfg(test)]
mod real {
    #[test]
    #[ignore]
    fn real_read_only() {
        let home = super::super::home_dir().unwrap();
        let t = std::time::Instant::now();
        let q = super::Query { name: "*.png".to_string(), kind: "files".to_string(), ..Default::default() };
        let f = super::search(&q, &home).unwrap();
        println!("search png: {} hits, {} scanned, {:?}, truncated {}", f.hits.len(), f.scanned, t.elapsed(), f.truncated);
        let hosts = super::super::hosts::list().unwrap();
        println!("hosts: {:?}", hosts.iter().map(|e| (e.ip.clone(), e.names.clone(), e.enabled, e.locked)).collect::<Vec<_>>());
    }
}

#[cfg(test)]
mod more_tests {
    use super::*;

    #[test]
    fn case_regex_and_owner_names() {
        let p = Pattern::with_case("Report", true).unwrap();
        assert!(p.matches("Report.pdf") && !p.matches("report.pdf"));
        let q = Query { name: "^img_\\d{4}\\.jpe?g$".to_string(), regex: true, ..Default::default() };
        let r = name_rule(&q).unwrap().unwrap();
        assert!(r.matches("IMG_2024.jpeg") && !r.matches("IMG_24.jpg"));
        let bad = Query { name: "(".to_string(), regex: true, ..Default::default() };
        assert_eq!(name_rule(&bad).err().as_deref(), Some("bad-regex"));
        assert_eq!(id_by_name("/etc/passwd", "root"), Some(0));
        assert_eq!(id_by_name("/etc/passwd", "1234"), Some(1234));
        assert_eq!(id_by_name("/etc/passwd", "no-such-user-hans"), None);
    }
}
