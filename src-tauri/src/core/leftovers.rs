use super::tools::{FoundFile, ToolResult};
use super::{command, command_exists, human_size};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};
use walkdir::WalkDir;

pub const ROOTS: &[&str] = &[".config", ".local/share", ".local/state"];
const UNUSED_DAYS: u64 = 60;
const MIN_TOKEN: usize = 4;

const NEVER: &[&str] = &[
    "autostart", "systemd", "environment.d", "gtk-2.0", "gtk-3.0", "gtk-4.0", "gtkrc", "gtkrc-2.0", "fontconfig",
    "fonts", "dconf", "pulse", "pipewire", "wireplumber", "menus", "mime", "mimeapps", "applications", "icons",
    "themes", "color-schemes", "aurorae", "kdedefaults", "kdeglobals", "xdg-desktop-portal", "session", "sessions",
    "trolltech", "qtproject", "keyrings", "kwalletd", "kwallet", "trash", "gvfs-metadata", "flatpak", "xorg",
    "sounds", "wallpapers", "desktop-directories", "templates", "user-places", "recently-used", "recentdocuments",
    "kactivitymanagerd", "kxmlgui5", "kded5", "kded6", "kconf_update", "knewstuff3", "kpackage", "kscreen",
    "user-dirs", "baloo", "akonadi", "zeitgeist", "tracker", "tracker3", "geoclue", "hans-cleaner",
    "com.sheolware.hans", "dev.centaurs.hans", "wayland", "xsettingsd", "kio", "kiod", "kservice", "ksycoca",
    "secrets", "monitors", "emaildefaults", "kdeconnect", "networkmanagement", "applications-merged",
    "ktimezoned", "kcminput", "kglobalshortcuts", "khotkeys", "ksmserver", "kaccess", "breeze",
    "kwinoutputconfig", "powermanagementprofiles", "powerdevil", "bluedevilglobal", "krunner", "kscreenlocker",
    "kxkb", "ksplash", "kcmfonts", "kcm", "kded", "kuriikwsfilter", "kservicemenu", "systemsettings",
    "katemetainfos", "device_automounter_kcm", "pki", "nssdb",
];

const NEVER_HOME: &[&str] = &[
    ".cache", ".config", ".local", ".var", ".ssh", ".gnupg", ".pki", ".password-store", ".bashrc", ".bash_profile",
    ".bash_logout", ".bash_history", ".profile", ".zshrc", ".zshenv", ".zprofile", ".zlogin", ".zlogout",
    ".zsh_history", ".zhistory", ".zcompdump", ".xinitrc", ".xprofile", ".xsession", ".xsessionrc",
    ".xsession-errors", ".xsession-errors.old", ".Xresources", ".Xdefaults", ".Xauthority", ".ICEauthority",
    ".gitconfig", ".git-credentials", ".netrc", ".pgpass", ".face", ".face.icon", ".directory", ".hidden", ".dmrc",
    ".gtkrc-2.0", ".gtkrc", ".inputrc", ".selected_editor", ".sudo_as_admin_successful", ".pam_environment",
    ".thumbnails", ".hans-cleaner", ".icons", ".themes", ".fonts", ".fontconfig", ".kde", ".kde4",
    ".gnome", ".gnome2", ".dbus", ".python_history", ".node_repl_history", ".lesshst", ".viminfo",
    ".wget-hsts", ".mysql_history", ".psql_history", ".sqlite_history", ".esd_auth", ".bashrc.d", ".profile.d",
    ".zshrc.d", ".npmrc", ".yarnrc", ".condarc", ".dir_colors", ".mailcap", ".mime.types", ".gtk-bookmarks",
    ".nvm", ".rustup", ".cargo", ".sdkman", ".pyenv", ".rbenv", ".goenv", ".nodenv", ".bun", ".deno", ".volta",
    ".fnm", ".asdf", ".gradle", ".m2", ".npm", ".pnpm-store", ".yarn", ".android", ".dotnet", ".nuget", ".conda",
    ".java", ".ivy2", ".sbt", ".cabal", ".ghcup", ".stack", ".opam", ".julia", ".kube", ".minikube", ".docker",
    ".vagrant.d", ".terraform.d", ".aws", ".azure", ".gcloud", ".oci", ".steam", ".wine", ".local", ".vim",
    ".emacs.d", ".emacs", ".tmux.conf", ".vimrc", ".nanorc", ".gnupg2", ".keychain", ".subversion", ".hgrc",
    ".config.bak", ".mozilla", ".thunderbird", ".pulse", ".pulse-cookie", ".electron-gyp", ".node-gyp",
];

const SYSTEM_DIR_ROOTS: &[&str] = &[
    "/opt",
    "/usr/local/share",
    "/usr/local/lib",
    "/usr/local/lib64",
    "/usr/local/etc",
    "/usr/local/include",
    "/usr/local/src",
    "/usr/local/games",
];

const SYSTEM_BIN_ROOTS: &[&str] = &["/usr/local/bin", "/usr/local/sbin"];

const STRUCTURAL: &[&str] = &[
    "man", "info", "doc", "applications", "icons", "pixmaps", "fonts", "locale", "mime", "metainfo",
    "appdata", "bash-completion", "zsh", "fish", "dbus-1", "systemd", "pkgconfig", "cmake", "aclocal",
    "ca-certificates", "sgml", "xml", "games", "perl", "perl5", "site_perl", "python", "lib", "share",
    "include", "bin", "sbin", "etc", "src", "containerd", "zoneinfo", "polkit-1", "udev", "modprobe.d",
];

const FILE_SUFFIXES: &[&str] = &[
    ".conf", ".ini", ".json", ".xml", ".list", ".cfg", ".toml", ".yaml", ".yml", ".db", ".sqlite", ".dat",
    ".lock", ".log", ".txt", ".xbel", ".rc", ".dirs", ".locale", ".history", "_history", "-history", ".hsts",
    "-hsts", ".js", ".kcache", ".bak", ".tbcache", ".old", ".tmp", "~",
];

pub const TAG_UNSURE: &str = "unsure";
pub const TAG_RECENT: &str = "recent";
pub const TAG_SYSTEM: &str = "system";
const BACKUP_LIST: &str = "leftovers.list";

const ALIASES: &[(&str, &[&str])] = &[
    ("kitware", &["cmake", "paraview"]),
    ("jetbrains", &["idea", "intellij", "pycharm", "clion", "webstorm", "goland", "rider", "phpstorm", "rubymine", "datagrip", "rustrover", "androidstudio", "jetbrainstoolbox"]),
    ("google", &["googlechrome", "androidstudio", "googleearth"]),
    ("microsoft", &["code", "microsoftedge", "teams", "powershell"]),
    ("valvesoftware", &["steam"]),
    ("unity3d", &["unityhub"]),
    ("unity", &["unityhub"]),
    ("epicgames", &["heroic", "lutris"]),
    ("thedocumentfoundation", &["libreoffice"]),
    ("libreoffice", &["libreoffice"]),
    ("electron", &["electron"]),
    ("chromium", &["chromium"]),
    ("godot", &["godot"]),
    ("vscodium", &["codium"]),
    ("figmalinux", &["figma"]),
    ("obsidian", &["obsidian"]),
    ("mozilla", &["firefox", "thunderbird", "seamonkey"]),
    ("thunderbird", &["thunderbird"]),
];

const SUFFIXES: &[&str] = &[
    "-bin", "-git", "-appimage", "-stable", "-beta", "-nightly", "-desktop", "-browser", "-edition",
    "-community", "-unstable", "-dev", "-qt", "-qt5", "-qt6", "-gtk", "-gtk3", "-nox",
];

fn norm(s: &str) -> String {
    s.chars().filter(|c| c.is_ascii_alphanumeric()).flat_map(|c| c.to_lowercase()).collect()
}

fn words(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut prev_lower = false;
    for c in s.chars() {
        if !c.is_alphanumeric() {
            if !cur.is_empty() {
                out.push(std::mem::take(&mut cur));
            }
            prev_lower = false;
            continue;
        }
        if c.is_uppercase() && prev_lower && !cur.is_empty() {
            out.push(std::mem::take(&mut cur));
        }
        prev_lower = c.is_lowercase() || c.is_ascii_digit();
        cur.extend(c.to_lowercase());
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

struct Known {
    exact: HashSet<String>,
    long: Vec<String>,
}

impl Known {
    fn new() -> Known {
        Known { exact: HashSet::new(), long: Vec::new() }
    }

    fn add(&mut self, raw: &str) {
        let raw = raw.trim();
        if raw.is_empty() {
            return;
        }
        let lower = raw.to_lowercase();
        let mut forms = vec![lower.clone()];
        let mut trimmed = lower.clone();
        loop {
            let before = trimmed.len();
            for s in SUFFIXES {
                if let Some(t) = trimmed.strip_suffix(s) {
                    trimmed = t.to_string();
                }
            }
            if trimmed.len() == before {
                break;
            }
        }
        forms.push(trimmed);
        if lower.matches('.').count() >= 2 {
            forms.extend(lower.split('.').map(str::to_string));
        }
        for f in forms {
            let n = norm(&f);
            if n.is_empty() {
                continue;
            }
            if n.len() >= MIN_TOKEN {
                self.long.push(n.clone());
            }
            self.exact.insert(n);
        }
    }

    fn finish(&mut self) {
        self.long.sort();
        self.long.dedup();
    }

    fn matches(&self, name: &str) -> bool {
        let n = norm(name);
        if n.is_empty() || self.exact.contains(&n) {
            return true;
        }
        if let Some((_, targets)) = ALIASES.iter().find(|(a, _)| *a == n) {
            if targets.iter().any(|t| self.exact.contains(*t) || self.long.iter().any(|l| l.contains(*t))) {
                return true;
            }
        }
        let parts = words(name);
        if parts.iter().any(|w| w.len() >= MIN_TOKEN && self.exact.contains(w)) {
            return true;
        }
        if n.len() >= MIN_TOKEN && self.long.iter().any(|t| n.contains(t.as_str()) || t.contains(n.as_str())) {
            return true;
        }
        false
    }
}

fn lines_of(program: &str, args: &[&str]) -> Vec<String> {
    if !command_exists(program) {
        return Vec::new();
    }
    super::run(command(program).args(args), super::ACTION_SECS, None)
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).lines().map(str::to_string).collect())
        .unwrap_or_default()
}

fn names_in(dir: &Path) -> Vec<String> {
    std::fs::read_dir(dir)
        .map(|d| d.flatten().map(|e| e.file_name().to_string_lossy().to_string()).collect())
        .unwrap_or_default()
}

fn desktop_values(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in text.lines() {
        let Some((key, value)) = line.split_once('=') else { continue };
        match key.trim() {
            "Exec" | "TryExec" => {
                let first = value
                    .split_whitespace()
                    .find(|t| !t.contains('=') && *t != "env" && !t.starts_with('-'))
                    .unwrap_or("");
                let first = first.trim_matches('"');
                if let Some(base) = Path::new(first).file_name() {
                    out.push(base.to_string_lossy().to_string());
                }
                if first.contains("/opt/") {
                    out.extend(first.split('/').filter(|s| !s.is_empty()).map(str::to_string));
                }
            }
            "StartupWMClass" | "Icon" | "X-Flatpak" | "X-SnapInstanceName" => {
                out.push(value.trim().to_string())
            }
            _ => {}
        }
    }
    out
}

fn known_apps(home: &Path, with_local: bool) -> Known {
    let mut k = Known::new();
    for name in lines_of("pacman", &["-Qq"]) {
        k.add(&name);
    }
    for line in lines_of("pacman", &["-Qi"]) {
        if let Some(v) = line.strip_prefix("Provides") {
            for p in v.trim_start_matches([' ', ':']).split_whitespace() {
                if p != "None" {
                    k.add(p.split(['=', '<', '>']).next().unwrap_or(p));
                }
            }
        }
    }
    for name in lines_of("dpkg-query", &["-W", "-f=${Package}\n"]) {
        k.add(&name);
    }
    for name in lines_of("rpm", &["-qa", "--qf", "%{NAME}\n"]) {
        k.add(&name);
    }
    for id in lines_of("flatpak", &["list", "--app", "--columns=application"]) {
        k.add(&id);
    }
    for name in names_in(Path::new("/snap")) {
        k.add(&name);
    }
    let mut bin_dirs: Vec<PathBuf> = std::env::var_os("PATH")
        .map(|p| std::env::split_paths(&p).collect())
        .unwrap_or_default();
    bin_dirs.extend(
        ["/usr/bin", "/usr/local/bin", "/usr/games", "/usr/libexec", "/usr/lib", "/usr/lib64", "/usr/share", "/var/lib/flatpak/app"]
            .iter()
            .map(PathBuf::from),
    );
    if with_local {
        bin_dirs.extend(SYSTEM_DIR_ROOTS.iter().map(PathBuf::from));
    }
    for rel in [".local/bin", "bin", "Applications", "AppImages", ".local/share/flatpak/app", "snap"] {
        bin_dirs.push(home.join(rel));
    }
    for dir in &bin_dirs {
        for name in names_in(dir) {
            k.add(&name);
        }
    }
    if with_local {
        for opt in names_in(Path::new("/opt")) {
            for name in names_in(&Path::new("/opt").join(opt)) {
                k.add(&name);
            }
        }
    }
    let mut desktop_dirs: Vec<PathBuf> = [
        "/usr/share/applications",
        "/usr/local/share/applications",
        "/var/lib/flatpak/exports/share/applications",
        "/var/lib/snapd/desktop/applications",
    ]
    .iter()
    .map(PathBuf::from)
    .collect();
    desktop_dirs.push(home.join(".local/share/applications"));
    desktop_dirs.push(home.join(".local/share/flatpak/exports/share/applications"));
    desktop_dirs.push(home.join(".config/autostart"));
    desktop_dirs.push(PathBuf::from("/etc/xdg/autostart"));
    for dir in desktop_dirs {
        for entry in WalkDir::new(&dir).max_depth(2).into_iter().filter_map(Result::ok) {
            let name = entry.file_name().to_string_lossy().to_string();
            let Some(stem) = name.strip_suffix(".desktop") else { continue };
            k.add(stem);
            if let Ok(text) = std::fs::read_to_string(entry.path()) {
                for v in desktop_values(&text) {
                    k.add(&v);
                }
            }
        }
    }
    for top in names_in(home) {
        let dir = home.join(&top);
        if top.starts_with('.') || !dir.is_dir() {
            continue;
        }
        for name in names_in(&dir) {
            if name.to_lowercase().ends_with(".appimage") {
                k.add(name.split(['-', '_', '.']).next().unwrap_or(&name));
                k.add(&name[..name.len() - ".appimage".len()]);
            }
        }
    }
    k.finish();
    k
}

fn newest_change(path: &Path) -> SystemTime {
    let mut newest = SystemTime::UNIX_EPOCH;
    for entry in WalkDir::new(path)
        .follow_links(false)
        .follow_root_links(false)
        .same_file_system(true)
        .max_depth(3)
        .into_iter()
        .filter_map(Result::ok)
    {
        if let Ok(meta) = entry.metadata() {
            if let Ok(m) = meta.modified() {
                newest = newest.max(m);
            }
        }
    }
    newest
}

pub fn folder_size(dir: &Path) -> u64 {
    WalkDir::new(dir)
        .follow_links(false)
        .follow_root_links(false)
        .same_file_system(true)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_file())
        .filter_map(|e| e.metadata().ok())
        .map(|m| m.len())
        .sum()
}

fn stem_of(name: &str, is_file: bool) -> String {
    let mut stem = name.trim_start_matches('.').to_string();
    if is_file {
        loop {
            let lower = stem.to_lowercase();
            let Some(s) = FILE_SUFFIXES.iter().find(|s| lower.ends_with(*s) && lower.len() > s.len()) else { break };
            stem.truncate(stem.len() - s.len());
        }
        let lower = stem.to_lowercase();
        if lower.ends_with("rc") && lower.len() > 4 {
            stem.truncate(stem.len() - 2);
        }
    }
    stem
}

fn ignored(name: &str) -> bool {
    let lower = name.to_lowercase();
    NEVER.contains(&lower.as_str())
        || lower.starts_with("plasma")
        || lower.starts_with("kde")
        || lower.starts_with("gnome")
        || lower.starts_with("xdg")
        || lower.starts_with("org.kde.")
        || lower.starts_with("org.gnome.")
        || lower.starts_with("org.freedesktop.")
}

fn is_sensitive(home: &Path, path: &Path) -> bool {
    let Ok(rel) = path.strip_prefix(home) else { return true };
    let rel = rel.to_string_lossy();
    super::custom::sensitive()
        .iter()
        .any(|s| rel == *s || rel.starts_with(&format!("{}/", s)) || s.starts_with(&format!("{}/", rel)))
}

fn psd_folder(name: &str) -> Option<bool> {
    if name.contains("-backup-crashrecovery-") {
        return Some(true);
    }
    (name.ends_with("-backup") || name.ends_with("-back-ovfs")).then_some(false)
}

fn home_entry_allowed(home: &Path, path: &Path) -> bool {
    let Some(parent) = path.parent() else { return false };
    let Some(name) = path.file_name().map(|n| n.to_string_lossy().to_string()) else { return false };
    if is_sensitive(home, path) {
        return false;
    }
    if parent == home {
        return name.starts_with('.') && !NEVER_HOME.contains(&name.as_str()) && !name.starts_with(".Trash");
    }
    ROOTS.iter().any(|r| parent == home.join(r))
        && !name.starts_with('.')
        && !ignored(&name)
        && psd_folder(&name) != Some(false)
}

#[derive(Clone, Debug, PartialEq)]
pub struct Candidate {
    pub path: PathBuf,
    pub size: u64,
    pub tag: Option<&'static str>,
}

fn rank(tag: Option<&str>) -> u8 {
    match tag {
        None => 0,
        Some(TAG_UNSURE) => 1,
        Some(TAG_RECENT) => 2,
        _ => 3,
    }
}

fn entry_size(path: &Path, is_dir: bool) -> u64 {
    if is_dir {
        folder_size(path)
    } else {
        std::fs::symlink_metadata(path).map(|m| m.len()).unwrap_or(0)
    }
}

pub fn home_candidates(home: &Path, known: &dyn Fn(&str) -> bool, now: SystemTime) -> Vec<Candidate> {
    let limit = Duration::from_secs(UNUSED_DAYS * 86400);
    let mut out = Vec::new();
    let mut bases: Vec<PathBuf> = ROOTS.iter().map(|r| home.join(r)).collect();
    bases.push(home.to_path_buf());
    for base in bases {
        let Ok(entries) = std::fs::read_dir(&base) else { continue };
        for entry in entries.flatten() {
            let Ok(ft) = entry.file_type() else { continue };
            if ft.is_symlink() || !(ft.is_dir() || ft.is_file()) {
                continue;
            }
            let path = entry.path();
            if !home_entry_allowed(home, &path) {
                continue;
            }
            let name = entry.file_name().to_string_lossy().to_string();
            let crash_copy = psd_folder(&name) == Some(true);
            let stem = stem_of(&name, ft.is_file());
            if stem.is_empty() || ignored(&stem) || (!crash_copy && known(&stem)) {
                continue;
            }
            let age = now.duration_since(newest_change(&path)).unwrap_or_default();
            let tag = if age < limit {
                Some(TAG_RECENT)
            } else if crash_copy || ft.is_file() || base == home || norm(&stem).len() < MIN_TOKEN {
                Some(TAG_UNSURE)
            } else {
                None
            };
            out.push(Candidate { size: entry_size(&path, ft.is_dir()), path, tag });
        }
    }
    out
}

fn owned_by_package(path: &Path) -> bool {
    let probe = |program: &str, args: &[&str]| -> Option<bool> {
        if !command_exists(program) {
            return None;
        }
        Some(
            super::run(command(program).args(args).arg(path), super::PROBE_SECS, None)
                .map(|o| o.status.success())
                .unwrap_or(true),
        )
    };
    probe("pacman", &["-Qoq"])
        .or_else(|| probe("dpkg-query", &["-S"]))
        .or_else(|| probe("rpm", &["-qf"]))
        .unwrap_or(false)
}

fn dangling(path: &Path) -> bool {
    std::fs::symlink_metadata(path).map(|m| m.file_type().is_symlink()).unwrap_or(false)
        && std::fs::metadata(path).is_err()
}

fn system_entry_allowed(path: &Path) -> bool {
    let Some(parent) = path.parent().and_then(|p| p.to_str()) else { return false };
    let Some(name) = path.file_name().map(|n| n.to_string_lossy().to_lowercase()) else { return false };
    if name.starts_with('.') || STRUCTURAL.contains(&name.as_str()) || name.starts_with("python") {
        return false;
    }
    if SYSTEM_BIN_ROOTS.contains(&parent) {
        return dangling(path);
    }
    if !SYSTEM_DIR_ROOTS.contains(&parent) {
        return false;
    }
    std::fs::symlink_metadata(path)
        .map(|m| !m.file_type().is_symlink() && (m.is_dir() || m.is_file()))
        .unwrap_or(false)
}

pub fn system_candidates(known: &dyn Fn(&str) -> bool) -> Vec<Candidate> {
    let mut out = Vec::new();
    for root in SYSTEM_DIR_ROOTS.iter().chain(SYSTEM_BIN_ROOTS) {
        let Ok(entries) = std::fs::read_dir(root) else { continue };
        for entry in entries.flatten() {
            let path = entry.path();
            if !system_entry_allowed(&path) {
                continue;
            }
            let name = entry.file_name().to_string_lossy().to_string();
            let is_dir = entry.file_type().map(|t| t.is_dir()).unwrap_or(false);
            let link = SYSTEM_BIN_ROOTS.contains(root);
            if ignored(&name) || (!link && (known(&stem_of(&name, !is_dir)) || owned_by_package(&path))) {
                continue;
            }
            out.push(Candidate { size: entry_size(&path, is_dir), path, tag: Some(TAG_SYSTEM) });
        }
    }
    out
}

pub fn is_leftover_root(home: &Path, path: &Path) -> bool {
    home_entry_allowed(home, path)
}

pub fn sort(list: &mut [Candidate]) {
    list.sort_by(|a, b| {
        rank(a.tag)
            .cmp(&rank(b.tag))
            .then_with(|| b.size.cmp(&a.size))
            .then_with(|| a.path.cmp(&b.path))
    });
}

pub fn run(progress: &dyn Fn(u32)) -> Result<ToolResult, String> {
    let start = Instant::now();
    let home = super::home_dir().ok_or_else(|| "home directory not found".to_string())?;
    let home = std::fs::canonicalize(&home).unwrap_or(home);
    progress(5);
    let known_home = known_apps(&home, true);
    progress(35);
    let known_system = known_apps(&home, false);
    progress(60);
    let mut found = home_candidates(&home, &|n| known_home.matches(n), SystemTime::now());
    progress(80);
    found.extend(system_candidates(&|n| known_system.matches(n)));
    sort(&mut found);
    progress(100);
    let total: u64 = found.iter().map(|f| f.size).sum();
    let output = if found.is_empty() {
        "No leftover folders of removed programs were found.".to_string()
    } else {
        found
            .iter()
            .map(|c| format!("{:>8}  {}", human_size(c.size), c.path.display()))
            .collect::<Vec<_>>()
            .join("\n")
    };
    let items = found
        .iter()
        .map(|c| FoundFile {
            path: c.path.to_string_lossy().to_string(),
            size: c.size,
            group: None,
            tag: c.tag.map(str::to_string),
        })
        .collect();
    Ok(ToolResult {
        output,
        stats: [human_size(total), found.len().to_string(), format!("{:.1}s", start.elapsed().as_secs_f64())],
        items,
    })
}

pub fn remove_system(paths: &[String]) -> Result<super::trash::TrashResult, String> {
    if !super::is_root() {
        return Err("not-elevated".to_string());
    }
    let mut result = super::trash::TrashResult::default();
    let mut valid = Vec::new();
    for raw in paths {
        let path = PathBuf::from(raw);
        let parent_ok = path
            .parent()
            .and_then(|p| std::fs::canonicalize(p).ok())
            .map(|p| Some(p.as_path()) == path.parent())
            .unwrap_or(false);
        let link = path.parent().and_then(|p| p.to_str()).map(|p| SYSTEM_BIN_ROOTS.contains(&p)).unwrap_or(false);
        if !path.is_absolute() || !parent_ok || !system_entry_allowed(&path) || (!link && owned_by_package(&path)) {
            result.errors.push(format!("{}: not a leftover system folder", raw));
            continue;
        }
        valid.push(path);
    }
    if valid.is_empty() {
        return Ok(result);
    }
    let files_dir = super::cleaner::new_backup_dir(Path::new(super::cleaner::SYSTEM_BACKUP_ROOT), None)?;
    if let Some(top) = files_dir.parent() {
        let list: String = valid.iter().map(|p| format!("{}\n", p.display())).collect();
        let _ = std::fs::write(top.join(BACKUP_LIST), list);
    }
    for path in valid {
        let raw = path.to_string_lossy().to_string();
        let bytes = entry_size(&path, path.is_dir() && !dangling(&path));
        let mut cache = super::safefs::DirCache::default();
        let mut dirs = Vec::new();
        let mut failed = None;
        let is_dir = std::fs::symlink_metadata(&path).map(|m| m.is_dir()).unwrap_or(false);
        if !is_dir {
            let dest = files_dir.join(path.strip_prefix("/").unwrap_or(&path));
            match super::safefs::move_out(&mut cache, &path, &dest) {
                Ok(()) => {
                    result.moved.push(raw);
                    result.bytes += bytes;
                }
                Err(e) => result.errors.push(format!("{}: {}", raw, e)),
            }
            continue;
        }
        for entry in WalkDir::new(&path).follow_links(false).follow_root_links(false).same_file_system(true).into_iter() {
            let entry = match entry {
                Ok(e) => e,
                Err(e) => {
                    failed = Some(e.to_string());
                    break;
                }
            };
            let p = entry.path();
            if entry.file_type().is_dir() {
                dirs.push(p.to_path_buf());
                continue;
            }
            let dest = files_dir.join(p.strip_prefix("/").unwrap_or(p));
            if let Err(e) = super::safefs::move_out(&mut cache, p, &dest) {
                failed = Some(e.to_string());
                break;
            }
        }
        if failed.is_none() {
            for d in dirs.iter().rev() {
                if let Err(e) = super::safefs::unlink(&mut cache, d, true) {
                    failed = Some(e.to_string());
                    break;
                }
            }
        }
        match failed {
            None => {
                result.moved.push(raw);
                result.bytes += bytes;
            }
            Some(e) => result.errors.push(format!("{}: {}", raw, e)),
        }
    }
    super::cleaner::prune_backups(Path::new(super::cleaner::SYSTEM_BACKUP_ROOT));
    Ok(result)
}

pub fn restorable(top: &Path, dest: &Path) -> bool {
    let Ok(text) = std::fs::read_to_string(top.join(BACKUP_LIST)) else { return false };
    text.lines().map(str::trim).filter(|l| !l.is_empty()).any(|line| {
        let root = Path::new(line);
        let parent_ok = root
            .parent()
            .and_then(|p| p.to_str())
            .map(|p| SYSTEM_DIR_ROOTS.contains(&p) || SYSTEM_BIN_ROOTS.contains(&p))
            .unwrap_or(false);
        parent_ok && root.file_name().is_some() && dest.starts_with(root)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_match_installed_programs() {
        let mut k = Known::new();
        for n in ["brave-bin", "visual-studio-code-bin", "code", "org.telegram.desktop", "obs-studio", "steam"] {
            k.add(n);
        }
        k.finish();
        assert!(k.matches("BraveSoftware"));
        assert!(k.matches("Code"));
        assert!(k.matches("TelegramDesktop"));
        assert!(k.matches("obs-studio"));
        assert!(k.matches("Steam"));
        assert!(!k.matches("Slack"));
        assert!(!k.matches("discord"));
        k.add("cmake");
        k.finish();
        assert!(k.matches("Kitware"));
        assert!(!k.matches("JetBrains"));
    }

    #[test]
    fn pacsave_names() {
        use super::super::targets::{is_pacsave_name, pacsave_original};
        assert!(is_pacsave_name("pacman.conf.pacsave"));
        assert!(is_pacsave_name("x.conf.pacsave.2"));
        assert!(!is_pacsave_name("x.conf.pacnew"));
        assert!(!is_pacsave_name(".pacsave"));
        assert!(!is_pacsave_name("x.pacsave.bak"));
        assert_eq!(pacsave_original(Path::new("/etc/a.conf.pacsave.1")), Some(PathBuf::from("/etc/a.conf")));
    }
}
