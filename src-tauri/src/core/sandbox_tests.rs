use super::cleaner::{self, CleanOptions};
use super::{scanner, trash, ItemResult, Scope};
use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

fn home() -> PathBuf {
    assert_eq!(std::env::var("HANS_SANDBOX").as_deref(), Ok("1"), "run only inside the sandbox script");
    let h = PathBuf::from(std::env::var("HOME").expect("HOME"));
    assert!(h.starts_with("/run/hans-sandbox/"), "HOME must live in the sandbox tmpfs");
    h
}

fn fresh() -> PathBuf {
    let h = home();
    let _ = fs::remove_dir_all(&h);
    fs::create_dir_all(&h).unwrap();
    h
}

fn put(path: &Path, size: usize) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, vec![7u8; size]).unwrap();
}

fn ids(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

fn opts(dry_run: bool) -> CleanOptions {
    CleanOptions {
        dry_run,
        protect: true,
        backup_root: None,
        excludes: Vec::new(),
        keep_locales: Vec::new(),
        overwrite: false,
        backup_id: None,
    }
}

fn scan1(id: &str) -> ItemResult {
    scanner::scan(&ids(&[id]), Scope::Home, Vec::new(), &[]).unwrap().remove(0).expect("scan result")
}

fn clean1(id: &str, o: &CleanOptions) -> ItemResult {
    cleaner::clean(&ids(&[id]), Scope::Home, o).unwrap().remove(0).expect("clean result")
}

#[test]
#[ignore]
fn user_cache_scan_dry_run_and_clean() {
    let h = fresh();
    put(&h.join(".cache/app/a.bin"), 4096);
    put(&h.join(".cache/app/sub/b.bin"), 1000);
    put(&h.join("Documents/keep.txt"), 10);
    let s = scan1("user-cache");
    assert_eq!(s.error, None);
    assert_eq!(s.files, 2, "scan counts both cache files");
    assert!(s.bytes >= 5096);
    let d = clean1("user-cache", &opts(true));
    assert_eq!(d.files, 2);
    assert!(h.join(".cache/app/a.bin").exists(), "dry run deletes nothing");
    let c = clean1("user-cache", &opts(false));
    assert_eq!(c.error, None);
    assert_eq!(c.files, 2);
    assert!(!h.join(".cache/app/a.bin").exists());
    assert!(!h.join(".cache/app/sub/b.bin").exists());
    assert!(h.join(".cache").is_dir(), "the cache root itself stays");
    assert!(h.join("Documents/keep.txt").exists());
    let again = scan1("user-cache");
    assert_eq!(again.files, 0);
}

#[test]
#[ignore]
fn own_data_is_never_cleaned() {
    let h = fresh();
    put(&h.join(".cache/com.sheolware.hans/state"), 100);
    put(&h.join(".cache/hans-cleaner/state"), 100);
    put(&h.join(".cache/other/x"), 100);
    clean1("user-cache", &opts(false));
    assert!(h.join(".cache/com.sheolware.hans/state").exists());
    assert!(h.join(".cache/hans-cleaner/state").exists());
    assert!(!h.join(".cache/other/x").exists());
}

#[test]
#[ignore]
fn symlinks_are_not_followed() {
    let h = fresh();
    put(&h.join("Documents/secret.txt"), 50);
    fs::create_dir_all(h.join(".cache")).unwrap();
    symlink(h.join("Documents"), h.join(".cache/dirlink")).unwrap();
    symlink(h.join("Documents/secret.txt"), h.join(".cache/filelink")).unwrap();
    clean1("user-cache", &opts(false));
    assert!(h.join("Documents/secret.txt").exists(), "link target must survive");
    assert!(h.join("Documents").is_dir());
}

#[test]
#[ignore]
fn excluded_paths_are_kept() {
    let h = fresh();
    put(&h.join(".cache/keep/x"), 100);
    put(&h.join(".cache/drop/x"), 100);
    let mut o = opts(false);
    o.excludes = vec![h.join(".cache/keep")];
    clean1("user-cache", &o);
    assert!(h.join(".cache/keep/x").exists());
    assert!(!h.join(".cache/drop/x").exists());
    let s = scanner::scan(&ids(&["user-cache"]), Scope::Home, vec![h.join(".cache/keep")], &[]).unwrap().remove(0).unwrap();
    assert_eq!(s.files, 0, "scan honours excludes too");
}

#[test]
#[ignore]
fn developer_and_thumbnail_caches() {
    let h = fresh();
    put(&h.join(".cache/thumbnails/normal/a.png"), 300);
    put(&h.join(".cache/pip/http/b"), 300);
    put(&h.join(".npm/_cacache/c"), 300);
    put(&h.join(".npm/config"), 10);
    for id in ["thumbnails", "pip", "npm"] {
        let s = scan1(id);
        assert!(s.files >= 1, "{} finds files", id);
        let c = clean1(id, &opts(false));
        assert_eq!(c.error, None, "{} cleans", id);
    }
    assert!(!h.join(".cache/thumbnails/normal/a.png").exists());
    assert!(!h.join(".cache/pip/http/b").exists());
    assert!(!h.join(".npm/_cacache/c").exists());
    assert!(h.join(".npm/config").exists(), "npm config outside _cacache stays");
}

#[test]
#[ignore]
fn trash_and_recent_files() {
    let h = fresh();
    put(&h.join(".local/share/Trash/files/old.txt"), 200);
    put(&h.join(".local/share/Trash/info/old.txt.trashinfo"), 20);
    put(&h.join(".local/share/recently-used.xbel"), 20);
    put(&h.join(".local/share/keep.db"), 20);
    assert!(scan1("trash").files >= 1);
    clean1("trash", &opts(false));
    clean1("recent", &opts(false));
    assert!(!h.join(".local/share/Trash/files/old.txt").exists());
    assert!(!h.join(".local/share/recently-used.xbel").exists());
    assert!(h.join(".local/share/keep.db").exists());
}

#[test]
#[ignore]
fn shell_history_only_removes_history() {
    let h = fresh();
    put(&h.join(".bash_history"), 50);
    put(&h.join(".bashrc"), 50);
    clean1("shell-history", &opts(false));
    assert!(!h.join(".bash_history").exists());
    assert!(h.join(".bashrc").exists());
}

#[test]
#[ignore]
fn deep_scan_only_takes_known_junk() {
    let h = fresh();
    put(&h.join("Pictures/Thumbs.db"), 30);
    put(&h.join("Pictures/photo.jpg"), 30);
    put(&h.join(".hidden/Thumbs.db"), 30);
    put(&h.join("Documents/.DS_Store"), 30);
    clean1("deep-junk", &opts(false));
    assert!(!h.join("Pictures/Thumbs.db").exists());
    assert!(!h.join("Documents/.DS_Store").exists());
    assert!(h.join("Pictures/photo.jpg").exists());
    assert!(h.join(".hidden/Thumbs.db").exists(), "hidden folders are skipped");
}

#[test]
#[ignore]
fn backup_then_restore() {
    let h = fresh();
    put(&h.join(".cache/app/data.bin"), 777);
    let root = h.join(".hans-cleaner/backup");
    let mut o = opts(false);
    o.backup_root = Some(root.clone());
    let c = clean1("user-cache", &o);
    assert_eq!(c.error, None);
    assert!(!h.join(".cache/app/data.bin").exists());
    let list = cleaner::list_backups(&root).unwrap();
    assert_eq!(list.len(), 1);
    assert!(list[0].bytes >= 777);
    let restored = cleaner::restore_backup(&root, &list[0].name).unwrap();
    assert_eq!(restored, 1);
    assert_eq!(fs::read(h.join(".cache/app/data.bin")).unwrap().len(), 777);
}

#[test]
#[ignore]
fn move_to_trash_tool() {
    let h = fresh();
    put(&h.join("Documents/big.iso"), 500);
    let r = trash::trash_files(&[h.join("Documents/big.iso").to_string_lossy().into_owned()]).unwrap();
    assert!(r.errors.is_empty(), "{:?}", r.errors);
    assert!(!h.join("Documents/big.iso").exists());
    assert!(h.join(".local/share/Trash/files/big.iso").exists());
    assert!(h.join(".local/share/Trash/info/big.iso.trashinfo").exists());
}

#[test]
#[ignore]
fn shred_tool_removes_only_the_given_file() {
    let h = fresh();
    put(&h.join("Documents/secret.txt"), 4096);
    put(&h.join("Documents/other.txt"), 10);
    let r = super::tools::shred(vec![h.join("Documents/secret.txt").to_string_lossy().into_owned()], &|_| {});
    assert!(r.is_ok(), "{:?}", r.err());
    assert!(!h.join("Documents/secret.txt").exists());
    assert!(h.join("Documents/other.txt").exists());
}

#[test]
#[ignore]
fn missing_folders_do_not_fail() {
    fresh();
    for id in ["pip", "npm", "thumbnails", "trash", "recent", "shell-history", "ide-cache", "chat-apps", "wine"] {
        let s = scan1(id);
        assert!(s.error.is_none() || s.error.as_deref() == Some("missing"), "{} -> {:?}", id, s.error);
        assert_eq!(s.files, 0);
    }
}

#[test]
#[ignore]
fn browser_and_chat_caches_keep_user_data() {
    let h = fresh();
    put(&h.join(".cache/mozilla/firefox/abc.default/cache2/entries/x"), 300);
    put(&h.join(".config/google-chrome/Default/Cache/Cache_Data/y"), 300);
    put(&h.join(".config/google-chrome/Default/Bookmarks"), 30);
    put(&h.join(".config/discord/Cache/Cache_Data/z"), 300);
    put(&h.join(".config/discord/settings.json"), 30);
    clean1("browser-cache", &opts(false));
    clean1("chat-apps", &opts(false));
    assert!(!h.join(".cache/mozilla/firefox/abc.default/cache2/entries/x").exists());
    assert!(!h.join(".config/google-chrome/Default/Cache/Cache_Data/y").exists());
    assert!(!h.join(".config/discord/Cache/Cache_Data/z").exists());
    assert!(h.join(".config/google-chrome/Default/Bookmarks").exists());
    assert!(h.join(".config/discord/settings.json").exists());
}

#[test]
#[ignore]
fn custom_xml_cleaner_end_to_end() {
    let h = fresh();
    let dir = h.join(".config/hans-cleaner/cleaners");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("myapp.xml"), super::custom::EXAMPLE).unwrap();
    put(&h.join(".cache/myapp/a.bin"), 100);
    put(&h.join(".config/myapp/logs/a.log"), 100);
    put(&h.join(".config/myapp/settings.ini"), 10);
    let info = super::custom::reload();
    assert!(info.issues.is_empty(), "{:?}", info.issues.iter().map(|i| i.message.clone()).collect::<Vec<_>>());
    assert!(super::custom::ids().contains(&"custom:myapp.cache".to_string()));
    assert_eq!(scan1("custom:myapp.cache").files, 1);
    clean1("custom:myapp.cache", &opts(false));
    clean1("custom:myapp.logs", &opts(false));
    assert!(!h.join(".cache/myapp/a.bin").exists());
    assert!(!h.join(".config/myapp/logs/a.log").exists());
    assert!(h.join(".config/myapp/settings.ini").exists());
}

#[test]
#[ignore]
fn custom_xml_refuses_dangerous_paths() {
    let h = fresh();
    let dir = h.join(".config/hans-cleaner/cleaners");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("bad.xml"), r#"<cleaner id="bad"><label>Bad</label>
<option id="ssh"><label>x</label><action command="delete" search="walk.files" path="~/.ssh"/></option>
<option id="etc"><label>x</label><action command="delete" search="file" path="/etc/passwd"/></option>
<option id="home"><label>x</label><action command="delete" search="walk.top" path="~/"/></option>
</cleaner>"#).unwrap();
    put(&h.join(".ssh/id_rsa"), 10);
    let info = super::custom::reload();
    assert!(!info.issues.is_empty());
    assert!(super::custom::ids().iter().all(|id| !id.starts_with("custom:bad")), "{:?}", super::custom::ids());
    assert!(h.join(".ssh/id_rsa").exists());
}

#[test]
#[ignore]
fn real_system_read_only_scan() {
    if std::env::var("HANS_REAL_OVERLAY").as_deref() != Ok("1") {
        return;
    }
    let ids: Vec<String> = super::targets::ALL_IDS.iter().map(|s| s.to_string()).collect();
    let start = std::time::Instant::now();
    let res = scanner::scan(&ids, Scope::All, Vec::new(), &[]).unwrap();
    let mut total = 0u64;
    for (id, r) in ids.iter().zip(res.iter()) {
        match r {
            Some(r) => {
                total += r.bytes;
                println!("SCAN {:<22} {:>12} B {:>8} files  err={:?} failure={:?}", id, r.bytes, r.files, r.error, r.failure);
            }
            None => println!("SCAN {:<22} (none)", id),
        }
    }
    println!("SCAN TOTAL {} bytes in {:.1}s", total, start.elapsed().as_secs_f64());
}

#[test]
#[ignore]
fn real_overlay_default_clean() {
    if std::env::var("HANS_REAL_OVERLAY").as_deref() != Ok("1") {
        return;
    }
    let skip = [
        "locales", "deep-backup", "browser-history", "browser-cookies", "browser-session", "browser-forms",
        "browser-passwords", "shell-history", "activity-history", "grub-leftovers", "snapshots",
        "libvirt-images", "virtualbox", "samba-cache", "docker",
    ];
    let ids: Vec<String> = match std::env::var("HANS_IDS") {
        Ok(list) => list.split(',').map(|s| s.to_string()).collect(),
        Err(_) => super::targets::ALL_IDS.iter().filter(|id| !skip.contains(id)).map(|s| s.to_string()).collect(),
    };
    let res = cleaner::clean(&ids, Scope::Home, &opts(false)).unwrap();
    if std::env::var("HANS_IDS").is_ok() {
        for r in res.iter().flatten() {
            for p in &r.paths {
                println!("PATH {}", p);
            }
        }
    }
    for (id, r) in ids.iter().zip(res.iter()) {
        if let Some(r) = r {
            if r.files > 0 || r.error.is_some() || r.failed > 0 {
                println!("CLEAN {:<20} {:>12} B {:>7} files failed={} err={:?} failure={:?}", id, r.bytes, r.files, r.failed, r.error, r.failure);
            }
        }
    }
}

fn fragmented_db(path: &Path) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let conn = rusqlite::Connection::open(path).unwrap();
    conn.execute_batch("CREATE TABLE urls(id INTEGER PRIMARY KEY, url TEXT); CREATE TABLE visits(id INTEGER PRIMARY KEY, url INTEGER);").unwrap();
    for i in 0..3000 {
        conn.execute("INSERT INTO urls(url) VALUES (?1)", [format!("https://example.com/{}/{}", i, "x".repeat(200))]).unwrap();
    }
    conn.execute_batch("DELETE FROM urls WHERE id % 2 = 0;").unwrap();
}

#[test]
#[ignore]
fn browser_profile_behind_symlink_is_cleaned() {
    let h = fresh();
    let real = PathBuf::from("/run/hans-psd/google-chrome");
    let _ = fs::remove_dir_all(&real);
    fs::create_dir_all(real.join("Default")).unwrap();
    fs::write(real.join("Default/Preferences"), b"{}").unwrap();
    fragmented_db(&real.join("Default/History"));
    fs::create_dir_all(h.join(".config")).unwrap();
    symlink(&real, h.join(".config/google-chrome")).unwrap();
    let before = fs::metadata(real.join("Default/History")).unwrap().len();
    let r = clean1("browser-vacuum", &opts(false));
    assert_eq!(r.error, None, "vacuum through a profile-sync-daemon style symlink must work");
    assert_eq!(r.failed, 0);
    let after = fs::metadata(real.join("Default/History")).unwrap().len();
    assert!(after < before, "database shrank: {} -> {}", before, after);
    assert!(h.join(".config/google-chrome").symlink_metadata().unwrap().file_type().is_symlink(), "the symlink itself stays");
}

#[test]
#[ignore]
fn firefox_profile_behind_symlink_is_found_and_cleaned() {
    let h = fresh();
    let real = PathBuf::from("/run/hans-psd/firefox-abc.default-release");
    let _ = fs::remove_dir_all(&real);
    fs::create_dir_all(&real).unwrap();
    fs::write(real.join("prefs.js"), b"//").unwrap();
    fs::write(real.join("cookies.sqlite"), vec![1u8; 4096]).unwrap();
    fs::write(real.join("sessionstore.jsonlz4"), vec![1u8; 512]).unwrap();
    fs::write(real.join("key4.db"), vec![1u8; 64]).unwrap();
    fs::write(real.join("bookmarkbackups.json"), vec![1u8; 64]).unwrap();
    fs::create_dir_all(h.join(".mozilla/firefox")).unwrap();
    symlink(&real, h.join(".mozilla/firefox/abc.default-release")).unwrap();
    let s = scan1("browser-cookies");
    assert!(s.files >= 1, "symlinked Firefox profile must be found");
    let c = clean1("browser-cookies", &opts(false));
    assert_eq!(c.error, None);
    assert!(!real.join("cookies.sqlite").exists(), "cookies removed in the real profile");
    clean1("browser-session", &opts(false));
    assert!(!real.join("sessionstore.jsonlz4").exists());
    assert!(real.join("key4.db").exists(), "passwords key stays");
    assert!(real.join("bookmarkbackups.json").exists());
    assert!(h.join(".mozilla/firefox/abc.default-release").symlink_metadata().unwrap().file_type().is_symlink());
}

fn age(path: &Path, when: &str) {
    let ok = std::process::Command::new("find")
        .arg(path)
        .args(["-exec", "touch", "-h", "-d", when, "{}", "+"])
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    assert!(ok, "could not set the age of {}", path.display());
}

#[test]
#[ignore]
fn pacman_partial_downloads_are_removed() {
    fresh();
    let pkg = Path::new(super::targets::PACMAN_CACHE);
    assert!(fs::read_dir(pkg).map(|d| d.count()).unwrap_or(1) == 0, "the package cache must be the sandbox tmpfs");
    let stale_empty = pkg.join("download-AAAA");
    let stale_full = pkg.join("download-BBBB");
    let fresh_dl = pkg.join("download-CCCC");
    fs::create_dir_all(&stale_empty).unwrap();
    put(&stale_full.join("foo-1.0-1-x86_64.pkg.tar.zst.part"), 2048);
    put(&fresh_dl.join("bar-1.0-1-x86_64.pkg.tar.zst.part"), 100);
    put(&pkg.join("keepme-1.0-1-any.pkg.tar.zst.sig"), 10);
    fs::create_dir_all(pkg.join("other-folder")).unwrap();
    age(&stale_empty, "2 days ago");
    age(&stale_full, "2 days ago");
    age(&pkg.join("other-folder"), "2 days ago");
    let s = scanner::scan(&ids(&["partial-pkg"]), Scope::System, Vec::new(), &[]).unwrap().remove(0).unwrap();
    assert_eq!(s.error, None, "{:?} {:?}", s.failure, s.paths);
    assert_eq!(s.files, 3, "two stale folders and the file inside one");
    assert!(s.bytes >= 2048);
    let d = cleaner::clean(&ids(&["partial-pkg"]), Scope::System, &opts(true)).unwrap().remove(0).unwrap();
    assert_eq!(d.files, 3);
    assert!(stale_empty.exists() && stale_full.exists(), "dry run deletes nothing");
    let c = cleaner::clean(&ids(&["partial-pkg"]), Scope::System, &opts(false)).unwrap().remove(0).unwrap();
    assert_eq!(c.error, None, "{:?} {:?}", c.failure, c.paths);
    assert_eq!(c.files, 3);
    assert!(!stale_empty.exists());
    assert!(!stale_full.exists());
    assert!(fresh_dl.join("bar-1.0-1-x86_64.pkg.tar.zst.part").exists(), "a download that may still run is kept");
    assert!(pkg.join("keepme-1.0-1-any.pkg.tar.zst.sig").exists());
    assert!(pkg.join("other-folder").exists());
    for e in fs::read_dir(pkg).unwrap().flatten() {
        let _ = fs::remove_dir_all(e.path());
        let _ = fs::remove_file(e.path());
    }
}

#[test]
#[ignore]
fn pacsave_rule_in_the_guard() {
    let g = super::guard::Guard::new(true).unwrap();
    assert!(g.allows(Path::new("/etc/foo.conf.pacsave")));
    assert!(g.allows(Path::new("/etc/x/y.conf.pacsave.3")));
    assert!(!g.allows(Path::new("/etc/foo.conf.pacnew")));
    assert!(!g.allows(Path::new("/etc/foo.conf")));
    assert!(!g.allows(Path::new("/etc/passwd")));
    assert!(!g.allows(Path::new("/etc")));
    assert!(!g.allows(Path::new("/usr/foo.pacsave")));
}

#[test]
#[ignore]
fn leftover_app_folders_are_found_and_trashed() {
    let h = fresh();
    put(&h.join(".config/goneapp/settings.ini"), 300);
    put(&h.join(".local/share/goneapp/data.db"), 5000);
    put(&h.join(".config/installedapp/rc"), 10);
    put(&h.join(".config/recentthing/rc"), 10);
    put(&h.join(".config/autostart/x.desktop"), 10);
    put(&h.join(".local/share/keyrings/login.keyring"), 10);
    put(&h.join(".config/kdeglobals"), 10);
    age(&h.join(".config"), "200 days ago");
    age(&h.join(".local/share"), "200 days ago");
    put(&h.join(".config/recentthing/rc"), 20);
    put(&h.join(".config/oldtool.conf"), 40);
    put(&h.join(".oldgame/save.dat"), 70);
    put(&h.join(".bashrc"), 5);
    age(&h.join(".config/oldtool.conf"), "200 days ago");
    age(&h.join(".oldgame"), "200 days ago");
    age(&h.join(".bashrc"), "200 days ago");
    let known = |n: &str| n == "installedapp";
    let found = super::leftovers::home_candidates(&h, &known, std::time::SystemTime::now());
    let mut found = found;
    super::leftovers::sort(&mut found);
    let view: Vec<(String, Option<&str>)> = found
        .iter()
        .map(|c| (c.path.strip_prefix(&h).unwrap().to_string_lossy().into_owned(), c.tag))
        .collect();
    assert_eq!(
        view,
        vec![
            (".local/share/goneapp".to_string(), None),
            (".config/goneapp".to_string(), None),
            (".oldgame".to_string(), Some("unsure")),
            (".config/oldtool.conf".to_string(), Some("unsure")),
            (".config/recentthing".to_string(), Some("recent")),
        ],
        "{:?}",
        view
    );
    assert_eq!(found[0].size, 5000);
    let r = trash::trash_files(&[h.join(".config/goneapp").to_string_lossy().into_owned()]).unwrap();
    assert!(r.errors.is_empty(), "{:?}", r.errors);
    assert_eq!(r.bytes, 300);
    assert!(!h.join(".config/goneapp").exists());
    assert!(h.join(".local/share/Trash/files/goneapp/settings.ini").exists());
    let refused = trash::trash_files(&[
        h.join(".config").to_string_lossy().into_owned(),
        h.join(".local/share/keyrings").to_string_lossy().into_owned(),
        h.join(".config/autostart").to_string_lossy().into_owned(),
        h.join(".local/share/Trash").to_string_lossy().into_owned(),
        h.join(".local").to_string_lossy().into_owned(),
    ]).unwrap();
    assert!(refused.moved.is_empty(), "{:?}", refused.moved);
    assert_eq!(refused.errors.len(), 5);
    assert!(h.join(".local/share/keyrings/login.keyring").exists());
    fs::create_dir_all(h.join("Documents/project")).unwrap();
    let doc = trash::trash_files(&[h.join("Documents/project").to_string_lossy().into_owned()]).unwrap();
    assert!(doc.moved.is_empty(), "ordinary folders are not moved by this tool");
    let dot = trash::trash_files(&[h.join(".oldgame").to_string_lossy().into_owned(), h.join(".ssh").to_string_lossy().into_owned()]).unwrap();
    assert_eq!(dot.moved, vec![h.join(".oldgame").to_string_lossy().into_owned()]);
    let none = super::leftovers::remove_system(&["/opt".to_string()]);
    assert!(none.is_err(), "system removal needs root");
}

#[test]
#[ignore]
fn system_leftovers_are_listed_but_need_root() {
    fresh();
    let opt = Path::new("/opt");
    assert!(fs::read_dir(opt).map(|d| d.count()).unwrap_or(1) == 0, "/opt must be the sandbox tmpfs");
    put(&opt.join("goneapp/bin/goneapp"), 900);
    put(&opt.join("usedapp/bin/usedapp"), 10);
    fs::create_dir_all(opt.join("hans-cleaner")).unwrap();
    symlink("/opt/goneapp/bin/missing", "/usr/local/bin/goneapp").unwrap();
    symlink("/opt/usedapp/bin/usedapp", "/usr/local/bin/usedapp").unwrap();
    let known = |n: &str| n == "usedapp";
    let mut found = super::leftovers::system_candidates(&known);
    super::leftovers::sort(&mut found);
    let paths: Vec<String> = found.iter().map(|c| c.path.to_string_lossy().into_owned()).collect();
    assert_eq!(paths, vec!["/opt/goneapp".to_string(), "/usr/local/bin/goneapp".to_string()], "{:?}", paths);
    assert!(found.iter().all(|c| c.tag == Some("system")));
    assert_eq!(found[0].size, 900);
    let r = super::leftovers::remove_system(&["/opt/goneapp".to_string()]);
    assert!(r.is_err(), "removing system folders needs root");
    assert!(opt.join("goneapp/bin/goneapp").exists());
    let top = Path::new("/run/hans-sandbox/backup-x");
    fs::create_dir_all(top).unwrap();
    fs::write(top.join("leftovers.list"), "/opt/goneapp\n/etc\n").unwrap();
    assert!(super::leftovers::restorable(top, Path::new("/opt/goneapp/bin/goneapp")));
    assert!(!super::leftovers::restorable(top, Path::new("/etc/passwd")), "only listed system leftovers can be restored");
    assert!(!super::leftovers::restorable(top, Path::new("/opt/other/x")));
}

#[test]
#[ignore]
fn system_leftover_removal_as_root_keeps_a_backup() {
    if !super::is_root() {
        return;
    }
    let opt = Path::new("/opt");
    assert!(fs::read_dir(opt).map(|d| d.count()).unwrap_or(1) == 0, "/opt must be the sandbox tmpfs");
    assert!(fs::read_dir(super::cleaner::SYSTEM_BACKUP_ROOT).map(|d| d.count()).unwrap_or(0) == 0, "backups must be the sandbox tmpfs");
    put(&opt.join("goneapp/bin/goneapp"), 900);
    put(&opt.join("goneapp/share/readme"), 100);
    symlink("bin/goneapp", opt.join("goneapp/link")).unwrap();
    symlink("/opt/goneapp/missing", "/usr/local/bin/goneapp").unwrap();
    let r = super::leftovers::remove_system(&[
        "/opt/goneapp".to_string(),
        "/usr/local/bin/goneapp".to_string(),
        "/opt".to_string(),
        "/etc/passwd".to_string(),
        "/opt/../etc".to_string(),
    ])
    .unwrap();
    assert_eq!(r.moved, vec!["/opt/goneapp".to_string(), "/usr/local/bin/goneapp".to_string()], "{:?}", r.errors);
    assert_eq!(r.errors.len(), 3);
    assert!(r.bytes >= 1000 && r.bytes < 1100, "{}", r.bytes);
    assert!(!opt.join("goneapp").exists());
    assert!(fs::symlink_metadata("/usr/local/bin/goneapp").is_err());
    assert!(Path::new("/etc/passwd").exists());
    let backups = super::cleaner::list_backups(Path::new(super::cleaner::SYSTEM_BACKUP_ROOT)).unwrap();
    assert_eq!(backups.len(), 1);
    let restored = super::cleaner::restore_backup(Path::new(super::cleaner::SYSTEM_BACKUP_ROOT), &backups[0].name).unwrap();
    assert_eq!(restored, 4);
    assert_eq!(fs::read(opt.join("goneapp/bin/goneapp")).unwrap().len(), 900);
    assert_eq!(fs::read_link(opt.join("goneapp/link")).unwrap(), PathBuf::from("bin/goneapp"));
    assert!(fs::symlink_metadata("/usr/local/bin/goneapp").is_ok());
}

fn rss_kb() -> u64 {
    fs::read_to_string("/proc/self/status")
        .unwrap()
        .lines()
        .find_map(|l| l.strip_prefix("VmRSS:").map(|v| v.trim().trim_end_matches("kB").trim().parse().unwrap_or(0)))
        .unwrap_or(0)
}

#[test]
#[ignore]
fn repeated_scans_and_cleans_do_not_grow_memory() {
    let h = fresh();
    let all: Vec<String> = super::targets::ALL_IDS.iter().map(|s| s.to_string()).collect();
    let refill = || {
        for i in 0..200 {
            put(&h.join(format!(".cache/app{}/f{}.bin", i % 20, i)), 512);
        }
    };
    for _ in 0..5 {
        refill();
        scanner::scan(&all, Scope::Home, Vec::new(), &[]).unwrap();
        cleaner::clean(&ids(&["user-cache"]), Scope::Home, &opts(false)).unwrap();
    }
    let before = rss_kb();
    for _ in 0..40 {
        refill();
        scanner::scan(&all, Scope::Home, Vec::new(), &[]).unwrap();
        cleaner::clean(&ids(&["user-cache"]), Scope::Home, &opts(false)).unwrap();
    }
    let after = rss_kb();
    println!("RSS before {} kB, after 40 more rounds {} kB", before, after);
    assert!(after < before + 8 * 1024, "memory grew from {} kB to {} kB", before, after);
}

fn sqlite_with(path: &Path, sql: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let conn = rusqlite::Connection::open(path).unwrap();
    conn.execute_batch(sql).unwrap();
}

fn rows(path: &Path, table: &str) -> i64 {
    let conn = rusqlite::Connection::open(path).unwrap();
    conn.query_row(&format!("SELECT COUNT(*) FROM {}", table), [], |r| r.get(0)).unwrap()
}

const BB_STYLE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<cleaner id="fancy">
  <label>Fancy</label>
  <description>Test application</description>
  <var name="profile">
    <value>~/.fancy/one</value>
    <value>~/.fancy/two</value>
  </var>
  <option id="logs">
    <label>Logs</label>
    <description>Only .log files</description>
    <action command="delete" search="walk.files" path="$$profile$$/data" regex="\.log$"/>
    <action command="delete" search="glob" path="~/.fancy/*.tmp" type="f"/>
    <action command="winreg" path="HKCU\Software\Fancy"/>
    <action command="delete" search="file" path="/var/log/fancy.log"/>
  </option>
  <option id="shred">
    <label>Secret</label>
    <action command="shred" search="file" path="~/.fancy/secret.key"/>
  </option>
  <option id="truncate">
    <label>Truncate</label>
    <action command="truncate" search="file" path="~/.fancy/big.log"/>
  </option>
  <option id="deep">
    <label>Deep</label>
    <action command="delete" search="deep" path="~" regex="\.fancybak$"/>
  </option>
  <option id="history">
    <label>History</label>
    <action command="chrome.history" search="file" path="~/.fancy/History"/>
    <action command="mozilla.url.history" search="file" path="~/.fancy/places.sqlite"/>
    <action command="chrome.favicons" search="file" path="~/.fancy/Favicons"/>
  </option>
  <option id="vacuum">
    <label>Vacuum</label>
    <action command="sqlite.vacuum" search="file" path="~/.fancy/big.sqlite"/>
  </option>
  <option id="windows" os="windows">
    <label>Windows only</label>
    <action command="delete" search="file" path="$USERPROFILE\x"/>
  </option>
</cleaner>
"#;

#[test]
#[ignore]
fn bleachbit_style_cleaner_features() {
    let h = fresh();
    let dir = h.join(".config/hans-cleaner/cleaners");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("fancy.xml"), BB_STYLE).unwrap();
    put(&h.join(".fancy/one/data/a.log"), 10);
    put(&h.join(".fancy/one/data/keep.db"), 10);
    put(&h.join(".fancy/two/data/sub/b.log"), 10);
    put(&h.join(".fancy/x.tmp"), 5);
    fs::create_dir_all(h.join(".fancy/dir.tmp")).unwrap();
    put(&h.join(".fancy/secret.key"), 64);
    put(&h.join(".fancy/big.log"), 3000);
    put(&h.join("Documents/report.fancybak"), 7);
    put(&h.join("Documents/report.txt"), 7);
    put(&h.join(".hidden/inner.fancybak"), 7);
    sqlite_with(&h.join(".fancy/History"), "CREATE TABLE urls(id INTEGER PRIMARY KEY, url TEXT); CREATE TABLE visits(id INTEGER PRIMARY KEY, url INTEGER); INSERT INTO urls VALUES(1,'a'); INSERT INTO visits VALUES(1,1),(2,1);");
    sqlite_with(&h.join(".fancy/places.sqlite"), "CREATE TABLE moz_places(id INTEGER PRIMARY KEY, url TEXT, visit_count INTEGER, last_visit_date INTEGER, origin_id INTEGER); CREATE TABLE moz_historyvisits(id INTEGER PRIMARY KEY, place_id INTEGER); CREATE TABLE moz_bookmarks(id INTEGER PRIMARY KEY, fk INTEGER); INSERT INTO moz_places VALUES(1,'a',1,1,NULL),(2,'b',1,1,NULL); INSERT INTO moz_bookmarks VALUES(1,2); INSERT INTO moz_historyvisits VALUES(1,1),(2,2);");
    sqlite_with(&h.join(".fancy/Favicons"), "CREATE TABLE favicons(id INTEGER PRIMARY KEY); CREATE TABLE favicon_bitmaps(id INTEGER PRIMARY KEY); CREATE TABLE icon_mapping(id INTEGER PRIMARY KEY); INSERT INTO favicons VALUES(1);");
    sqlite_with(&h.join(".fancy/big.sqlite"), "CREATE TABLE t(x BLOB); INSERT INTO t SELECT randomblob(4000) FROM (WITH RECURSIVE c(n) AS (SELECT 1 UNION ALL SELECT n+1 FROM c WHERE n<200) SELECT n FROM c); DELETE FROM t;");
    let info = super::custom::reload();
    let messages: Vec<String> = info.issues.iter().map(|i| i.message.clone()).collect();
    assert!(messages.iter().any(|m| m.contains("winreg")), "{:?}", messages);
    assert!(messages.iter().any(|m| m.contains("outside the home folder")), "{:?}", messages);
    assert!(!messages.iter().any(|m| m.contains("Windows only")), "{:?}", messages);
    let ids = super::custom::ids();
    for id in ["logs", "shred", "truncate", "deep", "history", "vacuum"] {
        assert!(ids.contains(&format!("custom:fancy.{}", id)), "missing {} in {:?}", id, ids);
    }
    assert!(!ids.contains(&"custom:fancy.windows".to_string()));

    assert_eq!(scan1("custom:fancy.logs").files, 3, "two .log files through the variable and one .tmp file");
    clean1("custom:fancy.logs", &opts(false));
    assert!(!h.join(".fancy/one/data/a.log").exists());
    assert!(!h.join(".fancy/two/data/sub/b.log").exists());
    assert!(h.join(".fancy/one/data/keep.db").exists(), "regex keeps other files");
    assert!(!h.join(".fancy/x.tmp").exists());
    assert!(h.join(".fancy/dir.tmp").is_dir(), "type=f keeps folders");

    clean1("custom:fancy.shred", &opts(false));
    assert!(!h.join(".fancy/secret.key").exists());

    assert_eq!(scan1("custom:fancy.truncate").bytes, 3000);
    clean1("custom:fancy.truncate", &opts(false));
    assert_eq!(fs::metadata(h.join(".fancy/big.log")).unwrap().len(), 0, "truncate keeps an empty file");

    assert_eq!(scan1("custom:fancy.deep").files, 1, "deep search skips hidden folders");
    clean1("custom:fancy.deep", &opts(false));
    assert!(!h.join("Documents/report.fancybak").exists());
    assert!(h.join("Documents/report.txt").exists());
    assert!(h.join(".hidden/inner.fancybak").exists());

    let s = scan1("custom:fancy.history");
    assert_eq!(s.files, 2 + 2 + 1, "visits, history visits and favicons");
    clean1("custom:fancy.history", &opts(false));
    assert_eq!(rows(&h.join(".fancy/History"), "visits"), 0);
    assert_eq!(rows(&h.join(".fancy/History"), "urls"), 0);
    assert_eq!(rows(&h.join(".fancy/places.sqlite"), "moz_historyvisits"), 0);
    assert_eq!(rows(&h.join(".fancy/places.sqlite"), "moz_places"), 1, "bookmarked places stay");
    assert_eq!(rows(&h.join(".fancy/Favicons"), "favicons"), 0);

    let before = fs::metadata(h.join(".fancy/big.sqlite")).unwrap().len();
    assert!(scan1("custom:fancy.vacuum").bytes > 0);
    clean1("custom:fancy.vacuum", &opts(false));
    assert!(fs::metadata(h.join(".fancy/big.sqlite")).unwrap().len() < before);
}

#[test]
#[ignore]
fn bleachbit_cleaners_are_imported_from_the_user_folder() {
    let h = fresh();
    let dir = h.join(".config/bleachbit/cleaners");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("fancy.xml"), BB_STYLE).unwrap();
    fs::write(dir.join("firefox.xml"), BB_STYLE.replace("id=\"fancy\"", "id=\"firefox\"")).unwrap();
    fs::write(dir.join("absent.xml"), BB_STYLE.replace("id=\"fancy\"", "id=\"absent\"").replace(".fancy", ".absentapp")).unwrap();
    put(&h.join(".fancy/x.tmp"), 5);
    put(&h.join(".fancy/big.log"), 30);
    let info = super::custom::reload();
    assert_eq!(info.bleachbit, 2, "firefox is handled by Hans itself");
    let ids = super::custom::ids();
    assert!(ids.contains(&"custom:bb-fancy.logs".to_string()), "{:?}", ids);
    assert!(!ids.iter().any(|i| i.starts_with("custom:bb-firefox")));
    assert!(!ids.iter().any(|i| i.starts_with("custom:bb-absent")), "options of programs that are not there are hidden");
    assert!(info.issues.is_empty(), "BleachBit files do not add warnings");
    clean1("custom:bb-fancy.logs", &opts(false));
    assert!(!h.join(".fancy/x.tmp").exists());
}

#[test]
#[ignore]
fn browser_site_data_keeps_extensions_and_user_data() {
    let h = fresh();
    let ff = h.join(".mozilla/firefox/abc.default");
    put(&ff.join("prefs.js"), 10);
    put(&ff.join("places.sqlite"), 10);
    put(&ff.join("storage/default/https+++example.com/ls/data.sqlite"), 500);
    put(&ff.join("storage/default/moz-extension+++1234/idb/x.sqlite"), 50);
    put(&ff.join("webappsstore.sqlite"), 30);
    let ch = h.join(".config/chromium/Default");
    put(&ch.join("Preferences"), 10);
    put(&ch.join("Bookmarks"), 10);
    put(&ch.join("Local Storage/leveldb/000003.log"), 400);
    put(&ch.join("IndexedDB/https_example.com_0.indexeddb.leveldb/x"), 300);
    put(&ch.join("IndexedDB/chrome-extension_abc_0.indexeddb.leveldb/x"), 40);
    let s = scan1("browser-sitedata");
    assert_eq!(s.error, None, "{:?}", s.failure);
    assert!(s.bytes >= 500 + 30 + 400 + 300, "{}", s.bytes);
    clean1("browser-sitedata", &opts(false));
    assert!(!ff.join("storage/default/https+++example.com").exists());
    assert!(ff.join("storage/default/moz-extension+++1234/idb/x.sqlite").exists(), "extension storage stays");
    assert!(!ff.join("webappsstore.sqlite").exists());
    assert!(ff.join("places.sqlite").exists());
    assert!(!ch.join("Local Storage/leveldb/000003.log").exists());
    assert!(!ch.join("IndexedDB/https_example.com_0.indexeddb.leveldb").exists());
    assert!(ch.join("IndexedDB/chrome-extension_abc_0.indexeddb.leveldb/x").exists());
    assert!(ch.join("Bookmarks").exists());
}

#[test]
#[ignore]
fn epiphany_falkon_and_konqueror_are_cleaned() {
    let h = fresh();
    let ep = h.join(".local/share/epiphany");
    sqlite_with(&ep.join("ephy-history.db"), "CREATE TABLE visits(id INTEGER PRIMARY KEY); INSERT INTO visits VALUES(1),(2);");
    sqlite_with(&ep.join("cookies.sqlite"), "CREATE TABLE moz_cookies(id INTEGER PRIMARY KEY); INSERT INTO moz_cookies VALUES(1);");
    put(&ep.join("session_state.xml"), 20);
    put(&ep.join("bookmarks.gvdb"), 20);
    put(&ep.join("localstorage/https_example.com_0.localstorage"), 200);
    let fk = h.join(".config/falkon/profiles/default");
    sqlite_with(&fk.join("browsedata.db"), "CREATE TABLE history(id INTEGER PRIMARY KEY, url TEXT); CREATE TABLE autofill(id INTEGER PRIMARY KEY, password TEXT); INSERT INTO history VALUES(1,'a'),(2,'b'),(3,'c'); INSERT INTO autofill VALUES(1,'secret');");
    put(&fk.join("session.dat"), 20);
    put(&fk.join("bookmarks.json"), 20);
    let kq = h.join(".local/share/konqueror");
    put(&kq.join("konq_history"), 90);
    put(&kq.join("bookmarks.xml"), 20);

    assert_eq!(scan1("browser-history").files, 2 + 3 + 1);
    clean1("browser-history", &opts(false));
    assert!(!ep.join("ephy-history.db").exists());
    assert!(ep.join("bookmarks.gvdb").exists());
    assert_eq!(rows(&fk.join("browsedata.db"), "history"), 0);
    assert_eq!(rows(&fk.join("browsedata.db"), "autofill"), 1, "saved passwords in Falkon stay");
    assert!(!kq.join("konq_history").exists());
    assert!(kq.join("bookmarks.xml").exists());

    clean1("browser-cookies", &opts(false));
    assert!(!ep.join("cookies.sqlite").exists());
    clean1("browser-session", &opts(false));
    assert!(!ep.join("session_state.xml").exists());
    assert!(!fk.join("session.dat").exists());
    assert!(fk.join("bookmarks.json").exists());
    clean1("browser-sitedata", &opts(false));
    assert!(!ep.join("localstorage/https_example.com_0.localstorage").exists());
    assert!(ep.join("localstorage").is_dir());
}

#[test]
#[ignore]
fn command_line_preview_and_clean() {
    let h = fresh();
    put(&h.join(".cache/thumbnails/normal/a.png"), 300);
    put(&h.join("Documents/keep.txt"), 10);
    let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
    assert_eq!(super::cli::main(&s(&["preview", "thumbnails"])), 0);
    assert!(h.join(".cache/thumbnails/normal/a.png").exists(), "preview changes nothing");
    assert_eq!(super::cli::main(&s(&["clean", "thumbnails"])), 1, "without a terminal and without --yes nothing happens");
    assert!(h.join(".cache/thumbnails/normal/a.png").exists());
    assert_eq!(super::cli::main(&s(&["clean", "nosuch", "--yes"])), 1);
    assert_eq!(super::cli::main(&s(&["clean", "thumbnails", "--yes", "--json"])), 0);
    assert!(!h.join(".cache/thumbnails/normal/a.png").exists());
    assert!(h.join("Documents/keep.txt").exists());
    put(&h.join("Documents/secret.txt"), 100);
    let target = h.join("Documents/secret.txt").to_string_lossy().into_owned();
    assert_eq!(super::cli::main(&s(&["shred", &target, "--yes"])), 0);
    assert!(!h.join("Documents/secret.txt").exists());
    assert!(h.join("Documents/keep.txt").exists());
    assert_eq!(super::cli::main(&s(&["--bogus"])), 1);
}

const SYS_STYLE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<cleaner id="sysapp">
  <label>Sysapp</label>
  <option id="cache">
    <label>Cache</label>
    <action command="delete" search="glob" path="~/.sysapp/*.log"/>
    <action command="delete" search="walk.files" path="/var/cache/sysapp/"/>
    <action command="delete" search="glob" path="/var/log/sysapp/*.log"/>
    <action command="delete" search="walk.files" path="/tmp/sysapp-cache/"/>
  </option>
  <option id="evil">
    <label>Evil</label>
    <action command="delete" search="walk.all" path="/var/cache/"/>
    <action command="delete" search="file" path="/etc/hostname"/>
  </option>
</cleaner>
"#;

const BB_SYSTEM_DIR: &str = "/usr/local/share/bleachbit/cleaners";

fn write_system_cleaner() -> PathBuf {
    use std::os::unix::fs::PermissionsExt;
    let dir = Path::new(BB_SYSTEM_DIR);
    fs::create_dir_all(dir).unwrap();
    let file = dir.join("sysapp.xml");
    fs::write(&file, SYS_STYLE).unwrap();
    fs::set_permissions(&file, fs::Permissions::from_mode(0o644)).unwrap();
    for d in [dir, dir.parent().unwrap()] {
        fs::set_permissions(d, fs::Permissions::from_mode(0o755)).unwrap();
    }
    file
}

#[test]
#[ignore]
fn bleachbit_system_paths_need_a_trusted_file() {
    if super::is_root() {
        return;
    }
    let h = fresh();
    write_system_cleaner();
    put(&h.join(".sysapp/a.log"), 10);
    put(Path::new("/tmp/sysapp-cache/x.bin"), 50);
    super::custom::reload();
    assert!(super::custom::ids().contains(&"custom:bb-sysapp.cache".to_string()));
    let r = cleaner::clean(&ids(&["custom:bb-sysapp.cache"]), Scope::All, &opts(false)).unwrap().remove(0).unwrap();
    assert_eq!(r.error, None, "{:?}", r.failure);
    assert!(!h.join(".sysapp/a.log").exists());
    assert!(Path::new("/tmp/sysapp-cache/x.bin").exists(), "a cleaner file the user can change never reaches system folders");
    let _ = fs::remove_dir_all("/usr/local/share/bleachbit");
    let _ = fs::remove_dir_all("/tmp/sysapp-cache");
    super::custom::reload();
}

#[test]
#[ignore]
fn bleachbit_system_paths_run_as_root() {
    use std::os::unix::fs::PermissionsExt;
    if !super::is_root() {
        return;
    }
    fresh();
    assert!(fs::read_dir("/var").map(|d| d.count()).unwrap_or(1) == 0, "/var must be the sandbox tmpfs");
    let file = write_system_cleaner();
    put(Path::new("/var/cache/sysapp/a.bin"), 300);
    put(Path::new("/var/cache/sysapp/sub/b.bin"), 200);
    put(Path::new("/var/cache/other/z.bin"), 100);
    put(Path::new("/var/log/sysapp/x.log"), 40);
    put(Path::new("/var/log/sysapp/keep.txt"), 40);
    let info = super::custom::reload();
    let list = super::custom::ids();
    assert!(list.contains(&"custom:bb-sysapp.cache".to_string()), "{:?}", list);
    assert!(!list.iter().any(|i| i.ends_with(".evil")), "whole cache folders and /etc are refused");
    assert_eq!(info.bleachbit, 1);
    let s = scanner::scan(&ids(&["custom:bb-sysapp.cache"]), Scope::System, Vec::new(), &[]).unwrap().remove(0).unwrap();
    assert_eq!(s.error, None, "{:?}", s.failure);
    assert_eq!(s.files, 3);
    assert!(s.bytes >= 540, "{}", s.bytes);
    let r = cleaner::clean(&ids(&["custom:bb-sysapp.cache"]), Scope::System, &opts(false)).unwrap().remove(0).unwrap();
    assert_eq!(r.error, None, "{:?}", r.failure);
    assert!(!Path::new("/var/cache/sysapp/a.bin").exists());
    assert!(!Path::new("/var/cache/sysapp/sub/b.bin").exists());
    assert!(!Path::new("/var/log/sysapp/x.log").exists());
    assert!(Path::new("/var/log/sysapp/keep.txt").exists());
    assert!(Path::new("/var/cache/other/z.bin").exists());
    assert!(Path::new("/etc/hostname").exists() || !Path::new("/etc").exists());
    put(Path::new("/var/cache/sysapp/again.bin"), 10);
    fs::set_permissions(&file, fs::Permissions::from_mode(0o666)).unwrap();
    super::custom::reload();
    assert!(!super::custom::ids().iter().any(|i| i.starts_with("custom:bb-sysapp")), "a file others can change is not trusted");
    let _ = fs::remove_dir_all("/usr/local/share/bleachbit");
    super::custom::reload();
}

#[test]
#[ignore]
fn konqueror_cookies_and_site_data() {
    let h = fresh();
    let kq = h.join(".local/share/konqueror");
    let web = kq.join("QtWebEngine/Default");
    sqlite_with(&web.join("Cookies"), "CREATE TABLE cookies(id INTEGER PRIMARY KEY); INSERT INTO cookies VALUES(1),(2);");
    put(&web.join("Local Storage/leveldb/000003.log"), 300);
    put(&web.join("IndexedDB/https_example.com_0.indexeddb.leveldb/x"), 200);
    put(&kq.join("bookmarks.xml"), 50);
    let c = scan1("browser-cookies");
    assert_eq!(c.error, None, "{:?}", c.failure);
    assert!(c.files >= 2, "{}", c.files);
    let d = scan1("browser-sitedata");
    assert!(d.bytes >= 500, "{}", d.bytes);
    clean1("browser-cookies", &opts(false));
    clean1("browser-sitedata", &opts(false));
    assert!(!web.join("Cookies").exists());
    assert!(!web.join("Local Storage/leveldb/000003.log").exists());
    assert!(!web.join("IndexedDB/https_example.com_0.indexeddb.leveldb/x").exists());
    assert!(kq.join("bookmarks.xml").exists(), "bookmarks stay");
}

#[test]
#[ignore]
fn a_stopped_operation_ends_and_the_next_one_runs() {
    let h = fresh();
    for i in 0..50 {
        put(&h.join(format!(".cache/app/{}.bin", i)), 10);
    }
    super::begin_operation();
    super::cancel_operation();
    let stopped = scanner::scan(&ids(&["user-cache"]), Scope::Home, Vec::new(), &[]).unwrap();
    assert!(stopped[0].is_none(), "a cancelled scan does not start new items");
    let cleaned = cleaner::clean(&ids(&["user-cache"]), Scope::Home, &opts(false)).unwrap();
    assert!(cleaned[0].is_none());
    assert!(h.join(".cache/app/0.bin").exists(), "nothing is removed after a stop");
    super::begin_operation();
    scanner::reset_live();
    let s = scan1("user-cache");
    assert_eq!(s.files, 50);
    assert_eq!(scanner::live_files(), 50, "the live counter matches the result");
    scanner::reset_live();
    let c = clean1("user-cache", &opts(false));
    assert_eq!(c.files, 50);
    assert_eq!(scanner::live_files(), 50);
}

#[test]
#[ignore]
fn startup_apps_are_listed_toggled_added_and_removed() {
    let h = fresh();
    let system = h.join("sys-autostart");
    let user = h.join(".config/autostart");
    fs::create_dir_all(&system).unwrap();
    fs::write(system.join("org.kde.kdeconnect.desktop"), "[Desktop Entry]\nName=KDE Connect\nExec=kdeconnectd\n").unwrap();
    fs::write(system.join("geoclue.desktop"), "[Desktop Entry]\nName=Geo\nExec=geo\nX-GNOME-Autostart-enabled=true\n").unwrap();
    let list = super::startup::list_in(&system, &user);
    assert_eq!(list.len(), 2);
    assert!(list.iter().all(|e| e.enabled && e.system));
    super::startup::set_enabled_in(&system, &user, "org.kde.kdeconnect.desktop", false).unwrap();
    assert!(fs::read_to_string(system.join("org.kde.kdeconnect.desktop")).unwrap().contains("Exec=kdeconnectd"), "the system file is never changed");
    let off = super::startup::list_in(&system, &user);
    assert!(!off.iter().find(|e| e.id == "org.kde.kdeconnect.desktop").unwrap().enabled);
    super::startup::set_enabled_in(&system, &user, "geoclue.desktop", false).unwrap();
    assert!(fs::read_to_string(user.join("geoclue.desktop")).unwrap().contains("X-GNOME-Autostart-enabled=false"));
    super::startup::set_enabled_in(&system, &user, "org.kde.kdeconnect.desktop", true).unwrap();
    assert!(super::startup::list_in(&system, &user).iter().find(|e| e.id == "org.kde.kdeconnect.desktop").unwrap().enabled);
    let added = super::startup::add_in(&user, "My Sync!", "syncthing -no-browser", "files").unwrap();
    assert_eq!(added.id, "hans-my-sync.desktop");
    let again = super::startup::add_in(&user, "My Sync", "x", "").unwrap();
    assert_eq!(again.id, "hans-my-sync-2.desktop");
    assert!(super::startup::add_in(&user, "bad", "a\nExec=evil", "").is_err());
    assert_eq!(super::startup::list_in(&system, &user).len(), 4);
    assert_eq!(super::startup::remove_in(&system, &user, "geoclue.desktop"), Err("system".to_string()));
    assert_eq!(super::startup::remove_in(&system, &user, "../x.desktop"), Err("invalid".to_string()));
    super::startup::remove_in(&system, &user, "hans-my-sync.desktop").unwrap();
    assert!(!user.join("hans-my-sync.desktop").exists());
    assert!(system.join("geoclue.desktop").exists());
}

#[test]
#[ignore]
fn repositories_are_toggled_with_a_backup() {
    let h = fresh();
    let root = h.join("root");
    let backup = h.join("repo-backup");
    fs::create_dir_all(root.join("etc/apt/sources.list.d")).unwrap();
    fs::create_dir_all(root.join("etc/yum.repos.d")).unwrap();
    fs::write(root.join("etc/apt/sources.list"), "deb http://deb.debian.org/debian bookworm main\n# deb-src http://deb.debian.org/debian bookworm main\n# just a note\n").unwrap();
    fs::write(root.join("etc/apt/sources.list.d/extra.sources"), "Types: deb\nURIs: https://repo.x.org/apt\nSuites: stable\nComponents: main\n").unwrap();
    fs::write(root.join("etc/pacman.conf"), "[options]\nHoldPkg = pacman\n\n[core]\nInclude = /etc/pacman.d/mirrorlist\n\n#[multilib]\n#Include = /etc/pacman.d/mirrorlist\n\n[custom]\nSigLevel = Optional\nServer = https://a.b/$arch\n").unwrap();
    fs::write(root.join("etc/yum.repos.d/rpmfusion.repo"), "[rpmfusion-free]\nname=RPM Fusion\nbaseurl=https://rpmfusion.org/x\nenabled=1\n\n[other]\nname=Other\nbaseurl=https://o\n").unwrap();
    let list = super::packages::repos_in(&root);
    let ids: Vec<(String, bool)> = list.iter().map(|r| (r.id.clone(), r.enabled)).collect();
    assert_eq!(list.len(), 8, "{:?}", ids);
    let multilib = list.iter().find(|r| r.name == "multilib").unwrap();
    assert!(!multilib.enabled && multilib.url == "/etc/pacman.d/mirrorlist");
    super::packages::set_repo_in(&root, &backup, "pacman:multilib", true).unwrap();
    let conf = fs::read_to_string(root.join("etc/pacman.conf")).unwrap();
    assert!(conf.contains("\n[multilib]\nInclude = /etc/pacman.d/mirrorlist\n"), "{}", conf);
    assert!(conf.contains("[options]\nHoldPkg = pacman"));
    super::packages::set_repo_in(&root, &backup, "pacman:custom", false).unwrap();
    let conf = fs::read_to_string(root.join("etc/pacman.conf")).unwrap();
    assert!(conf.contains("#[custom]\n#SigLevel = Optional\n#Server = https://a.b/$arch"), "{}", conf);
    let apt_id = list.iter().find(|r| r.kind == "apt" && r.enabled && r.file == "/etc/apt/sources.list").unwrap().id.clone();
    super::packages::set_repo_in(&root, &backup, &apt_id, false).unwrap();
    let src = fs::read_to_string(root.join("etc/apt/sources.list")).unwrap();
    assert!(src.starts_with("#deb http://deb.debian.org"), "{}", src);
    assert!(src.contains("# just a note"));
    let deb822 = list.iter().find(|r| r.id.starts_with("deb822:")).unwrap().id.clone();
    super::packages::set_repo_in(&root, &backup, &deb822, false).unwrap();
    assert!(fs::read_to_string(root.join("etc/apt/sources.list.d/extra.sources")).unwrap().contains("Enabled: no"));
    super::packages::set_repo_in(&root, &backup, "dnf:/etc/yum.repos.d/rpmfusion.repo:other", false).unwrap();
    let repo = fs::read_to_string(root.join("etc/yum.repos.d/rpmfusion.repo")).unwrap();
    assert!(repo.contains("[other]\nenabled=0\nname=Other"), "{}", repo);
    assert!(repo.contains("[rpmfusion-free]\nname=RPM Fusion\nbaseurl=https://rpmfusion.org/x\nenabled=1"));
    let after: Vec<(String, bool)> = super::packages::repos_in(&root).iter().map(|r| (r.id.clone(), r.enabled)).collect();
    assert_eq!(after.iter().filter(|(_, e)| !e).count(), 5, "{:?}", after);
    assert_eq!(fs::read_dir(&backup).unwrap().count(), 5, "every changed file keeps a copy");
    assert_eq!(super::packages::set_repo_in(&root, &backup, "pacman:nothere", true), Err("missing".to_string()));
    assert!(super::packages::repos_in(&root).iter().find(|r| r.id == "pacman:core").unwrap().locked);
    assert_eq!(super::packages::set_repo_in(&root, &backup, "pacman:core", false), Err("protected".to_string()));
    assert!(fs::read_to_string(root.join("etc/pacman.conf")).unwrap().contains("\n[core]\nInclude"));
}

#[test]
#[ignore]
fn processes_of_the_user_can_be_ended() {
    let mut child = std::process::Command::new("sleep").arg("30").spawn().unwrap();
    let pid = child.id();
    let mut found = false;
    for _ in 0..40 {
        if super::sysinfo::processes().iter().any(|p| p.pid == pid && p.own && p.name == "sleep") {
            found = true;
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    assert!(found);
    super::sysinfo::end_process(pid, false).unwrap();
    let status = child.wait().unwrap();
    assert!(!status.success());
}

#[test]
#[ignore]
fn hosts_entries_are_added_toggled_and_removed_with_backups() {
    let h = fresh();
    let file = h.join("hosts");
    let backup = h.join("hosts-backup");
    fs::write(&file, "# Static table\n127.0.0.1 localhost\n::1 localhost ip6-localhost\n\n").unwrap();
    super::hosts::add_in(&file, &backup, "0.0.0.0", "ads.example.com tracker.example.com", "block ads").unwrap();
    assert_eq!(super::hosts::add_in(&file, &backup, "0.0.0.0", "ads.example.com", ""), Err("exists".to_string()));
    assert_eq!(super::hosts::add_in(&file, &backup, "1.2.3.4", "localhost", ""), Err("protected".to_string()));
    let text = fs::read_to_string(&file).unwrap();
    assert!(text.ends_with("0.0.0.0\tads.example.com tracker.example.com\t# block ads\n"), "{:?}", text);
    let list = super::hosts::list_in(&file).unwrap();
    assert_eq!(list.len(), 3);
    let ads = list.iter().find(|e| e.names[0] == "ads.example.com").unwrap().clone();
    let local = list.iter().find(|e| e.names[0] == "localhost").unwrap().clone();
    assert_eq!(super::hosts::remove_in(&file, &backup, local.line, &local.raw), Err("protected".to_string()));
    assert_eq!(super::hosts::set_enabled_in(&file, &backup, ads.line, "stale text", false), Err("changed".to_string()));
    super::hosts::set_enabled_in(&file, &backup, ads.line, &ads.raw, false).unwrap();
    let off = super::hosts::list_in(&file).unwrap().into_iter().find(|e| e.names[0] == "ads.example.com").unwrap();
    assert!(!off.enabled);
    super::hosts::set_enabled_in(&file, &backup, off.line, &off.raw, true).unwrap();
    let on = super::hosts::list_in(&file).unwrap().into_iter().find(|e| e.names[0] == "ads.example.com").unwrap();
    assert!(on.enabled && on.comment == "block ads");
    super::hosts::remove_in(&file, &backup, on.line, &on.raw).unwrap();
    let left = fs::read_to_string(&file).unwrap();
    assert_eq!(left, "# Static table\n127.0.0.1 localhost\n::1 localhost ip6-localhost\n");
    assert_eq!(fs::read_dir(&backup).unwrap().count(), 4);
}

#[test]
#[ignore]
fn file_search_filters_by_name_type_size_and_date() {
    let h = fresh();
    put(&h.join("Videos/holiday.MKV"), 5000);
    put(&h.join("Videos/clip.mp4"), 300);
    put(&h.join("Docs/report-2024.pdf"), 1200);
    put(&h.join("Docs/old-report.pdf"), 900);
    put(&h.join(".hidden/report.pdf"), 100);
    fs::create_dir_all(h.join("Docs/reports-archive")).unwrap();
    let old = std::time::SystemTime::now() - std::time::Duration::from_secs(90 * 86400);
    fs::File::options().write(true).open(h.join("Docs/old-report.pdf")).unwrap().set_modified(old).unwrap();
    let q = |name: &str, ext: &str| super::filesearch::Query { name: name.to_string(), ext: ext.to_string(), kind: "files".to_string(), ..Default::default() };
    let names = |f: &super::filesearch::Found| f.hits.iter().map(|x| x.path.rsplit('/').next().unwrap().to_string()).collect::<Vec<_>>();
    let r = super::filesearch::search(&q("report", ""), &h).unwrap();
    assert_eq!(names(&r), vec!["report-2024.pdf", "old-report.pdf"], "hidden folders are skipped and the largest comes first");
    let mut hidden = q("report", "");
    hidden.hidden = true;
    assert_eq!(super::filesearch::search(&hidden, &h).unwrap().hits.len(), 3);
    assert_eq!(names(&super::filesearch::search(&q("", "mkv, mp4"), &h).unwrap()), vec!["holiday.MKV", "clip.mp4"]);
    let mut big = q("", "");
    big.min_size = Some(1000);
    assert_eq!(names(&super::filesearch::search(&big, &h).unwrap()), vec!["holiday.MKV", "report-2024.pdf"]);
    let mut aged = q("*.pdf", "");
    aged.older_days = Some(30);
    assert_eq!(names(&super::filesearch::search(&aged, &h).unwrap()), vec!["old-report.pdf"]);
    let mut recent = q("*.pdf", "");
    recent.newer_days = Some(30);
    assert_eq!(names(&super::filesearch::search(&recent, &h).unwrap()), vec!["report-2024.pdf"]);
    let mut dirs = q("report", "");
    dirs.kind = "folders".to_string();
    let d = super::filesearch::search(&dirs, &h).unwrap();
    assert!(d.hits.len() == 1 && d.hits[0].dir);
    let mut sub = q("", "");
    sub.root = Some("~/Videos".to_string());
    assert_eq!(super::filesearch::search(&sub, &h).unwrap().hits.len(), 2);
    let mut missing = q("", "");
    missing.root = Some("~/nope".to_string());
    assert_eq!(super::filesearch::search(&missing, &h).unwrap_err(), "missing");
    for i in 0..3000 {
        put(&h.join(format!("many/f{}.txt", i)), 1);
    }
    let bg = h.clone();
    let worker = std::thread::spawn(move || super::filesearch::search(&q("", "txt"), &bg).unwrap());
    let started = std::time::Instant::now();
    while super::filesearch::scanned() < 300 && started.elapsed() < std::time::Duration::from_secs(5) {
        std::thread::yield_now();
    }
    super::filesearch::cancel();
    let res = worker.join().unwrap();
    assert!(res.stopped || res.truncated, "a running search can be stopped");
    assert!(res.hits.len() <= super::filesearch::MAX_HITS);
}

#[test]
#[ignore]
fn cookies_of_kept_sites_survive_cleaning() {
    let h = fresh();
    let ff = h.join(".mozilla/firefox/abc.default");
    put(&ff.join("prefs.js"), 10);
    sqlite_with(&ff.join("cookies.sqlite"), "CREATE TABLE moz_cookies(id INTEGER PRIMARY KEY, host TEXT, name TEXT); INSERT INTO moz_cookies(host, name) VALUES ('.github.com','a'),('gist.github.com','b'),('.ads.example.com','c'),('tracker.net','d'),('notgithub.com','e');");
    let ch = h.join(".config/chromium/Default");
    put(&ch.join("Preferences"), 10);
    sqlite_with(&ch.join("Network/Cookies"), "CREATE TABLE cookies(creation_utc INTEGER, host_key TEXT, name TEXT); INSERT INTO cookies VALUES (1,'.github.com','x'),(2,'.youtube.com','y'),(3,'accounts.google.com','z');");
    let hosts = super::browsers::cookie_hosts(&h);
    let names: Vec<&str> = hosts.iter().map(|x| x.0.as_str()).collect();
    assert!(names.contains(&"github.com") && names.contains(&"example.com") && names.contains(&"google.com"), "{:?}", hosts);
    assert_eq!(hosts.iter().find(|x| x.0 == "github.com").unwrap().1, 3);
    super::browsers::set_keep_cookies(&["github.com".to_string(), ".Google.com".to_string()]);
    let s = scan1("browser-cookies");
    assert_eq!(s.files, 4, "only the cookies that will go are counted");
    clean1("browser-cookies", &opts(false));
    assert!(ff.join("cookies.sqlite").exists(), "the cookie store stays when sites are kept");
    let conn = rusqlite::Connection::open(ff.join("cookies.sqlite")).unwrap();
    let mut st = conn.prepare("SELECT host FROM moz_cookies ORDER BY host").unwrap();
    let left: Vec<String> = st.query_map([], |r| r.get(0)).unwrap().map(|r| r.unwrap()).collect();
    assert_eq!(left, vec![".github.com", "gist.github.com"]);
    assert_eq!(rows(&ch.join("Network/Cookies"), "cookies"), 2);
    super::browsers::set_keep_cookies(&[]);
    clean1("browser-cookies", &opts(false));
    assert!(!ff.join("cookies.sqlite").exists(), "with an empty list every cookie goes");
    assert!(!ch.join("Network/Cookies").exists());
}

#[test]
#[ignore]
fn firefox_profile_in_the_xdg_config_folder_is_found() {
    let h = fresh();
    let ff = h.join(".config/mozilla/firefox/xyz.default-release");
    put(&ff.join("prefs.js"), 10);
    put(&ff.join("places.sqlite"), 10);
    put(&ff.join("logins.json"), 10);
    put(&ff.join("storage/default/https+++example.com/ls/data.sqlite"), 500);
    put(&ff.join("storage/default/moz-extension+++1234/idb/x.sqlite"), 50);
    let s = scan1("browser-sitedata");
    assert_eq!(s.error, None, "{:?}", s.failure);
    assert!(s.bytes >= 500, "{}", s.bytes);
    clean1("browser-sitedata", &opts(false));
    assert!(!ff.join("storage/default/https+++example.com").exists());
    assert!(ff.join("storage/default/moz-extension+++1234/idb/x.sqlite").exists());
    assert!(ff.join("places.sqlite").exists());
    assert!(ff.join("logins.json").exists());
    assert!(ff.join("prefs.js").exists());
}

#[test]
#[ignore]
fn duplicates_keep_the_original_and_offer_the_copies() {
    let h = fresh();
    let data: Vec<u8> = (0..1_500_000u32).map(|i| (i * 7 % 251) as u8).collect();
    for p in ["Documents/big.bin", "Documents/big-copy.bin", "Downloads/big (1).bin"] {
        fs::create_dir_all(h.join(p).parent().unwrap()).unwrap();
        fs::write(h.join(p), &data).unwrap();
    }
    let mut other = data.clone();
    other[1_000_000] ^= 1;
    fs::write(h.join("Documents/almost.bin"), &other).unwrap();
    let r = super::tools::duplicates(&|_| {}).unwrap();
    let group: Vec<&str> = r.items.iter().filter(|f| f.group == Some(0)).map(|f| f.path.as_str()).collect();
    assert_eq!(group.len(), 3, "{:?}", r.items.iter().map(|f| &f.path).collect::<Vec<_>>());
    assert!(group[0].ends_with("Documents/big.bin"), "{:?}", group);
    assert!(!r.items.iter().any(|f| f.path.ends_with("almost.bin")));
}

#[test]
#[ignore]
fn cleaning_twice_is_harmless() {
    let h = fresh();
    put(&h.join(".cache/app/a.bin"), 4096);
    put(&h.join(".local/share/Trash/files/x.txt"), 100);
    put(&h.join(".local/share/Trash/info/x.txt.trashinfo"), 10);
    let list = ids(&["user-cache", "trash"]);
    let first = cleaner::clean(&list, Scope::Home, &opts(false)).unwrap();
    assert!(first.iter().flatten().all(|r| r.error.is_none() && r.failure.is_none()));
    let second = cleaner::clean(&list, Scope::Home, &opts(false)).unwrap();
    for r in second.iter().flatten() {
        assert!(r.failure.is_none(), "{:?}", r.failure);
        assert_eq!(r.bytes, 0, "{}", r.id);
    }
    let again = scanner::scan(&list, Scope::Home, Vec::new(), &[]).unwrap();
    assert!(again.iter().flatten().all(|r| r.bytes == 0));
}
