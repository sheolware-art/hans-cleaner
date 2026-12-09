use serde::Serialize;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

pub const SHRED_FLAG: &str = "--shred";
const MARKER: &str = "# hans-cleaner-integration";
const DESKTOP_NAME: &str = "hans-cleaner-shred.desktop";
const NEMO_NAME: &str = "hans-cleaner-shred.nemo_action";

static PENDING: Mutex<Vec<String>> = Mutex::new(Vec::new());

#[derive(Serialize)]
pub struct Status {
    pub installed: bool,
    pub managers: Vec<&'static str>,
    pub available: Vec<&'static str>,
}

pub fn shred_paths(args: &[String], cwd: Option<&Path>) -> Vec<String> {
    let Some(pos) = args.iter().position(|a| a == SHRED_FLAG) else {
        return Vec::new();
    };
    args[pos + 1..]
        .iter()
        .filter(|a| a.as_str() != "--" && !a.is_empty())
        .filter_map(|a| {
            let raw = a.strip_prefix("file://").map(percent_decode).unwrap_or_else(|| a.clone());
            let path = PathBuf::from(&raw);
            let path = if path.is_absolute() {
                path
            } else {
                cwd.map(|c| c.join(&path)).unwrap_or(path)
            };
            path.is_absolute().then(|| path.to_string_lossy().to_string())
        })
        .take(10_000)
        .collect()
}

fn percent_decode(s: &str) -> String {
    let hex = |b: u8| (b as char).to_digit(16).map(|d| d as u8);
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(h), Some(l)) = (hex(bytes[i + 1]), hex(bytes[i + 2])) {
                out.push(h * 16 + l);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

pub fn set_pending(paths: Vec<String>) {
    if let Ok(mut p) = PENDING.lock() {
        *p = paths;
    }
}

pub fn take_pending() -> Vec<String> {
    PENDING.lock().map(|mut p| std::mem::take(&mut *p)).unwrap_or_default()
}

fn launch_command() -> Vec<String> {
    let exe = std::env::current_exe().ok().and_then(|e| std::fs::canonicalize(e).ok());
    vec![exe.map(|e| e.to_string_lossy().to_string()).unwrap_or_else(|| "hans-cleaner".into())]
}

fn shell_quote(arg: &str) -> String {
    if !arg.is_empty() && arg.chars().all(|c| c.is_ascii_alphanumeric() || "/._-+".contains(c)) {
        return arg.to_string();
    }
    format!("'{}'", arg.replace('\'', "'\\''"))
}

fn desktop_quote(arg: &str) -> String {
    let escaped = arg.replace('%', "%%");
    if !escaped.is_empty() && escaped.chars().all(|c| c.is_ascii_alphanumeric() || "/._-+%".contains(c)) {
        return escaped;
    }
    let mut out = String::from("\"");
    for c in escaped.chars() {
        if matches!(c, '"' | '`' | '$' | '\\') {
            out.push_str("\\\\");
        }
        out.push(c);
    }
    out.push('"');
    out
}

fn clean_label(label: &str) -> String {
    let label: String = label
        .chars()
        .filter(|c| !c.is_control() && *c != '/' && *c != '\\')
        .take(60)
        .collect();
    let label = label.trim().trim_start_matches('.').to_string();
    if label.is_empty() {
        "Shred with Hans Cleaner".to_string()
    } else {
        label
    }
}

struct Paths {
    home: PathBuf,
}

impl Paths {
    fn nautilus(&self) -> PathBuf {
        self.home.join(".local/share/nautilus/scripts")
    }
    fn caja(&self) -> PathBuf {
        self.home.join(".config/caja/scripts")
    }
    fn kf6(&self) -> PathBuf {
        self.home.join(".local/share/kio/servicemenus")
    }
    fn kf5(&self) -> PathBuf {
        self.home.join(".local/share/kservices5/ServiceMenus")
    }
    fn nemo(&self) -> PathBuf {
        self.home.join(".local/share/nemo/actions")
    }
}

fn exists(p: PathBuf) -> bool {
    std::fs::symlink_metadata(p).is_ok()
}

fn detect(paths: &Paths) -> Vec<&'static str> {
    let h = &paths.home;
    let mut out = Vec::new();
    if super::command_exists("nautilus") || exists(h.join(".local/share/nautilus")) || exists(h.join(".config/nautilus")) {
        out.push("nautilus");
    }
    if super::command_exists("dolphin") || exists(h.join(".config/dolphinrc")) || exists(h.join(".local/share/dolphin")) {
        out.push("dolphin");
    }
    if super::command_exists("nemo") || exists(h.join(".local/share/nemo")) || exists(h.join(".config/nemo")) {
        out.push("nemo");
    }
    if super::command_exists("caja") || exists(h.join(".config/caja")) {
        out.push("caja");
    }
    out
}

fn has_marker(path: &Path) -> bool {
    let Ok(meta) = std::fs::symlink_metadata(path) else { return false };
    if !meta.is_file() || meta.uid() != super::uid() || meta.len() > 64 * 1024 {
        return false;
    }
    std::fs::read_to_string(path).map(|t| t.contains(MARKER)).unwrap_or(false)
}

fn marked_scripts(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(dir) else { return Vec::new() };
    entries.flatten().map(|e| e.path()).filter(|p| has_marker(p)).collect()
}

fn installed_files(paths: &Paths) -> Vec<PathBuf> {
    let mut out = marked_scripts(&paths.nautilus());
    out.extend(marked_scripts(&paths.caja()));
    for p in [paths.kf6().join(DESKTOP_NAME), paths.kf5().join(DESKTOP_NAME), paths.nemo().join(NEMO_NAME)] {
        if has_marker(&p) {
            out.push(p);
        }
    }
    out
}

fn home_paths() -> Result<Paths, String> {
    let home = super::home_dir().ok_or_else(|| "home directory not found".to_string())?;
    Ok(Paths { home })
}

pub fn status() -> Result<Status, String> {
    let paths = home_paths()?;
    let files = installed_files(&paths);
    let mut managers = Vec::new();
    for f in &files {
        let name = if f.starts_with(paths.nautilus()) {
            "nautilus"
        } else if f.starts_with(paths.caja()) {
            "caja"
        } else if f.starts_with(paths.nemo()) {
            "nemo"
        } else {
            "dolphin"
        };
        if !managers.contains(&name) {
            managers.push(name);
        }
    }
    Ok(Status { installed: !files.is_empty(), managers, available: detect(&paths) })
}

fn write_file(path: &Path, text: &str, executable: bool) -> std::io::Result<()> {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    if let Ok(meta) = std::fs::symlink_metadata(path) {
        if !meta.is_file() || !has_marker(path) {
            return Err(std::io::Error::from_raw_os_error(libc::EEXIST));
        }
        std::fs::remove_file(path)?;
    }
    let mode = if executable { 0o755 } else { 0o644 };
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(mode)
        .custom_flags(libc::O_NOFOLLOW)
        .open(path)?;
    file.write_all(text.as_bytes())?;
    file.sync_all()?;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode))
}

fn script(command: &[String], variable: &str) -> String {
    let cmd = command.iter().map(|a| shell_quote(a)).collect::<Vec<_>>().join(" ");
    format!(
        "#!/bin/sh\n{}\nset -f\nIFS='\n'\nexec {} {} -- ${}\n",
        MARKER, cmd, SHRED_FLAG, variable
    )
}

fn service_menu(command: &[String], label: &str) -> String {
    let cmd = command.iter().map(|a| desktop_quote(a)).collect::<Vec<_>>().join(" ");
    format!(
        "[Desktop Entry]\n{}\nType=Service\nMimeType=application/octet-stream;inode/directory;all/allfiles;\nX-KDE-ServiceTypes=KonqPopupMenu/Plugin\nActions=hansShred;\n\n[Desktop Action hansShred]\nName={}\nIcon=com.sheolware.hans\nExec={} {} -- %F\n",
        MARKER, label, cmd, SHRED_FLAG
    )
}

fn nemo_action(command: &[String], label: &str) -> String {
    let cmd = command.iter().map(|a| desktop_quote(a)).collect::<Vec<_>>().join(" ");
    format!(
        "{}\n[Nemo Action]\nName={}\nComment={}\nExec={} {} -- %F\nIcon-Name=com.sheolware.hans\nSelection=notnone\nExtensions=any;\n",
        MARKER, label, label, cmd, SHRED_FLAG
    )
}

pub fn install(label: &str) -> Result<Status, String> {
    let paths = home_paths()?;
    remove_files(&paths);
    let label = clean_label(label);
    let command = launch_command();
    let managers = detect(&paths);
    if managers.is_empty() {
        return Err("No supported file manager was found (Files, Dolphin, Nemo or Caja).".to_string());
    }
    let mut errors = Vec::new();
    for m in &managers {
        let result = match *m {
            "nautilus" => write_file(&paths.nautilus().join(&label), &script(&command, "NAUTILUS_SCRIPT_SELECTED_FILE_PATHS"), true),
            "caja" => write_file(&paths.caja().join(&label), &script(&command, "CAJA_SCRIPT_SELECTED_FILE_PATHS"), true),
            "nemo" => write_file(&paths.nemo().join(NEMO_NAME), &nemo_action(&command, &label), false),
            _ => write_file(&paths.kf6().join(DESKTOP_NAME), &service_menu(&command, &label), true)
                .and_then(|_| write_file(&paths.kf5().join(DESKTOP_NAME), &service_menu(&command, &label), true)),
        };
        if let Err(e) = result {
            errors.push(format!("{}: {}", m, e));
        }
    }
    if !errors.is_empty() && errors.len() == managers.len() {
        return Err(errors.join("\n"));
    }
    status()
}

fn remove_files(paths: &Paths) {
    for f in installed_files(paths) {
        let _ = std::fs::remove_file(f);
    }
}

pub fn uninstall() -> Result<Status, String> {
    let paths = home_paths()?;
    remove_files(&paths);
    status()
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shred_arguments() {
        let args: Vec<String> = ["hans", "--shred", "--", "file:///tmp/a%20b", "rel.txt", ""].iter().map(|s| s.to_string()).collect();
        assert_eq!(shred_paths(&args, Some(Path::new("/home/u"))), vec!["/tmp/a b", "/home/u/rel.txt"]);
        assert!(shred_paths(&["hans".to_string()], None).is_empty());
    }

    #[test]
    fn quoting() {
        assert_eq!(shell_quote("/usr/bin/hans"), "/usr/bin/hans");
        assert_eq!(shell_quote("it's"), "'it'\\''s'");
        assert_eq!(desktop_quote("/opt/My App/run"), "\"/opt/My App/run\"");
        assert_eq!(desktop_quote("100%"), "100%%");
        assert_eq!(clean_label("  ../evil/name\n"), "evilname");
        assert_eq!(clean_label(""), "Shred with Hans Cleaner");
    }
}
