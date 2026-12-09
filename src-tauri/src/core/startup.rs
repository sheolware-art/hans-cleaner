use serde::Serialize;
use std::path::{Path, PathBuf};

#[derive(Serialize, Clone, Debug)]
pub struct StartupEntry {
    pub id: String,
    pub name: String,
    pub comment: String,
    pub exec: String,
    pub icon: String,
    pub enabled: bool,
    pub system: bool,
    pub custom: bool,
}

const SYSTEM_AUTOSTART: &str = "/etc/xdg/autostart";

fn user_autostart() -> Option<PathBuf> {
    let config = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| super::home_dir().map(|h| h.join(".config")))?;
    Some(config.join("autostart"))
}

fn valid_id(id: &str) -> bool {
    id.ends_with(".desktop")
        && id.len() <= 200
        && !id.starts_with('.')
        && id.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | '+' | '@'))
}

fn entry_value(text: &str, key: &str) -> Option<String> {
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
        if let Some((k, v)) = line.split_once('=') {
            if k.trim() == key {
                return Some(v.trim().to_string());
            }
        }
    }
    None
}

fn localized(text: &str, key: &str) -> Option<String> {
    let lang = std::env::var("LANG").unwrap_or_default();
    let code = lang.split(['.', '@']).next().unwrap_or("");
    let short = code.split('_').next().unwrap_or("");
    [code, short]
        .iter()
        .filter(|c| !c.is_empty())
        .find_map(|c| entry_value(text, &format!("{}[{}]", key, c)))
        .or_else(|| entry_value(text, key))
}

fn is_enabled(text: &str) -> bool {
    let off = |k: &str| entry_value(text, k).map(|v| v.eq_ignore_ascii_case("true")).unwrap_or(false);
    !off("Hidden") && entry_value(text, "X-GNOME-Autostart-enabled").map(|v| !v.eq_ignore_ascii_case("false")).unwrap_or(true)
}

fn parse(id: &str, text: &str, system: bool, custom: bool) -> StartupEntry {
    StartupEntry {
        id: id.to_string(),
        name: localized(text, "Name").unwrap_or_else(|| id.trim_end_matches(".desktop").to_string()),
        comment: localized(text, "Comment").unwrap_or_default(),
        exec: entry_value(text, "Exec").unwrap_or_default(),
        icon: entry_value(text, "Icon").unwrap_or_default(),
        enabled: is_enabled(text),
        system,
        custom,
    }
}

fn desktop_files(dir: &Path) -> Vec<(String, String)> {
    let Ok(entries) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut out: Vec<(String, String)> = entries
        .flatten()
        .filter_map(|e| {
            let id = e.file_name().to_string_lossy().to_string();
            if !valid_id(&id) || !e.file_type().map(|t| t.is_file() || t.is_symlink()).unwrap_or(false) {
                return None;
            }
            let meta = std::fs::metadata(e.path()).ok()?;
            if meta.len() > 256 * 1024 {
                return None;
            }
            Some((id, std::fs::read_to_string(e.path()).ok()?))
        })
        .collect();
    out.sort();
    out
}

pub fn list_in(system_dir: &Path, user_dir: &Path) -> Vec<StartupEntry> {
    let user = desktop_files(user_dir);
    let system = desktop_files(system_dir);
    let mut out = Vec::new();
    for (id, text) in &system {
        let mut e = parse(id, text, true, false);
        if let Some((_, utext)) = user.iter().find(|(uid, _)| uid == id) {
            e.enabled = is_enabled(utext);
        }
        out.push(e);
    }
    for (id, text) in &user {
        if system.iter().any(|(sid, _)| sid == id) {
            continue;
        }
        out.push(parse(id, text, false, true));
    }
    out.sort_by_key(|a| a.name.to_lowercase());
    out
}

pub fn list() -> Vec<StartupEntry> {
    let Some(user) = user_autostart() else { return Vec::new() };
    list_in(Path::new(SYSTEM_AUTOSTART), &user)
}

fn set_key(text: &str, key: &str, value: &str) -> String {
    let mut out = Vec::new();
    let mut in_entry = false;
    let mut done = false;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') {
            if in_entry && !done {
                out.push(format!("{}={}", key, value));
                done = true;
            }
            in_entry = trimmed == "[Desktop Entry]";
            out.push(line.to_string());
            continue;
        }
        if in_entry {
            if let Some((k, _)) = trimmed.split_once('=') {
                if k.trim() == key {
                    if !done {
                        out.push(format!("{}={}", key, value));
                        done = true;
                    }
                    continue;
                }
            }
        }
        out.push(line.to_string());
    }
    if in_entry && !done {
        out.push(format!("{}={}", key, value));
    }
    let mut s = out.join("\n");
    s.push('\n');
    s
}

fn write_file(path: &Path, text: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| super::error_code(&e).to_string())?;
    }
    if std::fs::symlink_metadata(path).map(|m| m.file_type().is_symlink()).unwrap_or(false) {
        std::fs::remove_file(path).map_err(|e| super::error_code(&e).to_string())?;
    }
    let tmp = path.with_extension("desktop.hans-tmp");
    std::fs::write(&tmp, text).map_err(|e| super::error_code(&e).to_string())?;
    std::fs::rename(&tmp, path).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        super::error_code(&e).to_string()
    })
}

pub fn set_enabled_in(system_dir: &Path, user_dir: &Path, id: &str, enabled: bool) -> Result<(), String> {
    if !valid_id(id) {
        return Err("invalid".to_string());
    }
    let user_path = user_dir.join(id);
    let base = match std::fs::read_to_string(&user_path) {
        Ok(t) => t,
        Err(_) => std::fs::read_to_string(system_dir.join(id)).map_err(|_| "missing".to_string())?,
    };
    let mut text = set_key(&base, "Hidden", if enabled { "false" } else { "true" });
    if entry_value(&text, "X-GNOME-Autostart-enabled").is_some() {
        text = set_key(&text, "X-GNOME-Autostart-enabled", if enabled { "true" } else { "false" });
    }
    write_file(&user_path, &text)
}

pub fn set_enabled(id: &str, enabled: bool) -> Result<(), String> {
    let user = user_autostart().ok_or("home directory not found")?;
    set_enabled_in(Path::new(SYSTEM_AUTOSTART), &user, id, enabled)
}

fn slug(name: &str) -> String {
    let s: String = name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' })
        .collect::<String>()
        .split('-')
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    if s.is_empty() { "app".to_string() } else { s.chars().take(40).collect() }
}

pub fn add_in(user_dir: &Path, name: &str, command: &str, comment: &str) -> Result<StartupEntry, String> {
    let name = name.trim();
    let command = command.trim();
    let comment = comment.trim();
    if name.is_empty() || command.is_empty() {
        return Err("empty".to_string());
    }
    if [name, command, comment].iter().any(|v| v.contains(['\n', '\r']) || v.len() > 1000) {
        return Err("invalid".to_string());
    }
    let base = format!("hans-{}", slug(name));
    let mut id = format!("{}.desktop", base);
    let mut n = 2;
    while user_dir.join(&id).exists() {
        id = format!("{}-{}.desktop", base, n);
        n += 1;
    }
    let text = format!(
        "[Desktop Entry]\nType=Application\nName={}\nComment={}\nExec={}\nTerminal=false\nHidden=false\nX-GNOME-Autostart-enabled=true\n",
        name, comment, command
    );
    write_file(&user_dir.join(&id), &text)?;
    Ok(parse(&id, &text, false, true))
}

pub fn add(name: &str, command: &str, comment: &str) -> Result<StartupEntry, String> {
    let user = user_autostart().ok_or("home directory not found")?;
    add_in(&user, name, command, comment)
}

pub fn remove_in(system_dir: &Path, user_dir: &Path, id: &str) -> Result<(), String> {
    if !valid_id(id) {
        return Err("invalid".to_string());
    }
    if system_dir.join(id).exists() {
        return Err("system".to_string());
    }
    let path = user_dir.join(id);
    if !std::fs::symlink_metadata(&path).map(|m| m.is_file() || m.file_type().is_symlink()).unwrap_or(false) {
        return Err("missing".to_string());
    }
    std::fs::remove_file(&path).map_err(|e| super::error_code(&e).to_string())
}

pub fn remove(id: &str) -> Result<(), String> {
    let user = user_autostart().ok_or("home directory not found")?;
    remove_in(Path::new(SYSTEM_AUTOSTART), &user, id)
}

pub const SELF_ID: &str = "hans-cleaner.desktop";

pub fn self_autostart() -> bool {
    user_autostart().map(|d| std::fs::read_to_string(d.join(SELF_ID)).map(|t| is_enabled(&t)).unwrap_or(false)).unwrap_or(false)
}

pub fn set_self_autostart(enabled: bool) -> Result<(), String> {
    let dir = user_autostart().ok_or("home directory not found")?;
    let path = dir.join(SELF_ID);
    if !enabled {
        return match std::fs::remove_file(&path) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(super::error_code(&e).to_string()),
            _ => Ok(()),
        };
    }
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let exe = exe.to_string_lossy();
    if exe.contains(['\n', '\r', '"']) {
        return Err("invalid".to_string());
    }
    let text = format!(
        "[Desktop Entry]\nType=Application\nName=Hans Cleaner\nComment=Linux system cleaner\nExec=\"{}\"\nIcon=com.sheolware.hans\nTerminal=false\nHidden=false\nX-GNOME-Autostart-enabled=true\n",
        exe
    );
    write_file(&path, &text)
}

#[derive(Serialize, Clone, Debug)]
pub struct Service {
    pub name: String,
    pub description: String,
    pub active: String,
    pub sub: String,
    pub state: String,
    pub user: bool,
    pub protected: bool,
}

const PROTECTED_SERVICES: &[&str] = &[
    "systemd-", "dbus", "polkit", "user@", "user-runtime-dir@", "getty@", "serial-getty@", "autovt@", "sddm", "gdm",
    "lightdm", "display-manager", "plasma-", "pipewire", "wireplumber", "xdg-desktop-portal", "emergency", "rescue",
    "initrd-", "kmod-static-nodes", "ldconfig", "modprobe@", "dm-event", "lvm2-", "cryptsetup", "udisks2", "upower",
];

pub fn is_protected(name: &str) -> bool {
    PROTECTED_SERVICES.iter().any(|p| name.starts_with(p))
}

pub fn valid_service(name: &str) -> bool {
    name.ends_with(".service")
        && name.len() <= 200
        && !name.starts_with('-')
        && name.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '@' | '.' | '_' | ':' | '-' | '\\'))
}

fn systemctl(user: bool, args: &[&str]) -> Option<String> {
    super::which("systemctl")?;
    let mut cmd = super::command("systemctl");
    if user {
        cmd.arg("--user");
    }
    cmd.args(args).args(["--no-pager", "--plain", "--no-legend"]);
    let out = super::run(&mut cmd, Some(20), None).ok()?;
    Some(String::from_utf8_lossy(&out.stdout).to_string())
}

pub fn parse_units(units: &str, files: &str, user: bool) -> Vec<Service> {
    let mut map: std::collections::BTreeMap<String, Service> = std::collections::BTreeMap::new();
    for line in units.lines() {
        let line = line.trim_start_matches(['●', '*', ' ']);
        let mut it = line.split_whitespace();
        let (Some(name), Some(_load), Some(active), Some(sub)) = (it.next(), it.next(), it.next(), it.next()) else { continue };
        if !valid_service(name) {
            continue;
        }
        let description = it.collect::<Vec<_>>().join(" ");
        map.insert(name.to_string(), Service {
            name: name.to_string(),
            description,
            active: active.to_string(),
            sub: sub.to_string(),
            state: String::new(),
            user,
            protected: is_protected(name),
        });
    }
    for line in files.lines() {
        let mut it = line.split_whitespace();
        let (Some(name), Some(state)) = (it.next(), it.next()) else { continue };
        if !valid_service(name) || name.ends_with("@.service") {
            continue;
        }
        let entry = map.entry(name.to_string()).or_insert_with(|| Service {
            name: name.to_string(),
            description: String::new(),
            active: "inactive".to_string(),
            sub: "dead".to_string(),
            state: String::new(),
            user,
            protected: is_protected(name),
        });
        entry.state = state.to_string();
    }
    map.into_values()
        .filter(|s| !matches!(s.state.as_str(), "alias" | "transient" | "generated") || s.active == "active")
        .collect()
}

pub fn services(user: bool) -> Result<Vec<Service>, String> {
    let units = systemctl(user, &["list-units", "--type=service", "--all"]).ok_or("systemd not found")?;
    let files = systemctl(user, &["list-unit-files", "--type=service"]).unwrap_or_default();
    Ok(parse_units(&units, &files, user))
}

pub fn valid_action(action: &str) -> bool {
    matches!(action, "start" | "stop" | "restart" | "enable" | "disable")
}

pub fn service_action(name: &str, action: &str, user: bool) -> Result<(), String> {
    if !valid_service(name) || !valid_action(action) {
        return Err("invalid".to_string());
    }
    if is_protected(name) && matches!(action, "stop" | "disable" | "restart") {
        return Err("protected".to_string());
    }
    if !user && !super::is_root() {
        return Err("not-elevated".to_string());
    }
    super::which("systemctl").ok_or("systemd not found")?;
    let mut cmd = super::command("systemctl");
    if user {
        cmd.arg("--user");
    }
    cmd.arg(action).arg("--").arg(name);
    let out = super::run(&mut cmd, Some(90), None).map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(())
    } else {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        Err(if err.is_empty() { "failed".to_string() } else { err.chars().take(300).collect() })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desktop_keys_are_set_in_the_right_group() {
        let t = "[Desktop Entry]\nName=A\nHidden=false\n[Desktop Action x]\nHidden=keep\n";
        let s = set_key(t, "Hidden", "true");
        assert!(s.contains("[Desktop Entry]\nName=A\nHidden=true\n"));
        assert!(s.contains("Hidden=keep"));
        let s2 = set_key("[Desktop Entry]\nName=B\n", "Hidden", "true");
        assert!(s2.ends_with("Hidden=true\n"));
        assert!(is_enabled("[Desktop Entry]\nName=C\n"));
        assert!(!is_enabled("[Desktop Entry]\nX-GNOME-Autostart-enabled=false\n"));
    }

    #[test]
    fn ids_and_service_names_are_checked() {
        assert!(valid_id("org.kde.app.desktop"));
        assert!(!valid_id("../x.desktop"));
        assert!(!valid_id("x.sh"));
        assert!(valid_service("bluetooth.service"));
        assert!(valid_service("getty@tty1.service"));
        assert!(!valid_service("--now.service x"));
        assert!(!valid_service("a;b.service"));
        assert!(is_protected("systemd-journald.service"));
        assert!(!is_protected("bluetooth.service"));
        assert_eq!(service_action("systemd-logind.service", "stop", true), Err("protected".to_string()));
        assert_eq!(service_action("x.service", "mask", true), Err("invalid".to_string()));
    }

    #[test]
    fn unit_lists_are_merged() {
        let units = "bluetooth.service loaded active running Bluetooth service\n● broken.service not-found inactive dead broken.service\n";
        let files = "bluetooth.service enabled enabled\ncups.service disabled enabled\ngetty@.service enabled enabled\n";
        let list = parse_units(units, files, false);
        let names: Vec<&str> = list.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(names, vec!["bluetooth.service", "broken.service", "cups.service"]);
        assert_eq!(list[0].state, "enabled");
        assert_eq!(list[0].description, "Bluetooth service");
        assert_eq!(list[2].active, "inactive");
    }
}
