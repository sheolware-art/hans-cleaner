use std::path::{Component, Path, PathBuf};

const PROTECTED: &[&str] = &[
    "/etc", "/boot", "/usr", "/bin", "/sbin", "/lib", "/lib32", "/lib64", "/libx32", "/opt",
    "/srv", "/proc", "/sys", "/dev", "/efi",
];

const CACHE_DIRS: &[&str] = &[
    "Cache",
    "Code Cache",
    "CachedData",
    "GPUCache",
    "DawnCache",
    "DawnGraphiteCache",
    "DawnWebGPUCache",
    "GrShaderCache",
    "ShaderCache",
    "GraphiteDawnCache",
    "CacheStorage",
    "ScriptCache",
    "component_crx_cache",
];

const BROWSER_ROOTS: &[&str] = &[
    ".mozilla",
    ".config/mozilla",
    ".librewolf",
    ".waterfox",
    ".floorp",
    ".zen",
    ".config/google-chrome",
    ".config/google-chrome-beta",
    ".config/google-chrome-unstable",
    ".config/chromium",
    ".config/BraveSoftware",
    ".config/vivaldi",
    ".config/microsoft-edge",
    ".config/microsoft-edge-beta",
    ".config/opera",
];

struct Allowed {
    base: PathBuf,
    exact: bool,
    requires: &'static [&'static str],
    locale: bool,
    pattern: Option<(glob::Pattern, bool)>,
    name_rule: Option<fn(&str) -> bool>,
    deep_rule: Option<std::sync::Arc<super::custom::MatchRule>>,
}

impl Allowed {
    fn new(base: PathBuf, exact: bool, requires: &'static [&'static str]) -> Allowed {
        Allowed {
            base,
            exact,
            requires,
            locale: false,
            pattern: None,
            name_rule: None,
            deep_rule: None,
        }
    }
}

pub fn glob_opts() -> glob::MatchOptions {
    glob::MatchOptions {
        case_sensitive: true,
        require_literal_separator: true,
        require_literal_leading_dot: false,
    }
}

pub struct Guard {
    home: PathBuf,
    protect: bool,
    allowed: Vec<Allowed>,
}

fn canonical_or_raw(p: PathBuf) -> PathBuf {
    std::fs::canonicalize(&p).unwrap_or(p)
}

fn is_lexically_clean(p: &Path) -> bool {
    p.is_absolute()
        && p.components()
            .all(|c| !matches!(c, Component::ParentDir | Component::CurDir))
}

impl Guard {
    pub fn new(protect: bool) -> Option<Guard> {
        let home = canonical_or_raw(super::home_dir()?);
        if home == Path::new("/") {
            return None;
        }
        let h = |rel: &str| canonical_or_raw(home.join(rel));
        let s = |abs: &str| canonical_or_raw(PathBuf::from(abs));
        let dir = |base: PathBuf| Allowed::new(base, false, &[]);
        let req =
            |base: PathBuf, requires: &'static [&'static str]| Allowed::new(base, false, requires);

        let allowed = vec![
            dir(h(".cache")),
            dir(h(".local/share/Trash")),
            Allowed::new(h(".local/share/recently-used.xbel"), true, &[]),
            Allowed::new(h(".local/share/klipper/history2.lst"), true, &[]),
            dir(h(".local/share/gpaste")),
            dir(h(".local/share/applications")),
            dir(h(".npm/_cacache")),
            dir(h(".cargo/registry/cache")),
            dir(h(".gradle/caches")),
            dir(h(".m2/repository")),
            dir(h(".var/app")),
            dir(h("snap")),
            dir(h(".ccache")),
            req(h(".config"), CACHE_DIRS),
            req(h(".local/share/TelegramDesktop"), &["user_data"]),
            req(h(".steam"), &["shadercache", "httpcache", "logs", "dumps"]),
            req(
                h(".local/share/Steam"),
                &["shadercache", "httpcache", "logs", "dumps"],
            ),
            req(h(".wine"), &["temp", "Temp"]),
            req(h(".minecraft"), &["logs", "crash-reports"]),
            req(h(".adobe"), &["Flash_Player"]),
            req(h(".macromedia"), &["Flash_Player"]),
            req(h(".java/deployment"), &["cache"]),
            dir(h(".thumbnails")),
            dir(h(".local/share/pnpm/store")),
            dir(h(".bun/install/cache")),
            dir(h(".yarn/berry/cache")),
            dir(h("go/pkg/mod")),
            dir(h(".cargo/git/checkouts")),
            dir(h(".cargo/git/db")),
            dir(h(".cargo/registry/src")),
            req(h("miniconda3"), &["pkgs"]),
            req(h("anaconda3"), &["pkgs"]),
            req(h("miniforge3"), &["pkgs"]),
            req(h("mambaforge"), &["pkgs"]),
            req(h(".conda"), &["pkgs"]),
            dir(h(".android/cache")),
            dir(h(".android/build-cache")),
            dir(h(".pub-cache/hosted")),
            dir(h(".gradle/wrapper/dists")),
            dir(h(".nuget/packages")),
            dir(h(".ivy2/cache")),
            dir(h(".terraform.d/plugin-cache")),
            req(h(".local/share/gem"), &["cache"]),
            req(h(".gem"), &["cache"]),
            dir(h(".m2/wrapper/dists")),
            dir(h(".local/share/xorg")),
            Allowed::new(h(".xsession-errors"), true, &[]),
            Allowed::new(h(".xsession-errors.old"), true, &[]),
            dir(h(".local/share/RecentDocuments")),
            dir(h(".local/share/zeitgeist")),
            dir(s("/tmp")),
            dir(s("/var/tmp")),
            dir(s("/var/cache")),
            dir(s("/var/log")),
            dir(s("/var/crash")),
            dir(s("/var/spool/apport")),
            dir(s("/var/spool/abrt")),
            dir(s("/var/lib/systemd/coredump")),
            dir(s("/var/lib/kdump")),
            req(s("/media"), &[".Trash-"]),
            req(s("/run/media"), &[".Trash-"]),
            req(s("/mnt"), &[".Trash-"]),
        ];

        let mut allowed = allowed;
        for f in super::targets::SHELL_HISTORY {
            if let Some(rel) = f.strip_prefix("~/") {
                allowed.push(Allowed::new(h(rel), true, &[]));
            }
        }
        for rel in BROWSER_ROOTS.iter().chain(super::browsers::OTHER_BROWSER_ROOTS) {
            allowed.push(dir(h(rel)));
        }
        for target in super::browsers::linked_profile_targets(&home) {
            allowed.push(dir(target));
        }
        for root in super::targets::LOCALE_ROOTS {
            let mut entry = Allowed::new(s(root), false, &[]);
            entry.locale = true;
            allowed.push(entry);
        }
        for rule in [super::targets::is_deep_junk_name as fn(&str) -> bool, super::targets::is_deep_backup_name] {
            let mut entry = Allowed::new(home.clone(), false, &[]);
            entry.name_rule = Some(rule);
            allowed.push(entry);
        }
        let mut pacsave = Allowed::new(PathBuf::from("/etc"), false, &[]);
        pacsave.name_rule = Some(super::targets::is_pacsave_name);
        allowed.push(pacsave);
        let escaped_home = glob::Pattern::escape(&home.to_string_lossy());
        for spec in super::custom::guard_patterns() {
            let (pattern, delete_root) = (spec.pattern, spec.delete_root);
            if pattern.starts_with('/') && !spec.deep {
                let Ok(compiled) = glob::Pattern::new(&pattern) else { continue };
                let literal: Vec<&str> = pattern.split('/').take_while(|c| !c.contains(['*', '?', '['])).collect();
                let mut entry = Allowed::new(PathBuf::from(literal.join("/")), false, &[]);
                entry.pattern = Some((compiled, delete_root));
                allowed.push(entry);
                continue;
            }
            let Some(rel) = pattern.strip_prefix("~/") else {
                continue;
            };
            if spec.deep {
                let Some(rule) = spec.rule else { continue };
                let mut entry = Allowed::new(home.join(rel), false, &[]);
                entry.deep_rule = Some(rule);
                allowed.push(entry);
                continue;
            }
            let Ok(compiled) = glob::Pattern::new(&format!("{}/{}", escaped_home, rel)) else {
                continue;
            };
            let literal: Vec<&str> = rel
                .split('/')
                .take_while(|c| !c.contains(['*', '?', '[']))
                .collect();
            let mut entry = Allowed::new(home.join(literal.join("/")), false, &[]);
            entry.pattern = Some((compiled, delete_root));
            allowed.push(entry);
        }

        Some(Guard {
            home,
            protect,
            allowed,
        })
    }

    pub fn home(&self) -> &Path {
        &self.home
    }

    fn is_sensitive(&self, p: &Path) -> bool {
        super::custom::sensitive()
            .iter()
            .any(|s| p.starts_with(self.home.join(s)))
    }

    fn locale_allows(&self, a: &Allowed, p: &Path) -> bool {
        let Ok(rest) = p.strip_prefix(&a.base) else {
            return false;
        };
        let Some(first) = rest.components().next() else {
            return false;
        };
        let name = first.as_os_str().to_string_lossy();
        super::targets::is_locale_name(&name) && super::targets::locale_language(&name) != "en"
    }

    fn locale_exception(&self, p: &Path) -> bool {
        self.allowed
            .iter()
            .any(|a| a.locale && self.locale_allows(a, p))
    }

    fn pacsave_exception(&self, p: &Path) -> bool {
        p.starts_with("/etc")
            && p.file_name()
                .map(|n| super::targets::is_pacsave_name(&n.to_string_lossy()))
                .unwrap_or(false)
    }

    fn name_allows(&self, a: &Allowed, p: &Path) -> bool {
        let Some(rule) = a.name_rule else { return false };
        let Ok(rest) = p.strip_prefix(&a.base) else { return false };
        let parts: Vec<String> = rest.components().map(|c| c.as_os_str().to_string_lossy().to_string()).collect();
        let Some((last, dirs)) = parts.split_last() else { return false };
        dirs.iter().all(|d| !d.starts_with('.') && !super::targets::DEEP_SKIP_DIRS.contains(&d.as_str())) && rule(last)
    }

    fn deep_allows(&self, a: &Allowed, p: &Path) -> bool {
        let Some(rule) = &a.deep_rule else { return false };
        let Ok(rest) = p.strip_prefix(&a.base) else { return false };
        let parts: Vec<String> = rest.components().map(|c| c.as_os_str().to_string_lossy().to_string()).collect();
        let Some((_, dirs)) = parts.split_last() else { return false };
        dirs.iter().all(|d| !d.starts_with('.') && !super::targets::DEEP_SKIP_DIRS.contains(&d.as_str()))
            && std::fs::symlink_metadata(p).map(|m| m.is_file()).unwrap_or(false)
            && rule.accepts(p, false)
    }

    fn pattern_allows(&self, a: &Allowed, p: &Path) -> bool {
        let Some((pattern, root_ok)) = &a.pattern else {
            return false;
        };
        if !p.starts_with(&a.base) {
            return false;
        }
        p.ancestors()
            .take_while(|anc| anc.starts_with(&a.base))
            .any(|anc| pattern.matches_path_with(anc, glob_opts()) && (anc != p || *root_ok))
    }

    fn is_protected(&self, p: &Path) -> bool {
        if PROTECTED.iter().any(|prot| p.starts_with(prot)) {
            return true;
        }
        p.starts_with("/var/lib")
            && !p.starts_with("/var/lib/systemd/coredump")
            && !p.starts_with("/var/lib/kdump")
    }

    pub fn allows(&self, p: &Path) -> bool {
        if !is_lexically_clean(p) || p == Path::new("/") || p == self.home {
            return false;
        }
        if self.is_sensitive(p) {
            return false;
        }
        if self.protect && self.is_protected(p) && !self.locale_exception(p) && !self.pacsave_exception(p) {
            return false;
        }
        self.allowed.iter().any(|a| {
            if a.locale {
                return self.locale_allows(a, p);
            }
            if a.pattern.is_some() {
                return self.pattern_allows(a, p);
            }
            if a.name_rule.is_some() {
                return self.name_allows(a, p);
            }
            if a.deep_rule.is_some() {
                return self.deep_allows(a, p);
            }
            if a.exact {
                return p == a.base;
            }
            if p == a.base || !p.starts_with(&a.base) {
                return false;
            }
            if a.requires.is_empty() {
                return true;
            }
            p.strip_prefix(&a.base)
                .map(|rest| {
                    rest.components().any(|c| {
                        let name = c.as_os_str().to_string_lossy();
                        a.requires.iter().any(|r| {
                            if r.ends_with('-') {
                                name.starts_with(r)
                            } else {
                                name == *r
                            }
                        })
                    })
                })
                .unwrap_or(false)
        })
    }

    pub fn resolve_root(&self, p: &Path, delete_root: bool) -> Option<PathBuf> {
        let meta = std::fs::symlink_metadata(p).ok()?;
        let resolved = if meta.file_type().is_symlink() && !delete_root {
            std::fs::canonicalize(p).ok()?
        } else {
            let parent = std::fs::canonicalize(p.parent()?).ok()?;
            parent.join(p.file_name()?)
        };
        let permitted = if delete_root {
            self.allows(&resolved)
        } else {
            self.allows(&resolved) || self.allows_root_dir(&resolved)
        };
        if !permitted {
            return None;
        }
        Some(resolved)
    }

    fn allows_root_dir(&self, p: &Path) -> bool {
        if self.is_sensitive(p) {
            return false;
        }
        let pattern_root = self.allowed.iter().any(|a| {
            matches!(&a.pattern, Some((pattern, _)) if p.starts_with(&a.base) && pattern.matches_path_with(p, glob_opts()))
        });
        let plain_root = self.allowed.iter().any(|a| {
            !a.exact
                && !a.locale
                && a.pattern.is_none()
                && a.name_rule.is_none()
                && a.requires.is_empty()
                && p == a.base
        });
        let locale_root = self.allowed.iter().any(|a| a.locale && p == a.base);
        let deep_root = self.allowed.iter().any(|a| a.name_rule.is_some() && p == a.base);
        (pattern_root || plain_root || locale_root || deep_root)
            && (locale_root || !(self.protect && self.is_protected(p)))
    }
}

#[cfg(test)]
mod tests {
    use super::Guard;
    use std::path::{Path, PathBuf};

    fn guard() -> (Guard, PathBuf) {
        let g = Guard::new(true).expect("home");
        let home = g.home().to_path_buf();
        (g, home)
    }

    #[test]
    fn refuses_root_home_and_relative_paths() {
        let (g, home) = guard();
        assert!(!g.allows(Path::new("/")));
        assert!(!g.allows(&home));
        assert!(!g.allows(Path::new("relative/path")));
        assert!(!g.allows(&home.join(".cache/../.ssh/id_rsa")));
    }

    #[test]
    fn protects_sensitive_home_folders() {
        let (g, home) = guard();
        for rel in [".ssh/id_rsa", ".gnupg/pubring.kbx", ".password-store/a.gpg", ".local/share/keyrings/login.keyring", ".hans-cleaner/backup/x"] {
            assert!(!g.allows(&home.join(rel)), "{} must be protected", rel);
        }
    }

    #[test]
    fn protects_system_folders() {
        let (g, _) = guard();
        for p in ["/etc/passwd", "/usr/bin/ls", "/boot/vmlinuz", "/var/lib/dpkg/status", "/bin/sh"] {
            assert!(!g.allows(Path::new(p)), "{} must be protected", p);
        }
    }

    #[test]
    fn allows_known_cache_locations() {
        let (g, home) = guard();
        assert!(g.allows(&home.join(".cache/some/file")));
        assert!(g.allows(&home.join(".local/share/Trash/files/a")));
        assert!(g.allows(Path::new("/var/cache/apt/archives/a.deb")));
        assert!(g.allows(Path::new("/var/lib/systemd/coredump/core.1")));
        assert!(!g.allows(&home.join(".cache")));
    }

    #[test]
    fn config_folder_needs_a_cache_component() {
        let (g, home) = guard();
        assert!(g.allows(&home.join(".config/Code/Cache/data_0")));
        assert!(!g.allows(&home.join(".config/Code/User/settings.json")));
    }

    #[test]
    fn exact_entries_do_not_cover_children() {
        let (g, home) = guard();
        assert!(g.allows(&home.join(".bash_history")));
        assert!(!g.allows(&home.join(".bash_history/x")));
    }

    #[test]
    fn locale_exception_keeps_english_and_other_files() {
        let (g, _) = guard();
        assert!(g.allows(Path::new("/usr/share/locale/de/LC_MESSAGES/a.mo")));
        assert!(!g.allows(Path::new("/usr/share/locale/en/LC_MESSAGES/a.mo")));
        assert!(!g.allows(Path::new("/usr/share/man/man1/ls.1.gz")));
        assert!(!g.allows(Path::new("/usr/share/locale/locale.alias")));
    }

    #[test]
    fn deep_rules_skip_hidden_folders() {
        let (g, home) = guard();
        assert!(g.allows(&home.join("Pictures/Thumbs.db")));
        assert!(!g.allows(&home.join(".hidden/Thumbs.db")));
        assert!(!g.allows(&home.join("node_modules/pkg/.DS_Store")));
        assert!(!g.allows(&home.join("Documents/report.pdf")));
    }
}
