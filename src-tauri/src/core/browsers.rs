use super::guard::Guard;
use super::safefs::{self, DirCache};
use super::scanner::Context;
use super::cleaner::remove_once;
use super::{error_code, ItemResult, MAX_LISTED};
use rusqlite::{Connection, OpenFlags};
use std::path::{Path, PathBuf};
use std::time::Duration;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Task {
    History,
    Cookies,
    Session,
    Forms,
    Passwords,
    Vacuum,
    SiteData,
}

#[derive(Clone, Copy, PartialEq)]
enum Engine {
    Gecko,
    Chromium,
    Epiphany,
    Falkon,
    Konqueror,
}

struct Profile {
    engine: Engine,
    dir: PathBuf,
    lock: PathBuf,
    processes: &'static [&'static str],
}

const GECKO_ROOTS: &[(&str, &[&str])] = &[
    (
        ".mozilla/firefox",
        &["firefox", "firefox-bin", "firefox-esr"],
    ),
    (
        ".config/mozilla/firefox",
        &["firefox", "firefox-bin", "firefox-esr"],
    ),
    (
        "snap/firefox/common/.mozilla/firefox",
        &["firefox", "firefox-bin"],
    ),
    (
        ".var/app/org.mozilla.firefox/.mozilla/firefox",
        &["firefox", "firefox-bin"],
    ),
    (".librewolf", &["librewolf", "librewolf-bin"]),
    (
        ".var/app/io.gitlab.librewolf-community/.librewolf",
        &["librewolf", "librewolf-bin"],
    ),
    (".waterfox", &["waterfox", "waterfox-bin"]),
    (".floorp", &["floorp", "floorp-bin"]),
    (".zen", &["zen", "zen-bin"]),
];

const CHROMIUM_PROCESSES: &[(&str, &[&str])] = &[
    ("google-chrome", &["chrome"]),
    ("chromium", &["chromium", "chromium-browse", "chrome"]),
    ("Brave-Browser", &["brave", "chrome"]),
    ("vivaldi", &["vivaldi-bin", "vivaldi"]),
    ("microsoft-edge", &["msedge"]),
    ("opera", &["opera"]),
];

const EPIPHANY_PROCESSES: &[&str] = &["epiphany", "epiphany-browser", "epiphany-search-provider"];
const FALKON_PROCESSES: &[&str] = &["falkon"];
const KONQUEROR_PROCESSES: &[&str] = &["konqueror"];

const EPIPHANY_ROOTS: &[&str] = &[".local/share/epiphany", ".var/app/org.gnome.Epiphany/data/epiphany"];
const FALKON_ROOTS: &[&str] = &[".config/falkon/profiles", ".var/app/org.kde.falkon/config/falkon/profiles"];
const KONQUEROR_ROOTS: &[&str] = &[".local/share/konqueror"];

pub const OTHER_BROWSER_ROOTS: &[&str] = &[
    ".local/share/epiphany",
    ".config/falkon",
    ".local/share/konqueror",
];

const CHROMIUM_SITE_DATA: &[&str] = &[
    "Local Storage",
    "Session Storage",
    "IndexedDB",
    "databases",
    "File System",
    "Service Worker/Database",
    "Shared Storage",
    "WebStorage",
];

const EPIPHANY_SITE_DATA: &[&str] = &["localstorage", "databases", "indexeddb", "serviceworkers", "storage"];

const FIREFOX_PROCESSES: &[&str] = &["firefox", "firefox-bin", "firefox-esr"];
const BRAVE_PROCESSES: &[&str] = &["brave"];

pub fn cache_owner(home: &Path, path: &Path) -> Option<&'static [&'static str]> {
    let rel = path.strip_prefix(home).unwrap_or(path).to_string_lossy();
    if rel.contains("mozilla") {
        return Some(FIREFOX_PROCESSES);
    }
    if rel.contains("BraveSoftware") {
        return Some(BRAVE_PROCESSES);
    }
    if rel.contains("epiphany") {
        return Some(EPIPHANY_PROCESSES);
    }
    if rel.contains("falkon") {
        return Some(FALKON_PROCESSES);
    }
    if rel.contains("konqueror") {
        return Some(KONQUEROR_PROCESSES);
    }
    CHROMIUM_PROCESSES
        .iter()
        .find(|(key, _)| rel.contains(key))
        .map(|(_, p)| *p)
}

pub fn any_running(names: &[&str]) -> bool {
    process_running(names)
}

pub const GECKO_HISTORY_SQL: &[&str] = &[
    "CREATE TEMP TABLE hans_keep (id INTEGER PRIMARY KEY)",
    "INSERT OR IGNORE INTO hans_keep SELECT fk FROM moz_bookmarks WHERE fk IS NOT NULL",
    "INSERT OR IGNORE INTO hans_keep SELECT place_id FROM moz_keywords WHERE place_id IS NOT NULL",
    "DELETE FROM moz_historyvisits_extra",
    "DELETE FROM moz_historyvisits",
    "DELETE FROM moz_inputhistory",
    "DELETE FROM moz_places_metadata_search_queries",
    "DELETE FROM moz_places_metadata",
    "DELETE FROM moz_previews_tombstones",
    "DELETE FROM moz_annos WHERE anno_attribute_id IN (SELECT id FROM moz_anno_attributes WHERE name LIKE 'downloads/%')",
    "DELETE FROM moz_annos WHERE place_id NOT IN (SELECT id FROM hans_keep)",
    "DELETE FROM moz_places_extra WHERE place_id NOT IN (SELECT id FROM hans_keep)",
    "DELETE FROM moz_places WHERE id NOT IN (SELECT id FROM hans_keep)",
    "UPDATE moz_places SET visit_count = 0, last_visit_date = NULL",
    "DELETE FROM moz_origins WHERE id NOT IN (SELECT origin_id FROM moz_places WHERE origin_id IS NOT NULL)",
];

const CHROMIUM_HISTORY_FILES: &[&str] = &[
    "History",
    "History-journal",
    "Visited Links",
    "Top Sites",
    "Top Sites-journal",
    "Shortcuts",
    "Shortcuts-journal",
    "Network Action Predictor",
    "Network Action Predictor-journal",
    "History Provider Cache",
    "Media History",
    "Media History-journal",
];

const CHROMIUM_COOKIE_FILES: &[&str] = &[
    "Cookies",
    "Cookies-journal",
    "Network/Cookies",
    "Network/Cookies-journal",
];

const CHROMIUM_SESSION_FILES: &[&str] = &[
    "Current Session",
    "Current Tabs",
    "Last Session",
    "Last Tabs",
];

const CHROMIUM_PASSWORD_FILES: &[&str] = &[
    "Login Data",
    "Login Data-journal",
    "Login Data For Account",
    "Login Data For Account-journal",
];

const CHROMIUM_DATABASES: &[&str] = &[
    "History",
    "Cookies",
    "Network/Cookies",
    "Web Data",
    "Favicons",
    "Top Sites",
    "Shortcuts",
    "Login Data",
    "Network Action Predictor",
];

const GECKO_COOKIE_FILES: &[&str] = &["cookies.sqlite", "cookies.sqlite-wal", "cookies.sqlite-shm"];
const GECKO_FORM_FILES: &[&str] = &[
    "formhistory.sqlite",
    "formhistory.sqlite-wal",
    "formhistory.sqlite-shm",
];
const GECKO_PASSWORD_FILES: &[&str] = &["logins.json", "logins-backup.json"];
const GECKO_SESSION_FILES: &[&str] = &["sessionstore.jsonlz4", "sessionCheckpoints.json"];

fn gecko_profiles(home: &Path, out: &mut Vec<Profile>) {
    for (rel, processes) in GECKO_ROOTS {
        let Ok(entries) = std::fs::read_dir(home.join(rel)) else {
            continue;
        };
        for entry in entries.flatten() {
            let dir = entry.path();
            if !dir.is_dir() || !(dir.join("prefs.js").exists() || dir.join("places.sqlite").exists()) {
                continue;
            }
            let dir = std::fs::canonicalize(&dir).unwrap_or(dir);
            out.push(Profile {
                engine: Engine::Gecko,
                lock: dir.join("lock"),
                dir,
                processes,
            });
        }
    }
}

fn chromium_processes(root: &str) -> &'static [&'static str] {
    CHROMIUM_PROCESSES
        .iter()
        .find(|(key, _)| root.contains(key))
        .map(|(_, p)| *p)
        .unwrap_or(&["chrome"])
}

fn is_chromium_profile(dir: &Path) -> bool {
    dir.join("Preferences").exists() || dir.join("History").exists()
}

fn chromium_profiles(home: &Path, out: &mut Vec<Profile>) {
    for pattern in super::targets::CHROMIUM_ROOTS {
        let Some(rel) = pattern.strip_prefix("~/") else {
            continue;
        };
        let root = home.join(rel);
        let root = std::fs::canonicalize(&root).unwrap_or(root);
        let Ok(entries) = std::fs::read_dir(&root) else {
            continue;
        };
        let processes = chromium_processes(rel);
        let lock = root.join("SingletonLock");
        if is_chromium_profile(&root) {
            out.push(Profile {
                engine: Engine::Chromium,
                dir: root.clone(),
                lock: lock.clone(),
                processes,
            });
        }
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            let dir = entry.path();
            if !dir.is_dir() || !(name == "Default" || name.starts_with("Profile ")) {
                continue;
            }
            let dir = std::fs::canonicalize(&dir).unwrap_or(dir);
            if is_chromium_profile(&dir) {
                out.push(Profile {
                    engine: Engine::Chromium,
                    dir,
                    lock: lock.clone(),
                    processes,
                });
            }
        }
    }
}

fn other_profiles(home: &Path, out: &mut Vec<Profile>) {
    for rel in EPIPHANY_ROOTS {
        let dir = home.join(rel);
        let marker = ["ephy-history.db", "session_state.xml", "cookies.sqlite", "bookmarks.gvdb", "localstorage"]
            .iter()
            .any(|n| dir.join(n).exists());
        if marker {
            let dir = std::fs::canonicalize(&dir).unwrap_or(dir);
            out.push(Profile { engine: Engine::Epiphany, lock: PathBuf::new(), dir, processes: EPIPHANY_PROCESSES });
        }
    }
    for rel in FALKON_ROOTS {
        let Ok(entries) = std::fs::read_dir(home.join(rel)) else { continue };
        for entry in entries.flatten() {
            let dir = entry.path();
            if dir.is_dir() && dir.join("browsedata.db").exists() {
                let dir = std::fs::canonicalize(&dir).unwrap_or(dir);
                out.push(Profile { engine: Engine::Falkon, lock: PathBuf::new(), dir, processes: FALKON_PROCESSES });
            }
        }
    }
    for rel in KONQUEROR_ROOTS {
        let dir = home.join(rel);
        if dir.join("konq_history").exists() || !webengine_dirs(&dir).is_empty() {
            let dir = std::fs::canonicalize(&dir).unwrap_or(dir);
            out.push(Profile { engine: Engine::Konqueror, lock: PathBuf::new(), dir, processes: KONQUEROR_PROCESSES });
        }
    }
}

fn webengine_dirs(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(dir.join("QtWebEngine")) else { return Vec::new() };
    let mut out: Vec<PathBuf> = entries
        .flatten()
        .filter(|e| e.file_type().map(|t| t.is_dir()).unwrap_or(false))
        .map(|e| e.path())
        .collect();
    out.sort();
    out
}

fn profiles(home: &Path) -> Vec<Profile> {
    let mut out = Vec::new();
    gecko_profiles(home, &mut out);
    chromium_profiles(home, &mut out);
    other_profiles(home, &mut out);
    out
}

fn looks_like_profile(dir: &Path) -> bool {
    ["prefs.js", "places.sqlite", "Preferences", "History", "Local State"]
        .iter()
        .any(|f| dir.join(f).exists())
}

pub fn linked_profile_targets(home: &Path) -> Vec<PathBuf> {
    let mut roots: Vec<PathBuf> = GECKO_ROOTS.iter().map(|(rel, _)| home.join(rel)).collect();
    roots.extend(
        super::targets::CHROMIUM_ROOTS
            .iter()
            .filter_map(|p| p.strip_prefix("~/"))
            .map(|rel| home.join(rel)),
    );
    let mut links = Vec::new();
    for root in roots {
        links.push(root.clone());
        if let Ok(entries) = std::fs::read_dir(&root) {
            links.extend(entries.flatten().map(|e| e.path()));
        }
    }
    let mut out: Vec<PathBuf> = Vec::new();
    for link in links {
        let is_link = std::fs::symlink_metadata(&link).map(|m| m.file_type().is_symlink()).unwrap_or(false);
        if !is_link {
            continue;
        }
        let Ok(target) = std::fs::canonicalize(&link) else { continue };
        if !target.is_dir() || target == Path::new("/") || home.starts_with(&target) {
            continue;
        }
        let profile_like = looks_like_profile(&target)
            || std::fs::read_dir(&target)
                .map(|d| d.flatten().any(|e| looks_like_profile(&e.path())))
                .unwrap_or(false);
        if profile_like && !out.contains(&target) {
            out.push(target);
        }
    }
    out
}

pub fn any_profile(home: &Path) -> bool {
    !profiles(home).is_empty()
}

fn process_running(names: &[&str]) -> bool {
    let Ok(entries) = std::fs::read_dir("/proc") else {
        return true;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if !name.bytes().all(|b| b.is_ascii_digit()) {
            continue;
        }
        let Ok(comm) = std::fs::read_to_string(entry.path().join("comm")) else {
            continue;
        };
        if names.iter().any(|n| comm.trim() == *n) && super::process_alive(&entry.path()) {
            return true;
        }
    }
    false
}

fn lock_pid(lock: &Path) -> Option<u32> {
    let target = std::fs::read_link(lock).ok()?;
    let text = target.to_string_lossy();
    let digits = text.rsplit(['-', '+']).next()?;
    digits.parse().ok().filter(|pid| *pid > 0)
}

fn is_running(profile: &Profile) -> bool {
    if profile.lock.as_os_str().is_empty() {
        return process_running(profile.processes);
    }
    if std::fs::symlink_metadata(&profile.lock).is_err() {
        return false;
    }
    match lock_pid(&profile.lock) {
        Some(pid) => super::process_alive(&Path::new("/proc").join(pid.to_string())),
        None => process_running(profile.processes),
    }
}

fn open_db(path: &Path) -> rusqlite::Result<Connection> {
    let conn = Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )?;
    conn.busy_timeout(Duration::from_millis(0))?;
    Ok(conn)
}

fn count_rows(path: &Path, table: &str) -> Option<u64> {
    if !path.is_file() {
        return None;
    }
    let conn = open_db(path).ok()?;
    let n: i64 = conn
        .query_row(&format!("SELECT COUNT(*) FROM {}", table), [], |r| r.get(0))
        .ok()?;
    Some(n.max(0) as u64)
}

fn reclaimable(path: &Path) -> u64 {
    let Ok(conn) = open_db(path) else { return 0 };
    let page: i64 = conn
        .query_row("PRAGMA page_size", [], |r| r.get(0))
        .unwrap_or(0);
    let free: i64 = conn
        .query_row("PRAGMA freelist_count", [], |r| r.get(0))
        .unwrap_or(0);
    (page.max(0) * free.max(0)) as u64
}

fn db_size(path: &Path) -> u64 {
    ["", "-wal", "-journal"]
        .iter()
        .filter_map(|suffix| {
            let mut p = path.as_os_str().to_owned();
            p.push(suffix);
            std::fs::metadata(PathBuf::from(p)).ok()
        })
        .map(|m| m.len())
        .sum()
}

fn is_locked(err: &rusqlite::Error) -> bool {
    matches!(
        err.sqlite_error_code(),
        Some(rusqlite::ErrorCode::DatabaseBusy) | Some(rusqlite::ErrorCode::DatabaseLocked)
    )
}

fn missing_schema(err: &rusqlite::Error) -> bool {
    let text = err.to_string();
    text.contains("no such table") || text.contains("no such column")
}

fn db_error(err: rusqlite::Error) -> &'static str {
    if is_locked(&err) {
        "appopen"
    } else {
        "unsupported"
    }
}

fn vacuum(path: &Path) -> Result<u64, &'static str> {
    let before = db_size(path);
    let conn = open_db(path).map_err(db_error)?;
    conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE); VACUUM;")
        .map_err(db_error)?;
    drop(conn);
    Ok(before.saturating_sub(db_size(path)))
}

fn gecko_clear_history(path: &Path) -> Result<u64, &'static str> {
    let before = db_size(path);
    let mut conn = open_db(path).map_err(db_error)?;
    let _ = conn.execute_batch("PRAGMA secure_delete = ON;");
    let tx = conn.transaction().map_err(db_error)?;
    for sql in GECKO_HISTORY_SQL {
        if let Err(e) = tx.execute_batch(sql) {
            if is_locked(&e) {
                return Err("appopen");
            }
            if !missing_schema(&e) {
                return Err("unsupported");
            }
        }
    }
    tx.commit().map_err(db_error)?;
    let _ = conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE); VACUUM;");
    drop(conn);
    Ok(before.saturating_sub(db_size(path)))
}

fn falkon_clear_history(path: &Path) -> Result<u64, &'static str> {
    let before = db_size(path);
    let conn = open_db(path).map_err(db_error)?;
    let _ = conn.execute_batch("PRAGMA secure_delete = ON;");
    conn.execute_batch("DELETE FROM history").map_err(db_error)?;
    let _ = conn.execute_batch("VACUUM;");
    drop(conn);
    Ok(before.saturating_sub(db_size(path)))
}

fn chromium_clear_autofill(path: &Path) -> Result<(), &'static str> {
    let conn = open_db(path).map_err(db_error)?;
    let _ = conn.execute_batch("PRAGMA secure_delete = ON;");
    match conn.execute_batch("DELETE FROM autofill") {
        Ok(()) => Ok(()),
        Err(e) if is_locked(&e) => Err("appopen"),
        Err(e) if missing_schema(&e) => Ok(()),
        Err(_) => Err("unsupported"),
    }
}

enum Action {
    Remove(Vec<PathBuf>),
    EmptyDir(PathBuf),
    Sql(PathBuf),
    Cookies(PathBuf, &'static str, &'static str),
}

static KEEP_COOKIES: std::sync::RwLock<Vec<String>> = std::sync::RwLock::new(Vec::new());

pub fn set_keep_cookies(list: &[String]) {
    let clean: Vec<String> = list
        .iter()
        .map(|h| normalize_host(h))
        .filter(|h| !h.is_empty() && h.len() <= 253 && h.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_')))
        .collect();
    if let Ok(mut k) = KEEP_COOKIES.write() {
        *k = clean;
    }
}

fn keep_cookies() -> Vec<String> {
    KEEP_COOKIES.read().map(|k| k.clone()).unwrap_or_default()
}

pub fn normalize_host(host: &str) -> String {
    host.trim().trim_start_matches('.').to_ascii_lowercase()
}

pub fn host_kept(host: &str, keep: &[String]) -> bool {
    let h = normalize_host(host);
    keep.iter().any(|k| h == *k || h.ends_with(&format!(".{}", k)))
}

pub fn base_domain(host: &str) -> String {
    let h = normalize_host(host);
    let labels: Vec<&str> = h.split('.').filter(|l| !l.is_empty()).collect();
    if labels.len() <= 2 || h.parse::<std::net::IpAddr>().is_ok() {
        return h;
    }
    let n = labels.len();
    let second = labels[n - 2];
    let take = if labels[n - 1].len() == 2 && matches!(second, "co" | "com" | "org" | "net" | "gov" | "edu" | "ac" | "gen" | "bel" | "web" | "av" | "k12" | "biz" | "info" | "tv" | "ne" | "or" | "go") { 3 } else { 2 };
    labels[n - take.min(n)..].join(".")
}

fn open_read(path: &Path) -> rusqlite::Result<Connection> {
    let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX)?;
    conn.busy_timeout(Duration::from_millis(0))?;
    Ok(conn)
}

fn cookie_rows(db: &Path, table: &str, col: &str) -> Option<Vec<(i64, String)>> {
    if !db.is_file() {
        return None;
    }
    let conn = open_read(db).ok()?;
    let mut stmt = conn.prepare(&format!("SELECT rowid, {} FROM {}", col, table)).ok()?;
    let rows = stmt.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1).unwrap_or_default()))).ok()?;
    Some(rows.filter_map(Result::ok).collect())
}

fn cookie_plan(files: Vec<PathBuf>, db: PathBuf, table: &'static str, col: &'static str, actions: &mut Vec<Action>, count: &mut u64) {
    if files.is_empty() {
        return;
    }
    let keep = keep_cookies();
    if keep.is_empty() {
        *count += count_rows(&db, table).unwrap_or(1);
        actions.push(Action::Remove(files));
        return;
    }
    let Some(rows) = cookie_rows(&db, table, col) else { return };
    let gone = rows.iter().filter(|(_, h)| !host_kept(h, &keep)).count() as u64;
    if gone > 0 {
        *count += gone;
        actions.push(Action::Cookies(db, table, col));
    }
}

fn clear_cookies(db: &Path, table: &str, col: &str) -> Result<u64, &'static str> {
    let keep = keep_cookies();
    let mut conn = open_db(db).map_err(db_error)?;
    let _ = conn.execute_batch("PRAGMA secure_delete = ON;");
    let tx = conn.transaction().map_err(db_error)?;
    let rows: Vec<(i64, String)> = {
        let mut stmt = tx.prepare(&format!("SELECT rowid, {} FROM {}", col, table)).map_err(db_error)?;
        let it = stmt
            .query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1).unwrap_or_default())))
            .map_err(db_error)?;
        it.filter_map(Result::ok).collect()
    };
    let mut removed = 0u64;
    for (id, host) in rows {
        if host_kept(&host, &keep) {
            continue;
        }
        tx.execute(&format!("DELETE FROM {} WHERE rowid = ?1", table), [id]).map_err(db_error)?;
        removed += 1;
    }
    tx.commit().map_err(db_error)?;
    Ok(removed)
}

pub fn cookie_hosts(home: &Path) -> Vec<(String, u64)> {
    let mut map: std::collections::BTreeMap<String, u64> = std::collections::BTreeMap::new();
    for profile in profiles(home) {
        let dir = &profile.dir;
        let dbs: Vec<(PathBuf, &str, &str)> = match profile.engine {
            Engine::Gecko | Engine::Epiphany => vec![(dir.join("cookies.sqlite"), "moz_cookies", "host")],
            Engine::Chromium => vec![(if dir.join("Network/Cookies").is_file() { dir.join("Network/Cookies") } else { dir.join("Cookies") }, "cookies", "host_key")],
            Engine::Falkon => vec![(dir.join("Cookies"), "cookies", "host_key")],
            Engine::Konqueror => webengine_dirs(dir).into_iter().map(|w| (w.join("Cookies"), "cookies", "host_key")).collect(),
        };
        for (db, table, col) in dbs {
            for (_, host) in cookie_rows(&db, table, col).unwrap_or_default() {
                let base = base_domain(&host);
                if !base.is_empty() {
                    *map.entry(base).or_insert(0) += 1;
                }
            }
        }
    }
    let mut out: Vec<(String, u64)> = map.into_iter().collect();
    out.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    out
}

fn existing(dir: &Path, names: &[&str]) -> Vec<PathBuf> {
    names
        .iter()
        .map(|n| dir.join(n))
        .filter(|p| std::fs::symlink_metadata(p).is_ok())
        .collect()
}

fn plan(profile: &Profile, task: Task) -> (Vec<Action>, u64) {
    let dir = &profile.dir;
    let mut actions = Vec::new();
    let mut count = 0u64;
    match (profile.engine, task) {
        (Engine::Gecko, Task::History) => {
            let db = dir.join("places.sqlite");
            if let Some(n) = count_rows(&db, "moz_historyvisits") {
                count += n;
                if n > 0 {
                    actions.push(Action::Sql(db));
                }
            }
        }
        (Engine::Gecko, Task::Cookies) => {
            cookie_plan(existing(dir, GECKO_COOKIE_FILES), dir.join("cookies.sqlite"), "moz_cookies", "host", &mut actions, &mut count);
        }
        (Engine::Gecko, Task::Session) => {
            let files = existing(dir, GECKO_SESSION_FILES);
            count += files.len() as u64;
            if !files.is_empty() {
                actions.push(Action::Remove(files));
            }
            let backups = dir.join("sessionstore-backups");
            if backups.is_dir() {
                count += std::fs::read_dir(&backups)
                    .map(|d| d.count() as u64)
                    .unwrap_or(0);
                actions.push(Action::EmptyDir(backups));
            }
        }
        (Engine::Gecko, Task::Forms) => {
            let files = existing(dir, GECKO_FORM_FILES);
            if !files.is_empty() {
                count +=
                    count_rows(&dir.join("formhistory.sqlite"), "moz_formhistory").unwrap_or(1);
                actions.push(Action::Remove(files));
            }
        }
        (Engine::Gecko, Task::Passwords) => {
            let files = existing(dir, GECKO_PASSWORD_FILES);
            count += files.len() as u64;
            if !files.is_empty() {
                actions.push(Action::Remove(files));
            }
        }
        (Engine::Chromium, Task::History) => {
            let files = existing(dir, CHROMIUM_HISTORY_FILES);
            if !files.is_empty() {
                count += count_rows(&dir.join("History"), "visits").unwrap_or(files.len() as u64);
                actions.push(Action::Remove(files));
            }
        }
        (Engine::Chromium, Task::Cookies) => {
            let main = if dir.join("Network/Cookies").is_file() { dir.join("Network/Cookies") } else { dir.join("Cookies") };
            cookie_plan(existing(dir, CHROMIUM_COOKIE_FILES), main, "cookies", "host_key", &mut actions, &mut count);
        }
        (Engine::Chromium, Task::Session) => {
            let files = existing(dir, CHROMIUM_SESSION_FILES);
            count += files.len() as u64;
            if !files.is_empty() {
                actions.push(Action::Remove(files));
            }
            let sessions = dir.join("Sessions");
            if sessions.is_dir() {
                count += std::fs::read_dir(&sessions)
                    .map(|d| d.count() as u64)
                    .unwrap_or(0);
                actions.push(Action::EmptyDir(sessions));
            }
        }
        (Engine::Chromium, Task::Forms) => {
            let db = dir.join("Web Data");
            if let Some(n) = count_rows(&db, "autofill") {
                count += n;
                if n > 0 {
                    actions.push(Action::Sql(db));
                }
            }
        }
        (Engine::Chromium, Task::Passwords) => {
            let files = existing(dir, CHROMIUM_PASSWORD_FILES);
            count += files.len() as u64;
            if !files.is_empty() {
                actions.push(Action::Remove(files));
            }
        }
        (Engine::Gecko, Task::SiteData) => {
            let storage = dir.join("storage/default");
            if let Ok(entries) = std::fs::read_dir(&storage) {
                let sites: Vec<PathBuf> = entries
                    .flatten()
                    .filter(|e| !e.file_name().to_string_lossy().starts_with("moz-extension"))
                    .map(|e| e.path())
                    .collect();
                count += sites.len() as u64;
                if !sites.is_empty() {
                    actions.push(Action::Remove(sites));
                }
            }
            let legacy = existing(dir, &["webappsstore.sqlite", "webappsstore.sqlite-wal", "webappsstore.sqlite-shm"]);
            if !legacy.is_empty() {
                count += 1;
                actions.push(Action::Remove(legacy));
            }
        }
        (Engine::Chromium, Task::SiteData) => {
            for name in CHROMIUM_SITE_DATA {
                let path = dir.join(name);
                let Ok(entries) = std::fs::read_dir(&path) else { continue };
                let parts: Vec<PathBuf> = entries
                    .flatten()
                    .filter(|e| !e.file_name().to_string_lossy().starts_with("chrome-extension"))
                    .map(|e| e.path())
                    .collect();
                count += parts.len() as u64;
                if !parts.is_empty() {
                    actions.push(Action::Remove(parts));
                }
            }
        }
        (Engine::Epiphany, Task::History) => {
            let files = existing(dir, &["ephy-history.db", "ephy-history.db-wal", "ephy-history.db-shm", "ephy-history.db-journal"]);
            if !files.is_empty() {
                count += count_rows(&dir.join("ephy-history.db"), "visits").unwrap_or(1);
                actions.push(Action::Remove(files));
            }
        }
        (Engine::Epiphany, Task::Cookies) => {
            let files = existing(dir, &["cookies.sqlite", "cookies.sqlite-wal", "cookies.sqlite-shm", "cookies.sqlite-journal"]);
            cookie_plan(files, dir.join("cookies.sqlite"), "moz_cookies", "host", &mut actions, &mut count);
        }
        (Engine::Epiphany, Task::Session) => {
            let files = existing(dir, &["session_state.xml", "session_state.xml~"]);
            count += files.len() as u64;
            if !files.is_empty() {
                actions.push(Action::Remove(files));
            }
        }
        (Engine::Epiphany, Task::SiteData) => {
            for name in EPIPHANY_SITE_DATA {
                let path = dir.join(name);
                if path.is_dir() {
                    count += std::fs::read_dir(&path).map(|d| d.count() as u64).unwrap_or(0);
                    actions.push(Action::EmptyDir(path));
                }
            }
        }
        (Engine::Falkon, Task::History) => {
            let db = dir.join("browsedata.db");
            if let Some(n) = count_rows(&db, "history") {
                count += n;
                if n > 0 {
                    actions.push(Action::Sql(db));
                }
            }
        }
        (Engine::Falkon, Task::Cookies) => {
            cookie_plan(existing(dir, &["Cookies", "Cookies-journal"]), dir.join("Cookies"), "cookies", "host_key", &mut actions, &mut count);
        }
        (Engine::Falkon, Task::Session) => {
            let files = existing(dir, &["session.dat", "session.dat.old"]);
            count += files.len() as u64;
            if !files.is_empty() {
                actions.push(Action::Remove(files));
            }
        }
        (Engine::Falkon, Task::SiteData) => {
            for name in CHROMIUM_SITE_DATA {
                let path = dir.join(name);
                if path.is_dir() {
                    count += std::fs::read_dir(&path).map(|d| d.count() as u64).unwrap_or(0);
                    actions.push(Action::EmptyDir(path));
                }
            }
        }
        (Engine::Konqueror, Task::History) => {
            let files = existing(dir, &["konq_history"]);
            count += files.len() as u64;
            if !files.is_empty() {
                actions.push(Action::Remove(files));
            }
        }
        (Engine::Konqueror, Task::Cookies) => {
            for web in webengine_dirs(dir) {
                cookie_plan(existing(&web, &["Cookies", "Cookies-journal"]), web.join("Cookies"), "cookies", "host_key", &mut actions, &mut count);
            }
        }
        (Engine::Konqueror, Task::SiteData) => {
            for web in webengine_dirs(dir) {
                for name in CHROMIUM_SITE_DATA {
                    let path = web.join(name);
                    if path.is_dir() {
                        count += std::fs::read_dir(&path).map(|d| d.count() as u64).unwrap_or(0);
                        actions.push(Action::EmptyDir(path));
                    }
                }
            }
        }
        (Engine::Epiphany | Engine::Falkon | Engine::Konqueror, Task::Forms | Task::Passwords)
        | (Engine::Konqueror, Task::Session) => {}
        (_, Task::Vacuum) => {
            let dbs: Vec<PathBuf> = match profile.engine {
                Engine::Gecko => std::fs::read_dir(dir)
                    .map(|d| {
                        d.flatten()
                            .map(|e| e.path())
                            .filter(|p| {
                                p.extension().map(|x| x == "sqlite").unwrap_or(false) && p.is_file()
                            })
                            .collect()
                    })
                    .unwrap_or_default(),
                Engine::Chromium => CHROMIUM_DATABASES
                    .iter()
                    .map(|n| dir.join(n))
                    .filter(|p| p.is_file())
                    .collect(),
                Engine::Epiphany => ["ephy-history.db", "cookies.sqlite"].iter().map(|n| dir.join(n)).filter(|p| p.is_file()).collect(),
                Engine::Falkon => ["browsedata.db", "Cookies"].iter().map(|n| dir.join(n)).filter(|p| p.is_file()).collect(),
                Engine::Konqueror => webengine_dirs(dir).into_iter().map(|w| w.join("Cookies")).filter(|p| p.is_file()).collect(),
            };
            for db in dbs {
                if reclaimable(&db) > 0 {
                    count += 1;
                    actions.push(Action::Sql(db));
                }
            }
        }
    }
    (actions, count)
}

fn file_bytes(path: &Path) -> u64 {
    let Ok(meta) = std::fs::symlink_metadata(path) else {
        return 0;
    };
    if !meta.is_dir() {
        return meta.len();
    }
    walkdir::WalkDir::new(path)
        .follow_links(false)
        .same_file_system(true)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_file())
        .filter_map(|e| e.metadata().ok())
        .map(|m| m.len())
        .sum()
}

fn action_bytes(action: &Action, task: Task) -> u64 {
    match action {
        Action::Remove(files) => files.iter().map(|f| file_bytes(f)).sum(),
        Action::EmptyDir(dir) => file_bytes(dir),
        Action::Sql(db) if task == Task::Vacuum => reclaimable(db),
        Action::Sql(_) | Action::Cookies(..) => 0,
    }
}

fn copy_to_backup(backup: &Path, db: &Path) -> std::io::Result<()> {
    for suffix in ["", "-wal", "-journal"] {
        let mut src = db.as_os_str().to_owned();
        src.push(suffix);
        let src = PathBuf::from(src);
        if src.is_file() {
            super::cleaner::copy_to_backup(backup, &src)?;
        }
    }
    Ok(())
}

pub fn in_use(home: &Path, path: &Path) -> bool {
    profiles(home)
        .iter()
        .any(|p| path.starts_with(&p.dir) && is_running(p))
}

struct Outcome {
    bytes: u64,
    error: Option<&'static str>,
}

fn remove_tree(
    cache: &mut DirCache,
    guard: &Guard,
    root: &Path,
    keep_root: bool,
    backup: Option<&Path>,
    overwrite: bool,
) -> Outcome {
    let mut out = Outcome {
        bytes: 0,
        error: None,
    };
    let Ok(meta) = std::fs::symlink_metadata(root) else {
        return out;
    };
    if !meta.is_dir() {
        if !guard.allows(root) {
            out.error = Some("protected");
            return out;
        }
        match remove_once(cache, root, backup, overwrite) {
            Ok(()) => out.bytes += meta.len(),
            Err(e) if e.raw_os_error() == Some(libc::ENOENT) => {}
            Err(e) => out.error = Some(error_code(&e)),
        }
        return out;
    }
    let mut dirs = Vec::new();
    for entry in walkdir::WalkDir::new(root)
        .follow_links(false)
        .same_file_system(true)
        .into_iter()
        .filter_map(Result::ok)
    {
        let path = entry.path();
        if entry.file_type().is_dir() {
            if entry.depth() > 0 || !keep_root {
                dirs.push(path.to_path_buf());
            }
            continue;
        }
        if !guard.allows(path) {
            out.error.get_or_insert("protected");
            continue;
        }
        let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
        match remove_once(cache, path, backup, overwrite) {
            Ok(()) => out.bytes += size,
            Err(e) if e.raw_os_error() == Some(libc::ENOENT) => {}
            Err(e) => {
                out.error.get_or_insert(error_code(&e));
            }
        }
    }
    for d in dirs.iter().rev() {
        if guard.allows(d) {
            let _ = safefs::unlink(cache, d, true);
        }
    }
    out
}

fn apply(action: &Action, task: Task, guard: &Guard, backup: Option<&Path>, overwrite: bool) -> Outcome {
    let mut cache = DirCache::default();
    match action {
        Action::Remove(files) => {
            let mut out = Outcome {
                bytes: 0,
                error: None,
            };
            for f in files {
                let r = remove_tree(&mut cache, guard, f, false, backup, overwrite);
                out.bytes += r.bytes;
                if out.error.is_none() {
                    out.error = r.error;
                }
            }
            out
        }
        Action::EmptyDir(dir) => remove_tree(&mut cache, guard, dir, true, backup, overwrite),
        Action::Cookies(db, table, col) => {
            if !guard.allows(db) {
                return Outcome { bytes: 0, error: Some("protected") };
            }
            if let Some(b) = backup {
                if copy_to_backup(b, db).is_err() {
                    return Outcome { bytes: 0, error: Some("nobackup") };
                }
            }
            match clear_cookies(db, table, col) {
                Ok(_) => Outcome { bytes: 0, error: None },
                Err(code) => Outcome { bytes: 0, error: Some(code) },
            }
        }
        Action::Sql(db) => {
            if !guard.allows(db) {
                return Outcome {
                    bytes: 0,
                    error: Some("protected"),
                };
            }
            if task != Task::Vacuum {
                if let Some(b) = backup {
                    if copy_to_backup(b, db).is_err() {
                        return Outcome {
                            bytes: 0,
                            error: Some("nobackup"),
                        };
                    }
                }
            }
            let res = match task {
                Task::Vacuum => vacuum(db),
                Task::History if db.file_name().map(|n| n == "browsedata.db").unwrap_or(false) => falkon_clear_history(db),
                Task::History => gecko_clear_history(db),
                Task::Forms => chromium_clear_autofill(db).map(|_| 0),
                _ => Err("unsupported"),
            };
            match res {
                Ok(bytes) => Outcome { bytes, error: None },
                Err(code) => Outcome {
                    bytes: 0,
                    error: Some(code),
                },
            }
        }
    }
}

pub enum Mode<'a> {
    Scan,
    Clean {
        dry_run: bool,
        backup: Option<&'a Path>,
    },
}

pub fn run(id: &str, task: Task, guard: &Guard, ctx: &Context, mode: Mode) -> ItemResult {
    let mut result = ItemResult::new(id);
    let list = profiles(guard.home());
    if list.is_empty() {
        result.error = Some("missing".to_string());
        return result;
    }
    let mut open = 0u64;
    let mut first_error: Option<&'static str> = None;
    for profile in &list {
        if ctx.excluded(&profile.dir) {
            continue;
        }
        if is_running(profile) {
            open += 1;
            continue;
        }
        let (actions, count) = plan(profile, task);
        if actions.is_empty() {
            continue;
        }
        match mode {
            Mode::Scan => {
                result.files += count;
                result.bytes += actions.iter().map(|a| action_bytes(a, task)).sum::<u64>();
            }
            Mode::Clean { dry_run: true, .. } => {
                result.files += count;
                result.bytes += actions.iter().map(|a| action_bytes(a, task)).sum::<u64>();
                if result.paths.len() < MAX_LISTED {
                    result.paths.push(profile.dir.to_string_lossy().to_string());
                }
            }
            Mode::Clean {
                dry_run: false,
                backup,
            } => {
                let mut ok = true;
                for action in &actions {
                    let outcome = apply(action, task, guard, backup, ctx.overwrite);
                    result.bytes += outcome.bytes;
                    if let Some(code) = outcome.error {
                        ok = false;
                        first_error.get_or_insert(code);
                    }
                }
                if ok {
                    result.files += count;
                } else {
                    result.failed += 1;
                }
            }
        }
    }
    if open > 0 {
        result.failed += open;
        first_error.get_or_insert("appopen");
    }
    if let Some(code) = first_error {
        if result.files == 0 && result.bytes == 0 {
            result.error = Some(code.to_string());
        } else {
            result.failure = Some(code.to_string());
        }
    }
    result
}

#[cfg(test)]
mod real_cookies {
    #[test]
    #[ignore]
    fn real_cookie_hosts_read_only() {
        let home = super::super::home_dir().unwrap();
        let hosts = super::cookie_hosts(&home);
        println!("cookie sites {} top {:?}", hosts.len(), hosts.iter().take(5).map(|h| h.1).collect::<Vec<_>>());
        assert_eq!(super::base_domain(".mail.google.co.uk"), "google.co.uk");
        assert_eq!(super::base_domain("www.example.com"), "example.com");
    }
}
