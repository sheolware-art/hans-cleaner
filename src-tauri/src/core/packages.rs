use serde::Serialize;
use std::path::{Path, PathBuf};

#[derive(Serialize, Clone, Debug)]
pub struct Package {
    pub name: String,
    pub title: String,
    pub version: String,
    pub size: u64,
    pub kind: String,
    pub explicit: bool,
    pub description: String,
    pub needed_by: Vec<String>,
    pub protected: bool,
    pub user: bool,
}

#[derive(Serialize, Clone, Debug)]
pub struct RemovalPlan {
    pub targets: Vec<String>,
    pub blocked: Option<String>,
    pub needs_root: bool,
}

const PROTECTED: &[&str] = &[
    "base", "base-devel", "filesystem", "glibc", "libc6", "libc-bin", "systemd", "systemd-sysvcompat", "systemd-libs", "udev",
    "pacman", "apt", "dpkg", "rpm", "dnf", "dnf5", "zypper", "libzypp", "bash", "dash", "coreutils", "util-linux", "sudo",
    "doas", "shadow", "pam", "linux-firmware", "grub", "grub2", "grub-common", "systemd-boot", "efibootmgr", "mkinitcpio",
    "dracut", "initramfs-tools", "kmod", "dbus", "dbus-broker", "polkit", "networkmanager", "network-manager", "sddm", "gdm",
    "gdm3", "lightdm", "xorg-server", "xserver-xorg-core", "mesa", "plasma-workspace", "gnome-shell", "kwin", "pipewire",
    "wireplumber", "hans-cleaner", "flatpak", "snapd", "cachyos-keyring", "archlinux-keyring", "ubuntu-keyring",
    "debian-archive-keyring", "fedora-release", "openSUSE-release", "sed", "grep", "gawk", "tar", "gzip", "xz", "zstd",
    "openssl", "ca-certificates", "iproute2", "procps-ng", "procps", "findutils", "diffutils", "which", "less", "e2fsprogs",
    "btrfs-progs", "xfsprogs", "dosfstools", "cryptsetup", "lvm2", "device-mapper", "plymouth", "nvidia-utils",
];

pub fn is_protected(name: &str) -> bool {
    PROTECTED.contains(&name)
        || name == "linux"
        || (name.starts_with("linux-") && !name.ends_with("-docs") && !name.starts_with("linux-tools") && !name.starts_with("linux-api"))
        || name.starts_with("linux-image")
        || name.starts_with("kernel")
}

pub fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 200
        && !name.starts_with('-')
        && name.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '@' | '.' | '_' | '+' | ':' | '-'))
}

fn output(program: &str, args: &[&str], secs: u64) -> Option<String> {
    super::which(program)?;
    let out = super::run(super::command(program).args(args), Some(secs), None).ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).to_string())
}

pub fn parse_size(text: &str) -> u64 {
    let t = text.trim().replace(',', ".");
    let (num, unit): (String, String) = (
        t.chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect(),
        t.chars().skip_while(|c| c.is_ascii_digit() || *c == '.' || c.is_whitespace()).collect(),
    );
    let n: f64 = num.parse().unwrap_or(0.0);
    let mult = match unit.trim().to_lowercase().as_str() {
        "kib" | "kb" | "k" => 1024.0,
        "mib" | "mb" | "m" => 1024.0 * 1024.0,
        "gib" | "gb" | "g" => 1024.0 * 1024.0 * 1024.0,
        "tib" | "tb" | "t" => 1024.0_f64.powi(4),
        _ => 1.0,
    };
    (n * mult) as u64
}

pub fn parse_pacman(text: &str) -> Vec<Package> {
    let mut out = Vec::new();
    for block in text.split("\n\n") {
        let mut fields: Vec<(String, String)> = Vec::new();
        for line in block.lines() {
            if line.starts_with(' ') {
                if let Some(last) = fields.last_mut() {
                    last.1.push(' ');
                    last.1.push_str(line.trim());
                }
                continue;
            }
            if let Some((k, v)) = line.split_once(" : ") {
                fields.push((k.trim().to_string(), v.trim().to_string()));
            }
        }
        let get = |k: &str| fields.iter().find(|(f, _)| f == k).map(|(_, v)| v.clone()).unwrap_or_default();
        let name = get("Name");
        if name.is_empty() {
            continue;
        }
        let needed: Vec<String> = get("Required By").split_whitespace().filter(|v| *v != "None").map(String::from).collect();
        out.push(Package {
            title: name.clone(),
            protected: is_protected(&name),
            name,
            version: get("Version"),
            size: parse_size(&get("Installed Size")),
            kind: "pacman".to_string(),
            explicit: get("Install Reason").starts_with("Explicitly"),
            description: get("Description"),
            needed_by: needed,
            user: false,
        });
    }
    out
}

pub fn parse_dpkg(text: &str, manual: &std::collections::HashSet<String>) -> Vec<Package> {
    text.lines()
        .filter_map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            if f.len() < 7 || !f[3].starts_with("ii") {
                return None;
            }
            let name = f[0].split(':').next().unwrap_or(f[0]).to_string();
            let protected = is_protected(&name) || f[5] == "yes" || f[4] == "required";
            Some(Package {
                title: name.clone(),
                explicit: manual.contains(&name) || manual.contains(f[0]),
                name,
                version: f[1].to_string(),
                size: f[2].parse::<u64>().unwrap_or(0) * 1024,
                kind: "apt".to_string(),
                description: f[6].to_string(),
                needed_by: Vec::new(),
                protected,
                user: false,
            })
        })
        .collect()
}

pub fn parse_rpm(text: &str, kind: &str, user_installed: &std::collections::HashSet<String>) -> Vec<Package> {
    text.lines()
        .filter_map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            if f.len() < 4 || f[0] == "gpg-pubkey" {
                return None;
            }
            Some(Package {
                title: f[0].to_string(),
                name: f[0].to_string(),
                version: f[1].to_string(),
                size: f[2].parse().unwrap_or(0),
                kind: kind.to_string(),
                explicit: user_installed.is_empty() || user_installed.contains(f[0]),
                description: f[3].to_string(),
                needed_by: Vec::new(),
                protected: is_protected(f[0]),
                user: false,
            })
        })
        .collect()
}

pub fn parse_flatpak(text: &str) -> Vec<Package> {
    text.lines()
        .filter_map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            if f.len() < 5 || f[0].is_empty() {
                return None;
            }
            Some(Package {
                name: f[0].to_string(),
                title: if f[1].is_empty() { f[0].to_string() } else { f[1].to_string() },
                version: f[2].to_string(),
                size: parse_size(f[3]),
                kind: "flatpak".to_string(),
                explicit: true,
                description: String::new(),
                needed_by: Vec::new(),
                protected: false,
                user: f[4].trim() == "user",
            })
        })
        .collect()
}

fn snap_size(name: &str, rev: &str) -> u64 {
    std::fs::metadata(format!("/var/lib/snapd/snaps/{}_{}.snap", name, rev)).map(|m| m.len()).unwrap_or(0)
}

pub fn parse_snap(text: &str) -> Vec<Package> {
    text.lines()
        .skip(1)
        .filter_map(|l| {
            let f: Vec<&str> = l.split_whitespace().collect();
            if f.len() < 3 {
                return None;
            }
            let base = l.contains(" base") || l.contains("core") || f[0] == "snapd" || f[0].starts_with("core") || f[0].starts_with("bare");
            Some(Package {
                name: f[0].to_string(),
                title: f[0].to_string(),
                version: f[1].to_string(),
                size: snap_size(f[0], f[2]),
                kind: "snap".to_string(),
                explicit: !base,
                description: String::new(),
                needed_by: Vec::new(),
                protected: base,
                user: false,
            })
        })
        .collect()
}

pub fn list() -> Vec<Package> {
    let mut out = Vec::new();
    if let Some(text) = output("pacman", &["-Qi"], 60) {
        out.extend(parse_pacman(&text));
    } else if let Some(text) = output(
        "dpkg-query",
        &["-W", "-f", "${Package}\t${Version}\t${Installed-Size}\t${db:Status-Abbrev}\t${Priority}\t${Essential}\t${binary:Summary}\n"],
        60,
    ) {
        let manual: std::collections::HashSet<String> =
            output("apt-mark", &["showmanual"], 30).unwrap_or_default().lines().map(|l| l.trim().to_string()).collect();
        out.extend(parse_dpkg(&text, &manual));
    } else if let Some(text) = output("rpm", &["-qa", "--qf", "%{NAME}\t%{VERSION}-%{RELEASE}\t%{SIZE}\t%{SUMMARY}\n"], 60) {
        let kind = if super::which("zypper").is_some() { "zypper" } else { "dnf" };
        let user: std::collections::HashSet<String> = if kind == "dnf" {
            output("dnf", &["repoquery", "--userinstalled", "--qf", "%{name}\n", "-C"], 30)
                .unwrap_or_default()
                .lines()
                .map(|l| l.trim().to_string())
                .collect()
        } else {
            std::collections::HashSet::new()
        };
        out.extend(parse_rpm(&text, kind, &user));
    }
    if let Some(text) = output("flatpak", &["list", "--app", "--columns=application,name,version,size,installation"], 30) {
        out.extend(parse_flatpak(&text));
    }
    if let Some(text) = output("snap", &["list"], 30) {
        out.extend(parse_snap(&text));
    }
    out.sort_by_key(|p| std::cmp::Reverse(p.size));
    out
}

fn valid_kind(kind: &str) -> bool {
    matches!(kind, "pacman" | "apt" | "dnf" | "zypper" | "flatpak" | "snap")
}

pub fn plan(kind: &str, name: &str, user: bool) -> Result<RemovalPlan, String> {
    if !valid_kind(kind) || !valid_name(name) {
        return Err("invalid".to_string());
    }
    let needs_root = !(kind == "flatpak" && user);
    if is_protected(name) && kind != "flatpak" {
        return Ok(RemovalPlan { targets: vec![name.to_string()], blocked: Some(name.to_string()), needs_root });
    }
    let targets: Vec<String> = match kind {
        "pacman" => {
            super::which("pacman").ok_or("pacman not found")?;
            let out = super::run(super::command("pacman").args(["-Rs", "--print", "--print-format", "%n", "--", name]), Some(60), None)
                .map_err(|e| e.to_string())?;
            if !out.status.success() {
                let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
                return Err(if err.is_empty() { "failed".to_string() } else { err.chars().take(600).collect() });
            }
            String::from_utf8_lossy(&out.stdout).lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect()
        }
        "apt" => {
            let text = output("apt-get", &["-s", "remove", "--auto-remove", "--", name], 60).ok_or("apt-get failed")?;
            text.lines().filter_map(|l| l.strip_prefix("Remv ")).filter_map(|l| l.split_whitespace().next()).map(String::from).collect()
        }
        "zypper" => {
            let text = output("zypper", &["--non-interactive", "rm", "--dry-run", "--", name], 60).unwrap_or_default();
            let mut list = Vec::new();
            let mut on = false;
            for l in text.lines() {
                if l.contains("going to be REMOVED") {
                    on = true;
                    continue;
                }
                if on {
                    if l.trim().is_empty() {
                        break;
                    }
                    list.extend(l.split_whitespace().map(String::from));
                }
            }
            if list.is_empty() { vec![name.to_string()] } else { list }
        }
        _ => vec![name.to_string()],
    };
    let blocked = targets.iter().find(|t| is_protected(t)).cloned();
    Ok(RemovalPlan { targets, blocked, needs_root })
}

pub fn remove(kind: &str, name: &str, user: bool) -> Result<(), String> {
    let p = plan(kind, name, user)?;
    if let Some(b) = p.blocked {
        return Err(format!("protected:{}", b));
    }
    if p.needs_root && !super::is_root() {
        return Err("not-elevated".to_string());
    }
    let (program, args): (&str, Vec<&str>) = match kind {
        "pacman" => ("pacman", vec!["-Rns", "--noconfirm", "--"]),
        "apt" => ("apt-get", vec!["remove", "--auto-remove", "-y", "--"]),
        "dnf" => ("dnf", vec!["remove", "-y", "--"]),
        "zypper" => ("zypper", vec!["--non-interactive", "rm", "--"]),
        "flatpak" if user => ("flatpak", vec!["uninstall", "--user", "-y", "--noninteractive", "--"]),
        "flatpak" => ("flatpak", vec!["uninstall", "--system", "-y", "--noninteractive", "--"]),
        "snap" => ("snap", vec!["remove", "--"]),
        _ => return Err("invalid".to_string()),
    };
    super::which(program).ok_or_else(|| format!("{} not found", program))?;
    let out = super::run(super::command(program).args(&args).arg(name), Some(900), None).map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(())
    } else {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        let err = if err.is_empty() { String::from_utf8_lossy(&out.stdout).trim().to_string() } else { err };
        Err(if err.is_empty() { "failed".to_string() } else { err.chars().take(600).collect() })
    }
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Repo {
    pub id: String,
    pub kind: String,
    pub name: String,
    pub url: String,
    pub file: String,
    pub enabled: bool,
    pub locked: bool,
}

const ESSENTIAL_REPOS: &[&str] = &["pacman:core", "pacman:extra"];

const REPO_BACKUP: &str = "/var/backups/hans-repos";

fn rel(root: &Path, path: &Path) -> String {
    format!("/{}", path.strip_prefix(root).unwrap_or(path).to_string_lossy().trim_start_matches('/'))
}

fn files_in(dir: &Path, ext: &str) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut v: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().map(|x| x == ext).unwrap_or(false) && p.is_file())
        .collect();
    v.sort();
    v
}

fn apt_line(line: &str) -> Option<(bool, String, String)> {
    let t = line.trim();
    let (enabled, body) = match t.strip_prefix('#') {
        Some(rest) => (false, rest.trim()),
        None => (true, t),
    };
    let mut it = body.split_whitespace();
    let kind = it.next()?;
    if kind != "deb" && kind != "deb-src" {
        return None;
    }
    let rest: Vec<&str> = it.filter(|w| !w.starts_with('[')).collect();
    let url = rest.iter().find(|w| w.contains("://") || w.starts_with("cdrom:") || w.starts_with("file:"))?.to_string();
    Some((enabled, body.to_string(), url))
}

fn apt_repos(root: &Path) -> Vec<Repo> {
    let mut out = Vec::new();
    let mut files = vec![root.join("etc/apt/sources.list")];
    files.extend(files_in(&root.join("etc/apt/sources.list.d"), "list"));
    for f in files {
        let text = std::fs::read_to_string(&f).unwrap_or_default();
        for (i, line) in text.lines().enumerate() {
            if let Some((enabled, body, url)) = apt_line(line) {
                out.push(Repo { id: format!("apt:{}:{}", rel(root, &f), i), kind: "apt".to_string(), name: body, url, file: rel(root, &f), enabled, locked: false });
            }
        }
    }
    for f in files_in(&root.join("etc/apt/sources.list.d"), "sources") {
        let text = std::fs::read_to_string(&f).unwrap_or_default();
        for (i, stanza) in text.split("\n\n").enumerate() {
            let get = |k: &str| stanza.lines().find_map(|l| l.strip_prefix(&format!("{}:", k))).map(|v| v.trim().to_string());
            let Some(uris) = get("URIs") else { continue };
            let enabled = get("Enabled").map(|v| !v.eq_ignore_ascii_case("no")).unwrap_or(true);
            let name = format!("{} {} {}", get("Types").unwrap_or_default(), get("Suites").unwrap_or_default(), get("Components").unwrap_or_default());
            out.push(Repo { id: format!("deb822:{}:{}", rel(root, &f), i), kind: "apt".to_string(), name: name.trim().to_string(), url: uris, file: rel(root, &f), enabled, locked: false });
        }
    }
    out
}

fn pacman_header(line: &str) -> Option<(bool, String)> {
    let t = line.trim();
    let (enabled, body) = match t.strip_prefix('#') {
        Some(r) if r.starts_with('[') => (false, r),
        Some(_) => return None,
        None => (true, t),
    };
    let name = body.strip_prefix('[')?.strip_suffix(']')?;
    if name == "options" || name.is_empty() || name.contains(' ') {
        return None;
    }
    Some((enabled, name.to_string()))
}

fn pacman_repos(root: &Path) -> Vec<Repo> {
    let f = root.join("etc/pacman.conf");
    let text = std::fs::read_to_string(&f).unwrap_or_default();
    let lines: Vec<&str> = text.lines().collect();
    let mut out = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let Some((enabled, name)) = pacman_header(line) else { continue };
        let url = lines[i + 1..]
            .iter()
            .take_while(|l| pacman_header(l).is_none() && !l.trim().is_empty())
            .find_map(|l| {
                let t = l.trim().trim_start_matches('#').trim();
                t.strip_prefix("Server").or_else(|| t.strip_prefix("Include")).map(|v| v.trim_start_matches([' ', '=']).trim().to_string())
            })
            .unwrap_or_default();
        if !enabled && url.contains("/home/custompkgs") {
            continue;
        }
        out.push(Repo { id: format!("pacman:{}", name), kind: "pacman".to_string(), name, url, file: rel(root, &f), enabled, locked: false });
    }
    out
}

fn ini_repos(root: &Path, dir: &str, kind: &str) -> Vec<Repo> {
    let mut out = Vec::new();
    for f in files_in(&root.join(dir), "repo") {
        let text = std::fs::read_to_string(&f).unwrap_or_default();
        let mut section: Option<(String, String, String, bool)> = None;
        let flush = |s: &mut Option<(String, String, String, bool)>, out: &mut Vec<Repo>| {
            if let Some((id, name, url, enabled)) = s.take() {
                out.push(Repo { id: format!("{}:{}:{}", kind, rel(root, &f), id), kind: kind.to_string(), name: if name.is_empty() { id } else { name }, url, file: rel(root, &f), enabled, locked: false });
            }
        };
        for line in text.lines() {
            let t = line.trim();
            if let Some(id) = t.strip_prefix('[').and_then(|r| r.strip_suffix(']')) {
                flush(&mut section, &mut out);
                section = Some((id.to_string(), String::new(), String::new(), true));
                continue;
            }
            let Some(s) = section.as_mut() else { continue };
            if let Some((k, v)) = t.split_once('=') {
                let (k, v) = (k.trim(), v.trim());
                match k {
                    "name" => s.1 = v.to_string(),
                    "baseurl" | "metalink" | "mirrorlist" if s.2.is_empty() => s.2 = v.to_string(),
                    "enabled" => s.3 = v != "0",
                    _ => {}
                }
            }
        }
        flush(&mut section, &mut out);
    }
    out
}

pub fn repos_in(root: &Path) -> Vec<Repo> {
    let mut out = apt_repos(root);
    out.extend(pacman_repos(root));
    out.extend(ini_repos(root, "etc/yum.repos.d", "dnf"));
    out.extend(ini_repos(root, "etc/zypp/repos.d", "zypper"));
    for r in &mut out {
        r.locked = r.enabled && ESSENTIAL_REPOS.contains(&r.id.as_str());
    }
    out
}

pub fn repos() -> Vec<Repo> {
    repos_in(Path::new("/"))
}

fn toggle_hash(line: &str, enabled: bool) -> String {
    let indent: String = line.chars().take_while(|c| c.is_whitespace()).collect();
    let body = line.trim_start();
    if enabled {
        format!("{}{}", indent, body.trim_start_matches('#').trim_start())
    } else if body.starts_with('#') {
        line.to_string()
    } else {
        format!("{}#{}", indent, body)
    }
}

fn edit_repo(root: &Path, repo: &Repo, enabled: bool) -> Result<(String, PathBuf), String> {
    let path = root.join(repo.file.trim_start_matches('/'));
    let text = std::fs::read_to_string(&path).map_err(|e| super::error_code(&e).to_string())?;
    let mut lines: Vec<String> = text.lines().map(String::from).collect();
    let parts: Vec<&str> = repo.id.splitn(3, ':').collect();
    match repo.kind.as_str() {
        "apt" if parts[0] == "apt" => {
            let i: usize = parts.get(2).and_then(|v| v.rsplit(':').next()).and_then(|v| v.parse().ok()).ok_or("invalid")?;
            let line = lines.get(i).ok_or("changed")?;
            if apt_line(line).is_none() {
                return Err("changed".to_string());
            }
            lines[i] = toggle_hash(line, enabled);
        }
        "apt" => {
            let idx: usize = repo.id.rsplit(':').next().and_then(|v| v.parse().ok()).ok_or("invalid")?;
            let mut stanzas: Vec<String> = text.split("\n\n").map(String::from).collect();
            let stanza = stanzas.get(idx).ok_or("changed")?;
            let mut out: Vec<String> = stanza.lines().filter(|l| !l.starts_with("Enabled:")).map(String::from).collect();
            if !enabled {
                out.push("Enabled: no".to_string());
            }
            stanzas[idx] = out.join("\n");
            let mut joined = stanzas.join("\n\n");
            if !joined.ends_with('\n') {
                joined.push('\n');
            }
            return Ok((joined, path));
        }
        "pacman" => {
            let start = lines
                .iter()
                .position(|l| pacman_header(l).map(|(_, n)| n == repo.name).unwrap_or(false))
                .ok_or("changed")?;
            let mut i = start;
            loop {
                lines[i] = toggle_hash(&lines[i], enabled);
                i += 1;
                if i >= lines.len() || lines[i].trim().is_empty() || pacman_header(&lines[i]).is_some() {
                    break;
                }
                let t = lines[i].trim().trim_start_matches('#').trim();
                if !(t.starts_with("Include") || t.starts_with("Server") || t.starts_with("SigLevel") || t.starts_with("Usage")) {
                    break;
                }
            }
        }
        "dnf" | "zypper" => {
            let section = repo.id.splitn(3, ':').nth(2).map(String::from).ok_or("invalid")?;
            let start = lines.iter().position(|l| l.trim() == format!("[{}]", section)).ok_or("changed")?;
            let end = lines[start + 1..].iter().position(|l| l.trim().starts_with('[')).map(|p| start + 1 + p).unwrap_or(lines.len());
            let value = if enabled { "enabled=1" } else { "enabled=0" };
            match (start + 1..end).find(|&j| lines[j].trim().split('=').next().map(|k| k.trim() == "enabled").unwrap_or(false)) {
                Some(j) => lines[j] = value.to_string(),
                None => lines.insert(start + 1, value.to_string()),
            }
        }
        _ => return Err("invalid".to_string()),
    }
    let mut joined = lines.join("\n");
    joined.push('\n');
    Ok((joined, path))
}

pub fn set_repo_in(root: &Path, backup_root: &Path, id: &str, enabled: bool) -> Result<(), String> {
    let repo = repos_in(root).into_iter().find(|r| r.id == id).ok_or("missing")?;
    if repo.enabled == enabled {
        return Ok(());
    }
    if repo.locked && !enabled {
        return Err("protected".to_string());
    }
    let (text, path) = edit_repo(root, &repo, enabled)?;
    let meta = std::fs::metadata(&path).map_err(|e| super::error_code(&e).to_string())?;
    std::fs::create_dir_all(backup_root).map_err(|e| super::error_code(&e).to_string())?;
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
    let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let mut target = backup_root.join(format!("{}.{}", name, stamp));
    let mut n = 1;
    while target.exists() {
        target = backup_root.join(format!("{}.{}-{}", name, stamp, n));
        n += 1;
    }
    std::fs::copy(&path, &target).map_err(|e| super::error_code(&e).to_string())?;
    super::prune_file_backups(backup_root, &name, super::KEEP_FILE_BACKUPS);
    let tmp = path.with_file_name(format!(".{}.hans-tmp", name));
    std::fs::write(&tmp, text).map_err(|e| super::error_code(&e).to_string())?;
    let _ = std::fs::set_permissions(&tmp, meta.permissions());
    std::fs::rename(&tmp, &path).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        super::error_code(&e).to_string()
    })
}

pub fn set_repo(id: &str, enabled: bool) -> Result<(), String> {
    if !super::is_root() {
        return Err("not-elevated".to_string());
    }
    set_repo_in(Path::new("/"), Path::new(REPO_BACKUP), id, enabled)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_and_names() {
        assert_eq!(parse_size("1.50 MiB"), 1572864);
        assert_eq!(parse_size("2,0 GB"), 2147483648);
        assert_eq!(parse_size("512 B"), 512);
        assert!(valid_name("lib32-mesa"));
        assert!(valid_name("org.gimp.GIMP"));
        assert!(!valid_name("--cascade"));
        assert!(!valid_name("a b"));
        assert!(is_protected("linux-zen"));
        assert!(is_protected("glibc"));
        assert!(!is_protected("linux-tools"));
        assert!(!is_protected("firefox"));
    }

    #[test]
    fn pacman_info_is_read() {
        let text = "Name            : firefox\nVersion         : 130.0-1\nDescription     : Browser\nRequired By     : None\nInstalled Size  : 240.50 MiB\nInstall Reason  : Explicitly installed\n\nName            : libfoo\nVersion         : 1.0\nDescription     : Lib\nRequired By     : bar  baz\n                  qux\nInstalled Size  : 10.00 KiB\nInstall Reason  : Installed as a dependency for another package\n";
        let list = parse_pacman(text);
        assert_eq!(list.len(), 2);
        assert!(list[0].explicit && list[0].needed_by.is_empty());
        assert_eq!(list[0].size, (240.5 * 1024.0 * 1024.0) as u64);
        assert!(!list[1].explicit);
        assert_eq!(list[1].needed_by, vec!["bar", "baz", "qux"]);
    }

    #[test]
    fn other_package_formats_are_read() {
        let manual: std::collections::HashSet<String> = ["vim".to_string()].into_iter().collect();
        let d = parse_dpkg("vim\t2:9.0\t3000\tii \toptional\tno\tVi IMproved\nlibc6:amd64\t2.36\t12000\tii \trequired\tyes\tGNU C\nold\t1\t1\trc \toptional\tno\tx\n", &manual);
        assert_eq!(d.len(), 2);
        assert!(d[0].explicit && !d[0].protected && d[0].size == 3000 * 1024);
        assert!(d[1].protected && d[1].name == "libc6");
        let f = parse_flatpak("org.gimp.GIMP\tGIMP\t2.10\t1.2 GB\tsystem\ncom.app.X\tX\t1\t10 MB\tuser\n");
        assert_eq!(f.len(), 2);
        assert!(f[1].user && !f[0].user);
        let s = parse_snap("Name Version Rev Tracking Publisher Notes\ncore22 2024 1033 latest/stable canonical base\nvlc 3.0 3777 latest/stable videolan -\n");
        assert!(s[0].protected && !s[1].protected);
    }

    #[test]
    fn protected_packages_are_blocked_before_any_command() {
        let p = plan("pacman", "glibc", false).unwrap();
        assert_eq!(p.blocked.as_deref(), Some("glibc"));
        assert_eq!(plan("pacman", "--help", false).unwrap_err(), "invalid");
        assert_eq!(plan("brew", "x", false).unwrap_err(), "invalid");
        assert!(remove("pacman", "linux", false).unwrap_err().starts_with("protected"));
    }

    #[test]
    fn apt_and_pacman_lines() {
        assert_eq!(apt_line("deb http://deb.debian.org/debian bookworm main").map(|r| r.0), Some(true));
        assert_eq!(apt_line("# deb [arch=amd64] https://x.org/y stable main").map(|r| (r.0, r.2)), Some((false, "https://x.org/y".to_string())));
        assert!(apt_line("# a plain comment").is_none());
        assert_eq!(pacman_header("#[multilib]"), Some((false, "multilib".to_string())));
        assert_eq!(pacman_header("[options]"), None);
        assert_eq!(toggle_hash("#Include = x", true), "Include = x");
        assert_eq!(toggle_hash("Include = x", false), "#Include = x");
    }
}

#[cfg(test)]
mod real {
    #[test]
    #[ignore]
    fn real_lists_are_read_only() {
        let pk = super::list();
        let explicit: Vec<&super::Package> = pk.iter().filter(|p| p.explicit && !p.protected && p.kind == "pacman" && p.needed_by.is_empty()).collect();
        println!("packages {} explicit-leaf {} flatpak {}", pk.len(), explicit.len(), pk.iter().filter(|p| p.kind == "flatpak").count());
        if let Some(p) = explicit.first() {
            println!("plan {} -> {:?}", p.name, super::plan(&p.kind, &p.name, false));
        }
        println!("plan glibc -> {:?}", super::plan("pacman", "glibc", false));
        let repos = super::repos();
        println!("repos {:?}", repos.iter().map(|r| (r.name.clone(), r.enabled)).collect::<Vec<_>>());
        let sys = super::super::startup::services(false).unwrap_or_default();
        let usr = super::super::startup::services(true).unwrap_or_default();
        println!("services system {} user {} running {}", sys.len(), usr.len(), sys.iter().filter(|s| s.active == "active").count());
        let st = super::super::startup::list();
        println!("startup {:?}", st.iter().map(|e| (e.name.clone(), e.enabled, e.system)).collect::<Vec<_>>());
        let o = super::super::sysinfo::overview();
        println!("overview {} | {} | {} | {} cores | gpu {:?} | pk {:?} | disks {}", o.os, o.kernel, o.cpu_model, o.cpu_cores, o.gpu, o.packages, o.disks.len());
    }
}
