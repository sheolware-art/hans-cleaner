use super::browsers::Task;
use super::guard::Guard;
use super::system::Kind;
use super::Scope;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq)]
pub enum Filter {
    Any,
    OlderThanHours(u64),
    BrokenDesktop,
    StaleKernel,
    Locale,
    DeepJunk,
    DeepBackup,
    PacmanCache,
    PacmanDownload,
    Pacsave,
    CustomDeep,
}

#[derive(Clone, Copy)]
pub enum Orphans {
    Flatpak,
    Snap,
}

pub struct Spec {
    pub pattern: String,
    pub delete_root: bool,
    pub filter: Filter,
    pub exclude: &'static [&'static str],
    pub max_depth: Option<usize>,
    pub orphans: Option<Orphans>,
    pub user_owned: bool,
    pub rule: Option<std::sync::Arc<super::custom::MatchRule>>,
    pub shred: bool,
}

impl Spec {
    pub fn in_scope(&self, scope: Scope) -> bool {
        if self.user_owned || self.pattern.starts_with("~/") {
            scope.includes_home()
        } else {
            scope.includes_system()
        }
    }

    fn mine(mut self) -> Spec {
        self.user_owned = true;
        self
    }
}

pub enum Strategy {
    Paths(Vec<Spec>),
    System(Kind),
    Browser(Task),
    Manual,
}

pub struct Unit {
    pub path: PathBuf,
    pub delete_root: bool,
    pub filter: Filter,
    pub exclude: &'static [&'static str],
    pub max_depth: Option<usize>,
    pub rule: Option<std::sync::Arc<super::custom::MatchRule>>,
    pub shred: bool,
}

pub enum Expanded {
    Units(Vec<Unit>),
    Missing,
}

const TMP_EXCLUDE: &[&str] = &[
    "systemd-private-",
    "snap-private-tmp",
    ".X11-unix",
    ".ICE-unix",
    ".XIM-unix",
    ".font-unix",
    ".Test-unix",
    ".X",
    "tmux-",
    "ssh-",
    "pulse-",
];

fn base(pattern: impl Into<String>, delete_root: bool) -> Spec {
    Spec {
        pattern: pattern.into(),
        delete_root,
        filter: Filter::Any,
        exclude: &[],
        max_depth: None,
        orphans: None,
        user_owned: false,
        rule: None,
        shred: false,
    }
}

fn contents(pattern: impl Into<String>) -> Spec {
    base(pattern, false)
}

fn whole(pattern: impl Into<String>) -> Spec {
    base(pattern, true)
}

fn temp(pattern: &str, hours: u64) -> Spec {
    let mut s = base(pattern, false);
    s.filter = Filter::OlderThanHours(hours);
    s.exclude = TMP_EXCLUDE;
    s
}

fn locale(pattern: &str) -> Spec {
    let mut s = base(pattern, false);
    s.filter = Filter::Locale;
    s
}

pub fn custom_spec(c: super::custom::CustomSpec) -> Spec {
    let mut s = base(c.pattern, c.delete_root);
    s.rule = c.rule;
    s.shred = c.shred;
    if c.deep {
        s.filter = Filter::CustomDeep;
    }
    s
}

fn deep(filter: Filter) -> Spec {
    let mut s = base("~/", false);
    s.filter = filter;
    s
}

const DEEP_JUNK_NAMES: &[&str] = &[".DS_Store", "Thumbs.db", "ehthumbs.db", "ehthumbs_vista.db", "desktop.ini", "Desktop.ini"];
const DEEP_BACKUP_SUFFIXES: &[&str] = &["~", ".bak", ".tmp", ".temp"];
pub const DEEP_SKIP_DIRS: &[&str] = &["node_modules", "snap", "VirtualBox VMs", "lost+found"];

pub fn is_deep_junk_name(name: &str) -> bool {
    DEEP_JUNK_NAMES.contains(&name) || (name.starts_with("._") && name.len() > 2)
}

pub fn is_deep_backup_name(name: &str) -> bool {
    DEEP_BACKUP_SUFFIXES
        .iter()
        .any(|s| name.len() > s.len() && name.to_ascii_lowercase().ends_with(s) && !name.starts_with('.'))
}

pub fn is_deep_filter(filter: Filter) -> bool {
    matches!(filter, Filter::DeepJunk | Filter::DeepBackup | Filter::CustomDeep)
}

pub const LOCALE_ROOTS: &[&str] = &["/usr/share/locale", "/usr/share/man", "/usr/share/help"];

pub fn is_locale_name(name: &str) -> bool {
    let rest = match name.split_once('@') {
        Some((main, modifier)) => {
            if modifier.is_empty() || !modifier.bytes().all(|b| b.is_ascii_lowercase()) {
                return false;
            }
            main
        }
        None => name,
    };
    let rest = match rest.split_once('.') {
        Some((main, codeset)) => {
            if codeset.is_empty()
                || !codeset
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-')
            {
                return false;
            }
            main
        }
        None => rest,
    };
    let (lang, region) = rest.split_once('_').unwrap_or((rest, ""));
    let lang_ok = (2..=3).contains(&lang.len()) && lang.bytes().all(|b| b.is_ascii_lowercase());
    let region_ok = region.is_empty()
        || (region.len() == 2 && region.bytes().all(|b| b.is_ascii_uppercase()))
        || (region.len() == 3 && region.bytes().all(|b| b.is_ascii_digit()))
        || (region.len() == 4
            && region.as_bytes()[0].is_ascii_uppercase()
            && region.bytes().skip(1).all(|b| b.is_ascii_lowercase()));
    lang_ok && region_ok
}

pub fn locale_language(name: &str) -> String {
    name.split(['_', '.', '@', '-'])
        .next()
        .unwrap_or("")
        .to_ascii_lowercase()
}

fn orphans(pattern: &str, kind: Orphans) -> Spec {
    let mut s = base(pattern, false);
    s.max_depth = Some(1);
    s.orphans = Some(kind);
    s
}

pub const CHROMIUM_ROOTS: &[&str] = &[
    "~/.config/google-chrome",
    "~/.config/google-chrome-beta",
    "~/.config/google-chrome-unstable",
    "~/.config/chromium",
    "~/snap/chromium/common/chromium",
    "~/.config/BraveSoftware/Brave-Browser",
    "~/.config/vivaldi",
    "~/.config/microsoft-edge",
    "~/.config/microsoft-edge-beta",
    "~/.config/opera",
    "~/.var/app/com.google.Chrome/config/google-chrome",
    "~/.var/app/org.chromium.Chromium/config/chromium",
    "~/.var/app/com.brave.Browser/config/BraveSoftware/Brave-Browser",
    "~/.var/app/com.microsoft.Edge/config/microsoft-edge",
    "~/.var/app/com.vivaldi.Vivaldi/config/vivaldi",
    "~/.var/app/com.opera.Opera/config/opera",
];

const CHROMIUM_PROFILE_CACHES: &[&str] = &[
    "Cache",
    "Code Cache",
    "GPUCache",
    "DawnCache",
    "DawnGraphiteCache",
    "DawnWebGPUCache",
    "Service Worker/CacheStorage",
    "Service Worker/ScriptCache",
];

const CHROMIUM_ROOT_CACHES: &[&str] = &[
    "GrShaderCache",
    "ShaderCache",
    "GraphiteDawnCache",
    "component_crx_cache",
];

const ELECTRON_CACHES: &[&str] = &[
    "Cache",
    "Code Cache",
    "CachedData",
    "GPUCache",
    "DawnCache",
    "DawnGraphiteCache",
    "DawnWebGPUCache",
    "GrShaderCache",
    "ShaderCache",
    "Service Worker/CacheStorage",
    "Service Worker/ScriptCache",
];

const CONDA_ROOTS: &[&str] = &[
    "~/miniconda3",
    "~/anaconda3",
    "~/miniforge3",
    "~/mambaforge",
    "~/.conda",
];

pub const ALL_IDS: &[&str] = &[
    "tmp",
    "user-cache",
    "font-cache",
    "thumbnails",
    "apt-cache",
    "orphans",
    "partial-pkg",
    "locales",
    "residual-config",
    "journal",
    "archived-logs",
    "crash-reports",
    "old-kernels",
    "grub-leftovers",
    "snapshots",
    "flatpak",
    "snap",
    "flatpak-appdata",
    "docker",
    "npm",
    "pip",
    "cargo",
    "jvm-caches",
    "trash",
    "external-trash",
    "recent",
    "clipboard",
    "desktop-shortcuts",
    "browser-cache",
    "chat-apps",
    "ide-cache",
    "steam-shader",
    "wine",
    "libvirt-images",
    "virtualbox",
    "abrt-apport",
    "core-dumps",
    "packagekit",
    "fwupd",
    "flatpak-orphans",
    "ccache",
    "cups-spool",
    "dns-cache",
    "samba-cache",
    "pipewire",
    "plasmashell",
    "icon-cache",
    "kdump",
    "kdump-config",
    "browser-history",
    "browser-cookies",
    "browser-session",
    "browser-forms",
    "browser-passwords",
    "browser-sitedata",
    "browser-vacuum",
    "electron-apps",
    "game-logs",
    "legacy-plugins",
    "js-stores",
    "go-cargo-src",
    "conda-pkgs",
    "mobile-dev",
    "other-dev-caches",
    "shell-history",
    "session-logs",
    "activity-history",
    "deep-junk",
    "deep-backup",
];

pub fn rank(id: &str) -> usize {
    if let Some(pos) = ALL_IDS.iter().position(|x| *x == id) {
        return pos;
    }
    if super::custom::is_dynamic(id) {
        if let Some(pos) = super::custom::ids().iter().position(|x| x == id) {
            return ALL_IDS.len() + pos;
        }
    }
    usize::MAX
}

pub const SHELL_HISTORY: &[&str] = &[
    "~/.bash_history",
    "~/.zsh_history",
    "~/.zhistory",
    "~/.local/share/fish/fish_history",
    "~/.python_history",
    "~/.node_repl_history",
    "~/.lesshst",
    "~/.mysql_history",
    "~/.psql_history",
    "~/.sqlite_history",
    "~/.viminfo",
];

pub fn strategy(id: &str) -> Option<Strategy> {
    if super::custom::is_dynamic(id) {
        return super::custom::specs(id).map(|list| {
            Strategy::Paths(
                list.into_iter()
                    .map(custom_spec)
                    .collect(),
            )
        });
    }
    let specs = match id {
        "tmp" => vec![temp("/tmp", 72), temp("/var/tmp", 168)],
        "user-cache" => vec![contents("~/.cache")],
        "font-cache" => vec![contents("~/.cache/fontconfig")],
        "thumbnails" => vec![contents("~/.cache/thumbnails"), contents("~/.thumbnails")],
        "apt-cache" => vec![
            whole("/var/cache/apt/archives/*.deb"),
            {
                let mut s = contents(PACMAN_CACHE);
                s.filter = Filter::PacmanCache;
                s.max_depth = Some(1);
                s
            },
            whole("/var/cache/dnf/*/packages/*.rpm"),
            whole("/var/cache/libdnf5/*/packages/*.rpm"),
            whole("/var/cache/zypp/packages/*/*/*.rpm"),
        ],
        "partial-pkg" => vec![contents("/var/cache/apt/archives/partial"), {
            let mut s = whole(format!("{}/download-*", PACMAN_CACHE));
            s.filter = Filter::PacmanDownload;
            s
        }],
        "journal" => return Some(Strategy::System(Kind::Journal)),
        "orphans" => return Some(Strategy::System(Kind::Orphans)),
        "residual-config" => {
            if !Path::new(PACMAN_DB).is_dir() {
                return Some(Strategy::System(Kind::ResidualConfig));
            }
            let mut s = contents("/etc");
            s.filter = Filter::Pacsave;
            vec![s]
        }
        "old-kernels" => return Some(Strategy::System(Kind::OldKernels)),
        "snap" => return Some(Strategy::System(Kind::SnapRevisions)),
        "flatpak" => return Some(Strategy::System(Kind::FlatpakUnused)),
        "docker" => return Some(Strategy::System(Kind::Containers)),
        "cups-spool" => return Some(Strategy::System(Kind::PrintQueue)),
        "dns-cache" => return Some(Strategy::System(Kind::DnsCache)),
        "archived-logs" => vec![
            whole("/var/log/*.gz"),
            whole("/var/log/*.xz"),
            whole("/var/log/*.bz2"),
            whole("/var/log/*.zst"),
            whole("/var/log/*.[0-9]"),
            whole("/var/log/*.old"),
            whole("/var/log/*/*.gz"),
            whole("/var/log/*/*.xz"),
            whole("/var/log/*/*.bz2"),
            whole("/var/log/*/*.zst"),
            whole("/var/log/*/*.[0-9]"),
        ],
        "crash-reports" => vec![
            whole("/var/crash/*.crash"),
            whole("/var/crash/*.upload"),
            whole("/var/crash/*.uploaded"),
        ],
        "flatpak-appdata" => vec![contents("~/.var/app/*/cache")],
        "npm" => vec![contents("~/.npm/_cacache"), contents("~/.cache/yarn")],
        "pip" => vec![contents("~/.cache/pip")],
        "cargo" => vec![
            contents("~/.cargo/registry/cache"),
            contents("~/.cache/go-build"),
        ],
        "jvm-caches" => vec![contents("~/.gradle/caches"), contents("~/.m2/repository")],
        "trash" => vec![
            contents("~/.local/share/Trash/files"),
            contents("~/.local/share/Trash/info"),
            contents("~/.local/share/Trash/expunged"),
        ],
        "external-trash" => vec![
            contents("/media/*/*/.Trash-{uid}").mine(),
            contents("/run/media/*/*/.Trash-{uid}").mine(),
            contents("/mnt/*/.Trash-{uid}").mine(),
        ],
        "recent" => vec![whole("~/.local/share/recently-used.xbel")],
        "clipboard" => vec![
            whole("~/.local/share/klipper/history2.lst"),
            whole("~/.local/share/gpaste/*.xml"),
            whole("~/.cache/cliphist/db"),
            whole("~/.cache/xfce4/clipman/textsrc"),
        ],
        "desktop-shortcuts" => vec![{
            let mut s = contents("~/.local/share/applications");
            s.filter = Filter::BrokenDesktop;
            s.max_depth = Some(1);
            s
        }],
        "browser-cache" => vec![
            contents("~/.cache/mozilla"),
            contents("~/.cache/google-chrome"),
            contents("~/.cache/chromium"),
            contents("~/.cache/BraveSoftware"),
            contents("~/.cache/vivaldi"),
            contents("~/.cache/microsoft-edge"),
            contents("~/.cache/opera"),
            contents("~/snap/firefox/common/.cache/mozilla"),
            contents("~/snap/chromium/common/.cache/chromium"),
            contents("~/.cache/epiphany"),
            contents("~/.var/app/org.gnome.Epiphany/cache/epiphany"),
            contents("~/.cache/falkon"),
            contents("~/.cache/konqueror"),
        ]
        .into_iter()
        .chain(CHROMIUM_ROOTS.iter().flat_map(|root| {
            let profile = CHROMIUM_PROFILE_CACHES.iter().flat_map(move |c| {
                [
                    contents(format!("{}/*/{}", root, c)),
                    contents(format!("{}/{}", root, c)),
                ]
            });
            let shared = CHROMIUM_ROOT_CACHES
                .iter()
                .map(move |c| contents(format!("{}/{}", root, c)));
            profile.chain(shared).collect::<Vec<_>>()
        }))
        .collect(),
        "chat-apps" => vec![
            contents("~/.config/discord/Cache"),
            contents("~/.config/discord/Code Cache"),
            contents("~/.config/discord/GPUCache"),
            contents("~/.config/Slack/Cache"),
            contents("~/.config/Slack/Code Cache"),
            contents("~/.config/Slack/GPUCache"),
            contents("~/.local/share/TelegramDesktop/tdata/user_data"),
        ],
        "ide-cache" => vec![
            contents("~/.config/Code/Cache"),
            contents("~/.config/Code/CachedData"),
            contents("~/.config/Code/Code Cache"),
            contents("~/.config/Code/GPUCache"),
            contents("~/.cache/JetBrains"),
        ],
        "steam-shader" => vec![
            contents("~/.steam/steam/steamapps/shadercache"),
            contents("~/.local/share/Steam/steamapps/shadercache"),
        ],
        "wine" => vec![
            contents("~/.wine/drive_c/windows/temp"),
            contents("~/.wine/drive_c/users/*/Temp"),
            contents("~/.wine/drive_c/users/*/AppData/Local/Temp"),
        ],
        "abrt-apport" => vec![contents("/var/spool/apport"), contents("/var/spool/abrt")],
        "core-dumps" => vec![contents("/var/lib/systemd/coredump")],
        "packagekit" => vec![contents("/var/cache/PackageKit")],
        "fwupd" => vec![contents("~/.cache/fwupd"), contents("/var/cache/fwupd")],
        "flatpak-orphans" => vec![
            orphans("~/.var/app", Orphans::Flatpak),
            orphans("~/snap", Orphans::Snap),
        ],
        "ccache" => vec![contents("~/.cache/ccache"), contents("~/.ccache")],
        "pipewire" => vec![contents("~/.cache/pipewire")],
        "plasmashell" => vec![
            whole("~/.cache/plasmashell*"),
            whole("~/.cache/plasma_theme_*.kcache"),
            whole("~/.cache/plasma-svgelements*"),
        ],
        "icon-cache" => vec![whole("~/.cache/icon-cache.kcache")],
        "kdump" => vec![whole("/var/crash/[0-9]*")],
        "kdump-config" => vec![{
            let mut s = contents("/var/lib/kdump");
            s.filter = Filter::StaleKernel;
            s.max_depth = Some(1);
            s
        }],
        "browser-history" => return Some(Strategy::Browser(Task::History)),
        "browser-cookies" => return Some(Strategy::Browser(Task::Cookies)),
        "browser-session" => return Some(Strategy::Browser(Task::Session)),
        "browser-forms" => return Some(Strategy::Browser(Task::Forms)),
        "browser-passwords" => return Some(Strategy::Browser(Task::Passwords)),
        "browser-vacuum" => return Some(Strategy::Browser(Task::Vacuum)),
        "browser-sitedata" => return Some(Strategy::Browser(Task::SiteData)),
        "electron-apps" => ELECTRON_CACHES
            .iter()
            .flat_map(|c| {
                [
                    contents(format!("~/.config/*/{}", c)),
                    contents(format!("~/.config/*/*/{}", c)),
                ]
            })
            .collect(),
        "game-logs" => vec![
            contents("~/.local/share/Steam/appcache/httpcache"),
            contents("~/.steam/steam/appcache/httpcache"),
            contents("~/.local/share/Steam/logs"),
            contents("~/.local/share/Steam/dumps"),
            contents("~/.minecraft/logs"),
            contents("~/.minecraft/crash-reports"),
        ],
        "legacy-plugins" => vec![
            contents("~/.adobe/Flash_Player"),
            contents("~/.macromedia/Flash_Player"),
            contents("~/.java/deployment/cache"),
        ],
        "js-stores" => vec![
            contents("~/.local/share/pnpm/store"),
            contents("~/.bun/install/cache"),
            contents("~/.yarn/berry/cache"),
            contents("~/.cache/deno"),
        ],
        "go-cargo-src" => vec![
            contents("~/go/pkg/mod"),
            contents("~/.cargo/git/checkouts"),
            contents("~/.cargo/git/db"),
            contents("~/.cargo/registry/src"),
        ],
        "conda-pkgs" => CONDA_ROOTS
            .iter()
            .flat_map(|r| {
                [
                    whole(format!("{}/pkgs/*.tar.bz2", r)),
                    whole(format!("{}/pkgs/*.conda", r)),
                ]
            })
            .collect(),
        "mobile-dev" => vec![
            contents("~/.android/cache"),
            contents("~/.android/build-cache"),
            contents("~/.pub-cache/hosted"),
            contents("~/.gradle/wrapper/dists"),
        ],
        "other-dev-caches" => vec![
            contents("~/.nuget/packages"),
            contents("~/.ivy2/cache"),
            contents("~/.terraform.d/plugin-cache"),
            contents("~/.local/share/gem/ruby/*/cache"),
            contents("~/.gem/ruby/*/cache"),
            contents("~/.m2/wrapper/dists"),
        ],
        "shell-history" => SHELL_HISTORY.iter().map(|f| whole(*f)).collect(),
        "session-logs" => vec![
            whole("~/.xsession-errors"),
            whole("~/.xsession-errors.old"),
            whole("~/.local/share/xorg/*.log"),
            whole("~/.local/share/xorg/*.log.old"),
        ],
        "activity-history" => vec![
            contents("~/.local/share/RecentDocuments"),
            whole("~/.local/share/zeitgeist/activity.sqlite"),
            whole("~/.local/share/zeitgeist/activity.sqlite-wal"),
            whole("~/.local/share/zeitgeist/activity.sqlite-shm"),
        ],
        "deep-junk" => vec![deep(Filter::DeepJunk)],
        "deep-backup" => vec![deep(Filter::DeepBackup)],
        "locales" => LOCALE_ROOTS.iter().map(|r| locale(r)).collect(),
        "grub-leftovers" | "snapshots" | "libvirt-images" | "virtualbox" | "samba-cache" => {
            return Some(Strategy::Manual)
        }
        _ => return None,
    };
    Some(Strategy::Paths(specs))
}

pub fn has_wildcard(s: &str) -> bool {
    s.contains(['*', '?', '['])
}

struct Expansion {
    base_exists: bool,
    paths: Vec<PathBuf>,
}

fn expand_pattern(pattern: &str, guard: &Guard) -> Expansion {
    let pattern = pattern.replace("{uid}", &super::uid().to_string());
    let (literal_prefix, escaped_prefix, rest) = match pattern.strip_prefix("~/") {
        Some(rest) => {
            let home = guard.home().to_string_lossy().to_string();
            (
                format!("{}/", home),
                format!("{}/", glob::Pattern::escape(&home)),
                rest.to_string(),
            )
        }
        None => (String::new(), String::new(), pattern.clone()),
    };
    let literal_part: Vec<&str> = rest.split('/').take_while(|c| !has_wildcard(c)).collect();
    let base = PathBuf::from(format!("{}{}", literal_prefix, literal_part.join("/")));
    let base_exists = std::fs::symlink_metadata(&base).is_ok();
    if !has_wildcard(&rest) {
        let paths = if base_exists { vec![base] } else { Vec::new() };
        return Expansion { base_exists, paths };
    }
    let paths = match glob::glob(&format!("{}{}", escaped_prefix, rest)) {
        Ok(found) => found.filter_map(Result::ok).collect(),
        Err(_) => Vec::new(),
    };
    Expansion { base_exists, paths }
}

fn installed_flatpaks() -> Option<HashSet<String>> {
    let out = super::run(
        super::command("flatpak").args(["list", "--app", "--columns=application"]),
        super::PROBE_SECS,
        None,
    )
    .ok()?;
    if !out.status.success() {
        return None;
    }
    Some(
        String::from_utf8_lossy(&out.stdout)
            .lines()
            .map(|l| l.trim().to_string())
            .filter(|l| !l.is_empty())
            .collect(),
    )
}

fn installed_snaps() -> Option<HashSet<String>> {
    let out = super::run(super::command("snap").arg("list"), super::PROBE_SECS, None).ok()?;
    if !out.status.success() {
        return None;
    }
    Some(
        String::from_utf8_lossy(&out.stdout)
            .lines()
            .skip(1)
            .filter_map(|l| l.split_whitespace().next().map(str::to_string))
            .collect(),
    )
}

fn orphan_units(root: &Path, kind: Orphans, guard: &Guard) -> Option<Vec<Unit>> {
    let installed = match kind {
        Orphans::Flatpak => installed_flatpaks()?,
        Orphans::Snap => installed_snaps()?,
    };
    let entries = std::fs::read_dir(root).ok()?;
    let mut units = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        let is_dir = entry.file_type().map(|t| t.is_dir()).unwrap_or(false);
        if !is_dir || installed.contains(&name) {
            continue;
        }
        if matches!(kind, Orphans::Flatpak) && !name.contains('.') {
            continue;
        }
        if matches!(kind, Orphans::Snap) && name == "bin" {
            continue;
        }
        if let Some(path) = guard.resolve_root(&entry.path(), true) {
            units.push(Unit {
                path,
                delete_root: true,
                filter: Filter::Any,
                exclude: &[],
                max_depth: None,
                rule: None,
                shred: false,
            });
        }
    }
    Some(units)
}

const APP_SPECIFIC: &[&str] = &[
    "dns-cache",
    "browser-cache",
    "browser-history",
    "browser-cookies",
    "browser-session",
    "browser-forms",
    "browser-passwords",
    "browser-sitedata",
    "browser-vacuum",
    "chat-apps",
    "ide-cache",
    "steam-shader",
    "wine",
    "electron-apps",
    "game-logs",
    "legacy-plugins",
    "npm",
    "pip",
    "cargo",
    "jvm-caches",
    "ccache",
    "js-stores",
    "go-cargo-src",
    "conda-pkgs",
    "mobile-dev",
    "other-dev-caches",
    "plasmashell",
    "activity-history",
];

pub fn present(id: &str, guard: &Guard) -> bool {
    if !APP_SPECIFIC.contains(&id) {
        return true;
    }
    match strategy(id) {
        Some(Strategy::Paths(specs)) => specs
            .iter()
            .any(|s| expand_pattern(&s.pattern, guard).base_exists),
        Some(Strategy::Browser(_)) => super::browsers::any_profile(guard.home()),
        Some(Strategy::System(Kind::DnsCache)) => super::system::has_resolved(),
        _ => true,
    }
}

pub fn in_scope(specs: &[Spec], scope: Scope) -> bool {
    specs.iter().any(|s| s.in_scope(scope))
}

pub fn expand(specs: &[Spec], guard: &Guard, scope: Scope) -> Expanded {
    let mut units: Vec<Unit> = Vec::new();
    let mut seen: HashSet<PathBuf> = HashSet::new();
    let mut found_any = false;
    for spec in specs.iter().filter(|s| s.in_scope(scope)) {
        let expansion = expand_pattern(&spec.pattern, guard);
        if expansion.base_exists && spec.orphans.is_none() {
            found_any = true;
        }
        for raw in expansion.paths {
            if let Some(kind) = spec.orphans {
                let Some(root) = guard.resolve_root(&raw, false) else {
                    continue;
                };
                let Some(list) = orphan_units(&root, kind, guard) else {
                    continue;
                };
                found_any = true;
                for u in list {
                    if seen.insert(u.path.clone()) {
                        units.push(u);
                    }
                }
                continue;
            }
            let Some(path) = guard.resolve_root(&raw, spec.delete_root) else {
                continue;
            };
            if !spec.delete_root && !path.is_dir() {
                continue;
            }
            if spec.delete_root {
                if let Some(rule) = &spec.rule {
                    let is_dir = std::fs::symlink_metadata(&path).map(|m| m.is_dir()).unwrap_or(false);
                    if !rule.accepts(&path, is_dir) {
                        continue;
                    }
                }
            }
            if seen.insert(path.clone()) {
                units.push(Unit {
                    path,
                    delete_root: spec.delete_root,
                    filter: spec.filter,
                    exclude: spec.exclude,
                    max_depth: spec.max_depth,
                    rule: spec.rule.clone(),
                    shred: spec.shred,
                });
            }
        }
    }
    if found_any {
        Expanded::Units(units)
    } else {
        Expanded::Missing
    }
}

pub fn all_roots(guard: &Guard) -> Vec<(String, PathBuf)> {
    let mut roots = Vec::new();
    let custom = super::custom::ids();
    for id in ALL_IDS
        .iter()
        .copied()
        .chain(custom.iter().map(|s| s.as_str()))
    {
        if let Some(Strategy::Paths(specs)) = strategy(id) {
            for spec in specs.iter().filter(|s| s.orphans.is_none()) {
                for raw in expand_pattern(&spec.pattern, guard).paths {
                    if let Some(p) = guard.resolve_root(&raw, spec.delete_root) {
                        roots.push((id.to_string(), p));
                    }
                }
            }
        }
    }
    roots
}

fn desktop_value<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    let mut in_entry = false;
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_entry = line == "[Desktop Entry]";
            continue;
        }
        if !in_entry {
            continue;
        }
        if let Some(rest) = line.strip_prefix(key) {
            if let Some(v) = rest.trim_start().strip_prefix('=') {
                return Some(v.trim());
            }
        }
    }
    None
}

fn program_exists(prog: &str) -> bool {
    !prog.starts_with('/') || Path::new(prog).exists()
}

fn exec_tokens(exec: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    let mut has_token = false;
    let mut chars = exec.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => {
                in_quotes = !in_quotes;
                has_token = true;
            }
            '\\' if in_quotes => {
                if let Some(n) = chars.next() {
                    cur.push(n);
                }
            }
            c if c.is_whitespace() && !in_quotes => {
                if has_token {
                    tokens.push(std::mem::take(&mut cur));
                    has_token = false;
                }
            }
            c => {
                cur.push(c);
                has_token = true;
            }
        }
    }
    if has_token {
        tokens.push(cur);
    }
    tokens
}

fn exec_program(exec: &str) -> String {
    let tokens = exec_tokens(exec);
    let mut iter = tokens.iter();
    let mut first = iter.next().map(String::as_str).unwrap_or("");
    if first == "env" || first.ends_with("/env") {
        first = "";
        while let Some(t) = iter.next() {
            if matches!(t.as_str(), "-u" | "--unset" | "-C" | "--chdir") {
                iter.next();
            } else if !t.contains('=') && !t.starts_with('-') {
                first = t;
                break;
            }
        }
    }
    first.to_string()
}

pub const PACMAN_CACHE: &str = "/var/cache/pacman/pkg";
pub const PACMAN_DB: &str = "/var/lib/pacman/local";
pub const PACMAN_LOCK: &str = "/var/lib/pacman/db.lck";

pub fn is_pacsave_name(name: &str) -> bool {
    let Some(pos) = name.rfind(".pacsave") else { return false };
    let rest = &name[pos + ".pacsave".len()..];
    pos > 0 && (rest.is_empty() || (rest.len() > 1 && rest.starts_with('.') && rest[1..].bytes().all(|b| b.is_ascii_digit())))
}

pub fn pacsave_original(path: &Path) -> Option<PathBuf> {
    let name = path.file_name()?.to_string_lossy();
    let pos = name.rfind(".pacsave")?;
    Some(path.with_file_name(&name[..pos]))
}

pub fn removable_pacsaves() -> HashSet<PathBuf> {
    let mut out = HashSet::new();
    if !Path::new(PACMAN_DB).is_dir() {
        return out;
    }
    let found: Vec<PathBuf> = walkdir::WalkDir::new("/etc")
        .follow_links(false)
        .same_file_system(true)
        .max_depth(8)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_file() && is_pacsave_name(&e.file_name().to_string_lossy()))
        .map(|e| e.into_path())
        .collect();
    for path in found {
        let Some(original) = pacsave_original(&path) else { continue };
        let owned = super::run(
            super::command("pacman").arg("-Qoq").arg(&original),
            super::PROBE_SECS,
            None,
        )
        .map(|o| o.status.success())
        .unwrap_or(true);
        if !owned {
            out.insert(path);
        }
    }
    out
}
const PACMAN_KEEP_VERSIONS: usize = 3;

fn pacman_package(file: &str) -> Option<(String, String)> {
    let base = file.split(".pkg.tar").next()?;
    let mut parts = base.rsplitn(4, '-');
    let _arch = parts.next()?;
    let rel = parts.next()?;
    let ver = parts.next()?;
    let name = parts.next()?;
    Some((name.to_string(), format!("{}-{}", ver, rel)))
}

pub fn pacman_keep() -> Option<HashSet<String>> {
    let entries = std::fs::read_dir(PACMAN_CACHE).ok()?;
    let out = super::run(super::command("pacman").arg("-Q"), super::PROBE_SECS, None).ok()?;
    if !out.status.success() {
        return None;
    }
    let installed: std::collections::HashMap<String, String> = String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(|l| l.split_once(' '))
        .map(|(n, v)| (n.to_string(), v.trim().to_string()))
        .collect();
    let mut by_name: std::collections::HashMap<String, Vec<(String, String)>> = std::collections::HashMap::new();
    for entry in entries.flatten() {
        let file = entry.file_name().to_string_lossy().to_string();
        if let Some((name, version)) = pacman_package(&file) {
            by_name.entry(name).or_default().push((version, file));
        }
    }
    let mut keep = HashSet::new();
    for (name, mut files) in by_name {
        let Some(current) = installed.get(&name) else { continue };
        files.sort_by(|a, b| super::system::version_cmp(&b.0, &a.0));
        let mut versions: Vec<&str> = files.iter().map(|(v, _)| v.as_str()).collect();
        versions.dedup();
        let kept: HashSet<&str> = versions
            .into_iter()
            .take(PACMAN_KEEP_VERSIONS)
            .chain(std::iter::once(current.as_str()))
            .collect();
        for (version, file) in &files {
            if kept.contains(version.as_str()) {
                keep.insert(file.clone());
            }
        }
    }
    Some(keep)
}

pub fn installed_kernels() -> HashSet<String> {
    let mut set = HashSet::new();
    for dir in ["/lib/modules", "/usr/lib/modules"] {
        if let Ok(entries) = std::fs::read_dir(dir) {
            for e in entries.flatten() {
                set.insert(e.file_name().to_string_lossy().to_string());
            }
        }
    }
    set
}

pub fn is_stale_kernel_file(path: &Path, installed: &HashSet<String>) -> bool {
    if installed.is_empty() {
        return false;
    }
    let Some(name) = path.file_name().map(|n| n.to_string_lossy().to_string()) else {
        return false;
    };
    let Some(pos) = name.find(|c: char| c.is_ascii_digit()) else {
        return false;
    };
    if pos == 0 || !name[..pos].ends_with(['-', '.']) {
        return false;
    }
    let version = &name[pos..];
    if !version.contains('.') {
        return false;
    }
    !installed.iter().any(|k| {
        version == k
            || version.starts_with(&format!("{}.", k))
            || version.starts_with(&format!("{}-", k))
    })
}

pub fn is_broken_desktop(path: &Path) -> bool {
    if path.extension().map(|e| e != "desktop").unwrap_or(true) {
        return false;
    }
    let Ok(meta) = std::fs::symlink_metadata(path) else {
        return false;
    };
    if meta.file_type().is_symlink() {
        return std::fs::metadata(path).is_err();
    }
    let Ok(text) = std::fs::read_to_string(path) else {
        return false;
    };
    if let Some(try_exec) = desktop_value(&text, "TryExec") {
        if !program_exists(try_exec) {
            return true;
        }
    }
    match desktop_value(&text, "Exec") {
        Some(exec) => !program_exists(&exec_program(exec)),
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dns_cache_size_is_read() {
        let text = "Transactions\n  Current Transactions: 0\nCache\n  Current Cache Size: 37\n  Cache Hits: 120\n";
        assert_eq!(super::super::system::dns_cache_size(text), Some(37));
        assert_eq!(super::super::system::dns_cache_size("nothing"), None);
    }

    #[test]
    fn locale_names() {
        for ok in ["de", "pt_BR", "sr@latin", "zh_CN.UTF-8", "es_419", "zh_Hans", "ast"] {
            assert!(is_locale_name(ok), "{}", ok);
        }
        for bad in ["man1", "C", "locale.alias", "DE", "de_br", "x", "de@", "de.", "abcd"] {
            assert!(!is_locale_name(bad), "{}", bad);
        }
        assert_eq!(locale_language("pt_BR.UTF-8"), "pt");
        assert_eq!(locale_language("sr@latin"), "sr");
    }

    #[test]
    fn deep_names() {
        assert!(is_deep_junk_name("Thumbs.db"));
        assert!(is_deep_junk_name("._photo.jpg"));
        assert!(!is_deep_junk_name("._"));
        assert!(!is_deep_junk_name("photo.jpg"));
        assert!(is_deep_backup_name("notes.txt~"));
        assert!(is_deep_backup_name("data.BAK"));
        assert!(!is_deep_backup_name(".bak"));
        assert!(!is_deep_backup_name(".config.bak"));
        assert!(!is_deep_backup_name("backup"));
    }

    #[test]
    fn stale_kernel_files() {
        let installed: HashSet<String> = ["6.8.0-45-generic".to_string()].into_iter().collect();
        assert!(!is_stale_kernel_file(Path::new("/var/lib/kdump/vmlinuz-6.8.0-45-generic"), &installed));
        assert!(!is_stale_kernel_file(Path::new("/var/lib/kdump/initrd.img-6.8.0-45-generic.bak"), &installed));
        assert!(is_stale_kernel_file(Path::new("/var/lib/kdump/vmlinuz-6.5.0-10-generic"), &installed));
        assert!(!is_stale_kernel_file(Path::new("/var/lib/kdump/kdump-config"), &installed));
        assert!(!is_stale_kernel_file(Path::new("/var/lib/kdump/vmlinuz-6.5.0"), &HashSet::new()));
    }

    #[test]
    fn exec_parsing() {
        assert_eq!(exec_program("/usr/bin/app --flag %U"), "/usr/bin/app");
        assert_eq!(exec_program("env FOO=1 -u BAR /opt/app/run"), "/opt/app/run");
        assert_eq!(exec_program("\"/opt/My App/run\" %F"), "/opt/My App/run");
        assert_eq!(exec_tokens("a \"b c\" d"), vec!["a", "b c", "d"]);
    }

    #[test]
    fn every_listed_id_has_a_strategy() {
        for id in ALL_IDS {
            assert!(strategy(id).is_some(), "{} has no strategy", id);
        }
        assert!(strategy("no-such-item").is_none());
    }

    #[test]
    fn pacman_file_names() {
        assert_eq!(
            pacman_package("7zip-26.04-1.1-x86_64_v3.pkg.tar.zst.sig"),
            Some(("7zip".to_string(), "26.04-1.1".to_string()))
        );
        assert_eq!(
            pacman_package("lib32-gcc-libs-14.2.1+r134-1-x86_64.pkg.tar.zst"),
            Some(("lib32-gcc-libs".to_string(), "14.2.1+r134-1".to_string()))
        );
        assert_eq!(pacman_package("readme.txt"), None);
    }

    #[test]
    fn wildcards() {
        assert!(has_wildcard("a/*.log"));
        assert!(has_wildcard("a/[0-9]"));
        assert!(!has_wildcard("a/b.log"));
    }
}
