use super::targets::has_wildcard;
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};

const MAX_FILES: usize = 50;
const MAX_FILE_SIZE: u64 = 256 * 1024;
const MAX_OPTIONS: usize = 400;
const MAX_ACTIONS: usize = 100;

const SENSITIVE: &[&str] = &[
    ".ssh",
    ".gnupg",
    ".pki",
    ".password-store",
    ".local/share/keyrings",
    ".config/hans-cleaner",
    ".hans-cleaner",
    ".local/share/com.sheolware.hans",
    ".config/com.sheolware.hans",
    ".local/share/dev.centaurs.hans",
    ".config/dev.centaurs.hans",
];

const SYSTEM_ROOTS: &[&str] = &[
    "/var/cache",
    "/var/log",
    "/var/tmp",
    "/var/crash",
    "/var/lib/systemd/coredump",
    "/tmp",
];

const BROAD: &[&str] = &[
    ".config",
    ".local",
    ".local/share",
    ".local/state",
    ".local/bin",
    ".cache",
    ".var",
    ".var/app",
    "snap",
];

pub const EXAMPLE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<cleaner id="myapp">
  <label>My App</label>
  <description>Cache and logs of My App</description>
  <running type="exe">myapp</running>
  <option id="cache">
    <label>Cache</label>
    <description>Downloaded images and thumbnails</description>
    <action command="delete" search="walk.files" path="~/.cache/myapp"/>
  </option>
  <option id="logs">
    <label>Logs</label>
    <description>Old log files</description>
    <warning>Logs help with bug reports.</warning>
    <action command="delete" search="glob" path="~/.config/myapp/logs/*.log"/>
  </option>
</cleaner>
"#;

const BUILTIN: &[(&str, &str)] = &[
    ("audacity.xml", include_str!("../../cleaners/audacity.xml")),
    ("blender.xml", include_str!("../../cleaners/blender.xml")),
    ("calibre.xml", include_str!("../../cleaners/calibre.xml")),
    ("darktable.xml", include_str!("../../cleaners/darktable.xml")),
    ("evolution.xml", include_str!("../../cleaners/evolution.xml")),
    ("filezilla.xml", include_str!("../../cleaners/filezilla.xml")),
    ("geany.xml", include_str!("../../cleaners/geany.xml")),
    ("gedit.xml", include_str!("../../cleaners/gedit.xml")),
    ("gimp.xml", include_str!("../../cleaners/gimp.xml")),
    ("gnome-software.xml", include_str!("../../cleaners/gnome-software.xml")),
    ("googleearth.xml", include_str!("../../cleaners/googleearth.xml")),
    ("gwenview.xml", include_str!("../../cleaners/gwenview.xml")),
    ("heroic.xml", include_str!("../../cleaners/heroic.xml")),
    ("hexchat.xml", include_str!("../../cleaners/hexchat.xml")),
    ("inkscape.xml", include_str!("../../cleaners/inkscape.xml")),
    ("kate.xml", include_str!("../../cleaners/kate.xml")),
    ("kdenlive.xml", include_str!("../../cleaners/kdenlive.xml")),
    ("kodi.xml", include_str!("../../cleaners/kodi.xml")),
    ("krita.xml", include_str!("../../cleaners/krita.xml")),
    ("libreoffice.xml", include_str!("../../cleaners/libreoffice.xml")),
    ("liferea.xml", include_str!("../../cleaners/liferea.xml")),
    ("lutris.xml", include_str!("../../cleaners/lutris.xml")),
    ("mc.xml", include_str!("../../cleaners/mc.xml")),
    ("mpv.xml", include_str!("../../cleaners/mpv.xml")),
    ("nano.xml", include_str!("../../cleaners/nano.xml")),
    ("neovim.xml", include_str!("../../cleaners/neovim.xml")),
    ("obs.xml", include_str!("../../cleaners/obs.xml")),
    ("octave.xml", include_str!("../../cleaners/octave.xml")),
    ("okular.xml", include_str!("../../cleaners/okular.xml")),
    ("pidgin.xml", include_str!("../../cleaners/pidgin.xml")),
    ("qbittorrent.xml", include_str!("../../cleaners/qbittorrent.xml")),
    ("recoll.xml", include_str!("../../cleaners/recoll.xml")),
    ("rhythmbox.xml", include_str!("../../cleaners/rhythmbox.xml")),
    ("shotwell.xml", include_str!("../../cleaners/shotwell.xml")),
    ("spotify.xml", include_str!("../../cleaners/spotify.xml")),
    ("sublime.xml", include_str!("../../cleaners/sublime.xml")),
    ("thunderbird.xml", include_str!("../../cleaners/thunderbird.xml")),
    ("transmission.xml", include_str!("../../cleaners/transmission.xml")),
    ("vlc.xml", include_str!("../../cleaners/vlc.xml")),
    ("vscode.xml", include_str!("../../cleaners/vscode.xml")),
    ("wireshark.xml", include_str!("../../cleaners/wireshark.xml")),
    ("ytdlp.xml", include_str!("../../cleaners/ytdlp.xml")),
    ("zoom.xml", include_str!("../../cleaners/zoom.xml")),
];

const MAX_EDIT_SIZE: u64 = 8 * 1024 * 1024;

pub struct MatchRule {
    name: Option<regex::Regex>,
    not_name: Option<regex::Regex>,
    whole: Option<regex::Regex>,
    not_whole: Option<regex::Regex>,
    kind: Option<char>,
}

impl MatchRule {
    pub fn accepts(&self, path: &Path, is_dir: bool) -> bool {
        match self.kind {
            Some('f') if is_dir => return false,
            Some('d') if !is_dir => return false,
            _ => {}
        }
        let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        let full = path.to_string_lossy();
        self.name.as_ref().map(|r| r.is_match(&name)).unwrap_or(true)
            && !self.not_name.as_ref().map(|r| r.is_match(&name)).unwrap_or(false)
            && self.whole.as_ref().map(|r| r.is_match(&full)).unwrap_or(true)
            && !self.not_whole.as_ref().map(|r| r.is_match(&full)).unwrap_or(false)
    }

    fn has_regex(&self) -> bool {
        self.name.is_some() || self.whole.is_some()
    }
}

pub struct CustomSpec {
    pub pattern: String,
    pub delete_root: bool,
    pub rule: Option<Arc<MatchRule>>,
    pub shred: bool,
    pub deep: bool,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum SqlKind {
    ChromeHistory,
    ChromeFavicons,
    ChromeAutofill,
    ChromeDatabases,
    MozillaHistory,
    MozillaFavicons,
}

#[derive(Clone)]
enum Action {
    Delete { pattern: String, delete_root: bool, rule: Option<Arc<MatchRule>>, shred: bool, deep: bool },
    Ini { pattern: String, section: String, parameter: Option<String> },
    Json { pattern: String, address: Vec<String> },
    StateKey { pattern: String, key: String },
    Truncate { pattern: String },
    Vacuum { pattern: String },
    Sql { pattern: String, kind: SqlKind },
}

impl Action {
    fn label(&self) -> String {
        match self {
            Action::Delete { pattern, .. } => pattern.clone(),
            Action::Ini { pattern, section, parameter } => match parameter {
                Some(p) => format!("{} [{}] {}", pattern, section, p),
                None => format!("{} [{}]", pattern, section),
            },
            Action::Json { pattern, address } => format!("{} {}", pattern, address.join("/")),
            Action::StateKey { pattern, key } => format!("{} {}", pattern, key),
            Action::Truncate { pattern } => format!("{} (truncate)", pattern),
            Action::Vacuum { pattern } => format!("{} (vacuum)", pattern),
            Action::Sql { pattern, .. } => pattern.clone(),
        }
    }

    fn pattern(&self) -> &str {
        match self {
            Action::Delete { pattern, .. }
            | Action::Ini { pattern, .. }
            | Action::Json { pattern, .. }
            | Action::StateKey { pattern, .. }
            | Action::Truncate { pattern }
            | Action::Vacuum { pattern }
            | Action::Sql { pattern, .. } => pattern,
        }
    }
}

#[derive(Clone)]
enum Running {
    Exe(String),
    Path(String),
}

#[derive(Clone, Serialize)]
pub struct CustomItem {
    pub id: String,
    pub cleaner: String,
    pub option: String,
    pub title: String,
    pub subtitle: String,
    pub warning: Option<String>,
    pub path: String,
    pub builtin: bool,
    #[serde(skip)]
    actions: Vec<Action>,
    #[serde(skip)]
    running: Vec<Running>,
}

#[derive(Clone, Serialize)]
pub struct LoadIssue {
    pub file: String,
    pub message: String,
}

#[derive(Clone, Serialize, Default)]
pub struct CustomInfo {
    pub folder: String,
    pub files: usize,
    pub bleachbit: usize,
    pub items: Vec<CustomItem>,
    pub issues: Vec<LoadIssue>,
}

static STATE: RwLock<Option<CustomInfo>> = RwLock::new(None);

pub fn folder() -> Option<PathBuf> {
    let config = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| super::home_dir().map(|h| h.join(".config")))?;
    Some(config.join("hans-cleaner").join("cleaners"))
}

fn clean_id(raw: &str) -> Option<String> {
    let id: String = raw.trim().chars().take(48).collect();
    if id.is_empty() || !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
        return None;
    }
    Some(id)
}

fn text_of(node: roxmltree::Node, tag: &str) -> Option<String> {
    node.children()
        .find(|c| c.is_element() && c.tag_name().name() == tag)
        .and_then(|c| c.text())
        .map(|t| t.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|t| !t.is_empty())
        .map(|t| t.chars().take(300).collect())
}

fn os_matches(node: roxmltree::Node) -> bool {
    match node.attribute("os") {
        None => true,
        Some(os) => matches!(os.to_ascii_lowercase().as_str(), "linux" | "unix" | "posix"),
    }
}

fn xdg_rel(var: &str, fallback: &str, home: &Path) -> String {
    std::env::var_os(var)
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .and_then(|p| p.strip_prefix(home).ok().map(|r| r.to_string_lossy().to_string()))
        .filter(|r| !r.is_empty())
        .unwrap_or_else(|| fallback.to_string())
}

fn to_home_relative(raw: &str, home: &Path) -> Result<String, String> {
    let raw = raw.trim();
    let prefixes: [(&str, String); 11] = [
        ("~/", String::new()),
        ("$HOME/", String::new()),
        ("${HOME}/", String::new()),
        ("$XDG_CONFIG_HOME/", xdg_rel("XDG_CONFIG_HOME", ".config", home)),
        ("$XDG_CACHE_HOME/", xdg_rel("XDG_CACHE_HOME", ".cache", home)),
        ("$XDG_DATA_HOME/", xdg_rel("XDG_DATA_HOME", ".local/share", home)),
        ("$XDG_STATE_HOME/", xdg_rel("XDG_STATE_HOME", ".local/state", home)),
        ("${XDG_CONFIG_HOME}/", xdg_rel("XDG_CONFIG_HOME", ".config", home)),
        ("${XDG_CACHE_HOME}/", xdg_rel("XDG_CACHE_HOME", ".cache", home)),
        ("${XDG_DATA_HOME}/", xdg_rel("XDG_DATA_HOME", ".local/share", home)),
        ("${XDG_STATE_HOME}/", xdg_rel("XDG_STATE_HOME", ".local/state", home)),
    ];
    for (prefix, base) in &prefixes {
        if let Some(rest) = raw.strip_prefix(prefix) {
            return Ok(if base.is_empty() { rest.to_string() } else { format!("{}/{}", base, rest) });
        }
    }
    let home_str = format!("{}/", home.to_string_lossy());
    if let Some(rest) = raw.strip_prefix(&home_str) {
        return Ok(rest.to_string());
    }
    Err(format!("{}: only paths inside your home folder are allowed", raw))
}

fn has_literal(component: &str) -> bool {
    let mut in_class = false;
    for c in component.chars() {
        match c {
            '[' => in_class = true,
            ']' => in_class = false,
            '*' | '?' => {}
            _ if in_class => {}
            _ => return true,
        }
    }
    false
}

fn glob_matches(pattern: &glob::Pattern, path: &str) -> bool {
    pattern.matches_with(path, super::guard::glob_opts())
}

fn validate(rel: &str, raw: &str) -> Result<(), String> {
    let parts: Vec<&str> = rel.split('/').collect();
    if rel.is_empty() || parts.iter().any(|p| p.is_empty() || *p == "." || *p == "..") {
        return Err(format!("{}: the path is not valid", raw));
    }
    if rel.contains(['$', '{', '}', '\\']) || rel.contains("**") {
        return Err(format!("{}: variables, ** and backslashes are not supported", raw));
    }
    let literal: Vec<&str> = parts.iter().copied().take_while(|c| !has_wildcard(c)).collect();
    let wild = parts.len() > literal.len();
    let base = literal.join("/");
    if base.is_empty() {
        return Err(format!("{}: patterns directly in the home folder are not allowed", raw));
    }
    let broad = BROAD.contains(&base.as_str()) || (literal.len() == 1 && !base.starts_with('.'));
    if broad && (!wild || !parts[literal.len()..].iter().any(|c| has_literal(c))) {
        return Err(format!("{}: this would clean the whole ~/{} folder", raw, base));
    }
    let pattern = glob::Pattern::new(rel).map_err(|_| format!("{}: the pattern is not valid", raw))?;
    for s in SENSITIVE {
        let sp: Vec<&str> = s.split('/').collect();
        let inside = literal.len() >= sp.len() && literal[..sp.len()] == sp[..];
        let ancestor = parts.len() <= sp.len() && glob_matches(&pattern, &sp[..parts.len()].join("/"));
        if inside || ancestor {
            return Err(format!("{}: ~/{} is protected", raw, s));
        }
    }
    Ok(())
}

fn validate_system(raw: &str) -> Result<String, String> {
    let path = raw.trim().trim_end_matches('/');
    if path.contains(['$', '{', '}', '\\']) || path.contains("**") {
        return Err(format!("{}: variables, ** and backslashes are not supported", raw));
    }
    let Some(root) = SYSTEM_ROOTS.iter().find(|r| path.starts_with(&format!("{}/", r))) else {
        return Err(format!("{}: only cache, log and temporary folders are allowed outside the home folder", raw));
    };
    let rest = &path[root.len() + 1..];
    let parts: Vec<&str> = rest.split('/').collect();
    if parts.iter().any(|p| p.is_empty() || *p == "." || *p == "..") {
        return Err(format!("{}: the path is not valid", raw));
    }
    if !has_literal(parts[0]) || parts[0].chars().all(|c| matches!(c, '*' | '?' | '.')) {
        return Err(format!("{}: this would clean the whole {} folder", raw, root));
    }
    glob::Pattern::new(path).map_err(|_| format!("{}: the pattern is not valid", raw))?;
    Ok(path.to_string())
}

fn is_system_pattern(pattern: &str) -> bool {
    pattern.starts_with('/')
}

enum Parsed {
    Use(Action),
    Skip(String),
    NotForOs,
}

fn sql_kind(command: &str) -> Option<SqlKind> {
    match command {
        "chrome.history" => Some(SqlKind::ChromeHistory),
        "chrome.favicons" => Some(SqlKind::ChromeFavicons),
        "chrome.autofill" => Some(SqlKind::ChromeAutofill),
        "chrome.databases_db" => Some(SqlKind::ChromeDatabases),
        "mozilla.url.history" | "mozilla_url_history" => Some(SqlKind::MozillaHistory),
        "mozilla.favicons" => Some(SqlKind::MozillaFavicons),
        _ => None,
    }
}

fn compile(node: roxmltree::Node, attr: &str) -> Result<Option<regex::Regex>, String> {
    match node.attribute(attr) {
        None => Ok(None),
        Some(text) => regex::RegexBuilder::new(text)
            .size_limit(1 << 20)
            .build()
            .map(Some)
            .map_err(|_| format!("the {} \"{}\" is not a valid regular expression", attr, text)),
    }
}

fn match_rule(node: roxmltree::Node) -> Result<Option<MatchRule>, String> {
    let kind = match node.attribute("type") {
        None => None,
        Some("f") => Some('f'),
        Some("d") => Some('d'),
        Some(other) => return Err(format!("type=\"{}\" is not supported, use f or d", other)),
    };
    let rule = MatchRule {
        name: compile(node, "regex")?,
        not_name: compile(node, "nregex")?,
        whole: compile(node, "wholeregex")?,
        not_whole: compile(node, "nwholeregex")?,
        kind,
    };
    let empty = rule.name.is_none() && rule.not_name.is_none() && rule.whole.is_none() && rule.not_whole.is_none() && rule.kind.is_none();
    Ok((!empty).then_some(rule))
}

fn is_home_itself(raw: &str) -> bool {
    matches!(raw.trim().trim_end_matches('/'), "~" | "$HOME" | "${HOME}")
}

fn parse_action(node: roxmltree::Node, home: &Path, path_override: Option<&str>, system_ok: bool) -> Result<Parsed, String> {
    if !os_matches(node) {
        return Ok(Parsed::NotForOs);
    }
    let command = node.attribute("command").unwrap_or("");
    let sql = sql_kind(command);
    let known = matches!(command, "delete" | "shred" | "truncate" | "sqlite.vacuum" | "ini" | "json" | "vscdb") || sql.is_some();
    if !known {
        return Ok(Parsed::Skip(format!("command=\"{}\" is not supported", command)));
    }
    let raw = match path_override {
        Some(p) => p,
        None => node.attribute("path").ok_or_else(|| "an action has no path".to_string())?,
    };
    let search = node.attribute("search").unwrap_or("file");
    let rule = match_rule(node)?;
    if system_ok && raw.trim().starts_with('/') && to_home_relative(raw, home).is_err() {
        if !matches!(command, "delete" | "shred") {
            return Ok(Parsed::Skip(format!("{}: only delete is supported outside the home folder", raw)));
        }
        let delete_root = match search {
            "file" | "glob" | "walk.top" => true,
            "walk.files" | "walk.all" => false,
            other => return Ok(Parsed::Skip(format!("{}: search=\"{}\" is not supported outside the home folder", raw, other))),
        };
        let pattern = validate_system(raw)?;
        if search == "file" && has_wildcard(&pattern) {
            return Err(format!("{}: search=\"file\" cannot use wildcards, use glob", raw));
        }
        return Ok(Parsed::Use(Action::Delete { pattern, delete_root, rule: rule.map(Arc::new), shred: command == "shred", deep: false }));
    }
    if search == "deep" {
        if !matches!(command, "delete" | "shred") {
            return Ok(Parsed::Skip(format!("search=\"deep\" with command=\"{}\" is not supported", command)));
        }
        let Some(rule) = rule.filter(MatchRule::has_regex) else {
            return Err("search=\"deep\" needs regex or wholeregex".to_string());
        };
        let rel = if is_home_itself(raw) {
            String::new()
        } else {
            match to_home_relative(raw, home) {
                Ok(r) => r.trim_end_matches('/').to_string(),
                Err(_) => return Ok(Parsed::Skip(format!("{}: paths outside the home folder are skipped", raw))),
            }
        };
        if !rel.is_empty() {
            if has_wildcard(&rel) {
                return Err(format!("{}: search=\"deep\" needs a folder without wildcards", raw));
            }
            let parts: Vec<&str> = rel.split('/').collect();
            if parts.iter().any(|p| p.is_empty() || *p == "." || *p == "..") {
                return Err(format!("{}: the path is not valid", raw));
            }
            if SENSITIVE.iter().any(|s| rel == *s || rel.starts_with(&format!("{}/", s)) || s.starts_with(&format!("{}/", rel))) {
                return Err(format!("{}: this folder is protected", raw));
            }
        }
        let pattern = if rel.is_empty() { "~/".to_string() } else { format!("~/{}", rel) };
        return Ok(Parsed::Use(Action::Delete {
            pattern,
            delete_root: false,
            rule: Some(Arc::new(rule)),
            shred: command == "shred",
            deep: true,
        }));
    }
    let rel = match to_home_relative(raw, home) {
        Ok(r) => r.trim_end_matches('/').to_string(),
        Err(_) => return Ok(Parsed::Skip(format!("{}: paths outside the home folder are skipped", raw))),
    };
    if !matches!(command, "delete" | "shred") {
        if rule.is_some() {
            return Ok(Parsed::Skip(format!("regex and type are only supported with delete, not command=\"{}\"", command)));
        }
        if !matches!(search, "file" | "glob") {
            return Err(format!("command=\"{}\" needs search=\"file\" or \"glob\"", command));
        }
        if search == "file" && has_wildcard(&rel) {
            return Err(format!("{}: search=\"file\" cannot use wildcards, use glob", raw));
        }
        validate(&rel, raw)?;
        let pattern = format!("~/{}", rel);
        if let Some(kind) = sql {
            return Ok(Parsed::Use(Action::Sql { pattern, kind }));
        }
        return Ok(Parsed::Use(match command {
            "truncate" => Action::Truncate { pattern },
            "sqlite.vacuum" => Action::Vacuum { pattern },
            "ini" => {
                let section = node
                    .attribute("section")
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .ok_or_else(|| "command=\"ini\" needs a section".to_string())?;
                let parameter = node.attribute("parameter").map(str::trim).filter(|p| !p.is_empty()).map(String::from);
                Action::Ini { pattern, section: section.to_string(), parameter }
            }
            "vscdb" => {
                let key = node
                    .attribute("key")
                    .map(str::trim)
                    .filter(|k| !k.is_empty())
                    .ok_or_else(|| "command=\"vscdb\" needs a key".to_string())?;
                Action::StateKey { pattern, key: key.to_string() }
            }
            _ => {
                let address: Vec<String> = node
                    .attribute("address")
                    .unwrap_or("")
                    .split('/')
                    .map(str::trim)
                    .filter(|a| !a.is_empty())
                    .map(String::from)
                    .collect();
                if address.is_empty() {
                    return Err("command=\"json\" needs an address".to_string());
                }
                Action::Json { pattern, address }
            }
        }));
    }
    let delete_root = match search {
        "file" => {
            if has_wildcard(&rel) {
                return Err(format!("{}: search=\"file\" cannot use wildcards, use glob", raw));
            }
            true
        }
        "glob" | "walk.top" => true,
        "walk.files" | "walk.all" => false,
        other => return Err(format!("search=\"{}\" is not supported", other)),
    };
    validate(&rel, raw)?;
    Ok(Parsed::Use(Action::Delete {
        pattern: format!("~/{}", rel),
        delete_root,
        rule: rule.map(Arc::new),
        shred: command == "shred",
        deep: false,
    }))
}

fn variables(root: roxmltree::Node) -> Vec<(String, Vec<String>)> {
    root.children()
        .filter(|c| c.is_element() && c.tag_name().name() == "var" && os_matches(*c))
        .filter_map(|v| {
            let name = v.attribute("name")?.trim().to_string();
            let values: Vec<String> = v
                .children()
                .filter(|c| c.is_element() && c.tag_name().name() == "value" && os_matches(*c))
                .filter_map(|c| c.text().map(|t| t.trim().to_string()))
                .filter(|t| !t.is_empty())
                .collect();
            (!name.is_empty() && !values.is_empty()).then_some((name, values))
        })
        .collect()
}

fn expand_vars(path: &str, vars: &[(String, Vec<String>)]) -> Result<Vec<String>, String> {
    let mut out = vec![path.to_string()];
    let mut rounds = 0;
    while let Some(start) = out[0].find("$$") {
        rounds += 1;
        if rounds > 4 {
            return Err(format!("{}: variables are nested too deeply", path));
        }
        let rest = &out[0][start + 2..];
        let Some(end) = rest.find("$$") else { break };
        let name = rest[..end].to_string();
        let Some((_, values)) = vars.iter().find(|(n, _)| *n == name) else {
            return Err(format!("{}: the variable $${}$$ is not defined", path, name));
        };
        let token = format!("$${}$$", name);
        out = out
            .iter()
            .flat_map(|p| values.iter().map(|v| p.replace(&token, v)).collect::<Vec<_>>())
            .collect();
        if out.len() > MAX_ACTIONS {
            out.truncate(MAX_ACTIONS);
            break;
        }
    }
    Ok(out)
}

fn pattern_present(pattern: &str, home: &Path) -> bool {
    if is_system_pattern(pattern) {
        let parts: Vec<&str> = pattern.split('/').collect();
        let keep = if parts.last().map(|c| has_wildcard(c)).unwrap_or(false) { parts.len() - 1 } else { parts.len() };
        let target = parts[..keep].join("/");
        if !has_wildcard(&target) {
            return std::fs::symlink_metadata(&target).is_ok();
        }
        return glob::glob(&target).map(|mut g| g.any(|m| m.is_ok())).unwrap_or(false);
    }
    let rel = pattern.strip_prefix("~/").unwrap_or(pattern);
    if rel.is_empty() {
        return false;
    }
    let parts: Vec<&str> = rel.split('/').collect();
    let keep = if parts.last().map(|c| has_wildcard(c)).unwrap_or(false) { parts.len() - 1 } else { parts.len() };
    let target = parts[..keep].join("/");
    if !has_wildcard(&target) {
        return std::fs::symlink_metadata(home.join(&target)).is_ok();
    }
    let full = format!("{}/{}", glob::Pattern::escape(&home.to_string_lossy()), target);
    glob::glob(&full).map(|mut g| g.any(|m| m.is_ok())).unwrap_or(false)
}

fn parse_file(path: &Path, home: &Path, seen: &mut Vec<String>, items: &mut Vec<CustomItem>, issues: &mut Vec<LoadIssue>) {
    let file = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let meta = match std::fs::metadata(path) {
        Ok(m) => m,
        Err(e) => return issues.push(LoadIssue { file, message: e.to_string() }),
    };
    if meta.len() > MAX_FILE_SIZE {
        return issues.push(LoadIssue { file, message: "the file is larger than 256 KB".to_string() });
    }
    match std::fs::read_to_string(path) {
        Ok(text) => parse_text(&file, &text, home, Source::User, false, seen, items, issues),
        Err(e) => issues.push(LoadIssue { file, message: e.to_string() }),
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Source {
    Builtin,
    User,
    BleachBit,
}

const BLEACHBIT_DIRS: &[&str] = &["/usr/share/bleachbit/cleaners", "/usr/local/share/bleachbit/cleaners"];

const BLEACHBIT_NATIVE: &[&str] = &[
    "firefox", "chromium", "google_chrome", "opera", "brave", "vivaldi", "microsoft_edge", "waterfox", "librewolf",
    "palemoon", "seamonkey", "thunderbird", "system", "apt", "yum", "dnf", "zypper", "pacman", "deepscan", "bash",
    "x11", "thumbnails", "journald", "memory", "localizations", "flash", "java", "wine", "winetricks", "libreoffice",
    "vlc", "gimp", "filezilla", "hexchat", "pidgin", "transmission", "kde", "gnome", "nautilus", "sqlite3",
];

#[allow(clippy::too_many_arguments)]
fn parse_text(
    file: &str,
    text: &str,
    home: &Path,
    source: Source,
    system_ok: bool,
    seen: &mut Vec<String>,
    items: &mut Vec<CustomItem>,
    issues: &mut Vec<LoadIssue>,
) {
    let builtin = source == Source::Builtin;
    let file = file.to_string();
    let issue = |issues: &mut Vec<LoadIssue>, message: String| issues.push(LoadIssue { file: file.clone(), message });
    let doc = match roxmltree::Document::parse(text) {
        Ok(d) => d,
        Err(e) => return issue(issues, format!("XML error: {}", e)),
    };
    let root = doc.root_element();
    if root.tag_name().name() != "cleaner" {
        return issue(issues, "the root element must be <cleaner>".to_string());
    }
    if !os_matches(root) {
        return issue(issues, "this cleaner is not for Linux".to_string());
    }
    let Some(cleaner_id) = root.attribute("id").and_then(clean_id) else {
        return issue(issues, "<cleaner> needs an id made of letters, digits, - and _".to_string());
    };
    if source == Source::BleachBit && BLEACHBIT_NATIVE.contains(&cleaner_id.as_str()) {
        return;
    }
    if seen.contains(&cleaner_id) {
        return issue(issues, format!("the id \"{}\" is already used by another file", cleaner_id));
    }
    seen.push(cleaner_id.clone());
    let label = text_of(root, "label").unwrap_or_else(|| cleaner_id.clone());
    let vars = variables(root);
    let running: Vec<Running> = root
        .children()
        .filter(|c| c.is_element() && c.tag_name().name() == "running" && os_matches(*c))
        .filter_map(|c| {
            let value = c.text()?.trim().to_string();
            if value.is_empty() {
                return None;
            }
            match c.attribute("type").unwrap_or("exe") {
                "exe" => Some(Running::Exe(value)),
                "pathname" => to_home_relative(&value, home).ok().map(Running::Path),
                _ => None,
            }
        })
        .collect();
    let mut count = 0;
    for option in root.children().filter(|c| c.is_element() && c.tag_name().name() == "option") {
        if items.len() >= MAX_OPTIONS {
            issue(issues, "too many options; the rest were skipped".to_string());
            break;
        }
        if !os_matches(option) {
            continue;
        }
        let Some(option_id) = option.attribute("id").and_then(clean_id) else {
            issue(issues, "an <option> needs an id made of letters, digits, - and _".to_string());
            continue;
        };
        let title = text_of(option, "label").unwrap_or_else(|| option_id.clone());
        let mut actions = Vec::new();
        let mut broken = false;
        let mut skipped: Vec<String> = Vec::new();
        for node in option.children().filter(|c| c.is_element() && c.tag_name().name() == "action").take(MAX_ACTIONS) {
            let raw_path = node.attribute("path").unwrap_or("");
            let paths = if raw_path.contains("$$") {
                match expand_vars(raw_path, &vars) {
                    Ok(list) => list.into_iter().map(Some).collect(),
                    Err(message) => {
                        issue(issues, format!("{} / {}: {}", label, title, message));
                        broken = true;
                        continue;
                    }
                }
            } else {
                vec![None]
            };
            for path in paths {
                if actions.len() >= MAX_ACTIONS {
                    break;
                }
                match parse_action(node, home, path.as_deref(), system_ok) {
                    Ok(Parsed::Use(a)) => actions.push(a),
                    Ok(Parsed::Skip(note)) => {
                        if !skipped.contains(&note) {
                            skipped.push(note);
                        }
                    }
                    Ok(Parsed::NotForOs) => {}
                    Err(message) => {
                        issue(issues, format!("{} / {}: {}", label, title, message));
                        broken = true;
                    }
                }
            }
        }
        if source == Source::User {
            for note in skipped.iter().take(3) {
                issue(issues, format!("{} / {}: {}", label, title, note));
            }
        }
        if broken || actions.is_empty() {
            if !broken {
                issue(issues, format!("{} / {}: no actions for Linux", label, title));
            }
            continue;
        }
        if source != Source::User && !actions.iter().any(|a| pattern_present(a.pattern(), home)) {
            continue;
        }
        let path = actions.iter().map(Action::label).collect::<Vec<_>>().join(", ");
        items.push(CustomItem {
            id: match source {
                Source::Builtin => format!("app:{}.{}", cleaner_id, option_id),
                Source::User => format!("custom:{}.{}", cleaner_id, option_id),
                Source::BleachBit => format!("custom:bb-{}.{}", cleaner_id, option_id),
            },
            cleaner: label.clone(),
            option: title.clone(),
            title: format!("{} · {}", label, title),
            subtitle: if source == Source::BleachBit {
                format!("BleachBit · {}", text_of(option, "description").or_else(|| text_of(root, "description")).unwrap_or_default())
            } else {
                text_of(option, "description").or_else(|| text_of(root, "description")).unwrap_or_default()
            },
            warning: text_of(option, "warning"),
            path,
            builtin,
            actions,
            running: running.clone(),
        });
        count += 1;
    }
    if count == 0 && source == Source::User && !issues.iter().any(|i| i.file == file) {
        issue(issues, "no usable options".to_string());
    }
}

pub fn load() -> CustomInfo {
    if super::is_root() {
        return load_system();
    }
    let mut info = CustomInfo::default();
    let (Some(dir), Some(home)) = (folder(), super::home_dir()) else { return info };
    let home = std::fs::canonicalize(&home).unwrap_or(home);
    info.folder = dir.to_string_lossy().to_string();
    let mut builtin_seen = Vec::new();
    let mut builtin_issues = Vec::new();
    for (name, text) in BUILTIN {
        parse_text(name, text, &home, Source::Builtin, false, &mut builtin_seen, &mut info.items, &mut builtin_issues);
    }
    load_bleachbit(&home, &mut info);
    let Ok(entries) = std::fs::read_dir(&dir) else { return info };
    let mut files: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().map(|x| x == "xml").unwrap_or(false) && p.is_file())
        .collect();
    files.sort();
    if files.len() > MAX_FILES {
        info.issues.push(LoadIssue { file: String::new(), message: format!("only the first {} files were read", MAX_FILES) });
        files.truncate(MAX_FILES);
    }
    info.files = files.len();
    let mut seen = Vec::new();
    for file in &files {
        parse_file(file, &home, &mut seen, &mut info.items, &mut info.issues);
    }
    info
}

fn trusted_file(path: &Path) -> bool {
    use std::os::unix::fs::MetadataExt;
    let safe = |p: &Path, dir: bool| {
        std::fs::symlink_metadata(p)
            .map(|m| m.uid() == 0 && m.mode() & 0o022 == 0 && if dir { m.is_dir() } else { m.is_file() })
            .unwrap_or(false)
    };
    let Some(dir) = path.parent() else { return false };
    BLEACHBIT_DIRS.iter().any(|d| Path::new(d) == dir)
        && safe(path, false)
        && dir.ancestors().take(2).all(|a| safe(a, true))
}

fn bleachbit_files(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut files: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().map(|x| x == "xml").unwrap_or(false) && p.is_file())
        .filter(|p| std::fs::metadata(p).map(|m| m.len() <= MAX_FILE_SIZE).unwrap_or(false))
        .collect();
    files.sort();
    files.truncate(300);
    files
}

fn load_system() -> CustomInfo {
    let mut info = CustomInfo::default();
    let home = super::home_dir().unwrap_or_else(|| PathBuf::from("/root"));
    let mut seen = Vec::new();
    let mut ignored = Vec::new();
    for dir in BLEACHBIT_DIRS {
        for path in bleachbit_files(Path::new(dir)) {
            if !trusted_file(&path) {
                continue;
            }
            let Ok(text) = std::fs::read_to_string(&path) else { continue };
            let file = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
            parse_text(&file, &text, &home, Source::BleachBit, true, &mut seen, &mut info.items, &mut ignored);
        }
    }
    for item in &mut info.items {
        item.actions.retain(|a| matches!(a, Action::Delete { .. }) && is_system_pattern(a.pattern()));
    }
    info.items.retain(|i| !i.actions.is_empty() && i.actions.iter().any(|a| pattern_present(a.pattern(), &home)));
    info.bleachbit = seen.len();
    info
}

fn load_bleachbit(home: &Path, info: &mut CustomInfo) {
    let mut dirs: Vec<PathBuf> = BLEACHBIT_DIRS.iter().map(PathBuf::from).collect();
    dirs.push(home.join(".config/bleachbit/cleaners"));
    let mut seen = Vec::new();
    let mut ignored = Vec::new();
    for dir in dirs {
        for path in bleachbit_files(&dir) {
            let Ok(text) = std::fs::read_to_string(&path) else { continue };
            let file = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
            let system_ok = trusted_file(&path);
            parse_text(&file, &text, home, Source::BleachBit, system_ok, &mut seen, &mut info.items, &mut ignored);
        }
    }
    info.bleachbit = seen.len();
}

pub fn reload() -> CustomInfo {
    let info = load();
    if let Ok(mut state) = STATE.write() {
        *state = Some(info.clone());
    }
    info
}

fn with_state<T>(f: impl FnOnce(&CustomInfo) -> T) -> T {
    if let Ok(state) = STATE.read() {
        if let Some(info) = state.as_ref() {
            return f(info);
        }
    }
    f(&reload())
}

pub fn ids() -> Vec<String> {
    with_state(|info| info.items.iter().map(|i| i.id.clone()).collect())
}

fn custom_spec(a: &Action) -> Option<CustomSpec> {
    match a {
        Action::Delete { pattern, delete_root, rule, shred, deep } => Some(CustomSpec {
            pattern: pattern.clone(),
            delete_root: *delete_root,
            rule: rule.clone(),
            shred: *shred,
            deep: *deep,
        }),
        _ => None,
    }
}

pub fn specs(id: &str) -> Option<Vec<CustomSpec>> {
    with_state(|info| info.items.iter().find(|i| i.id == id).map(|i| i.actions.iter().filter_map(custom_spec).collect()))
}

pub fn guard_patterns() -> Vec<CustomSpec> {
    with_state(|info| info.items.iter().flat_map(|i| i.actions.iter().filter_map(custom_spec)).collect())
}

pub fn sensitive() -> &'static [&'static str] {
    SENSITIVE
}

pub fn is_dynamic(id: &str) -> bool {
    id.starts_with("custom:") || id.starts_with("app:")
}

pub fn blocked(id: &str, home: &Path) -> Option<&'static str> {
    if !is_dynamic(id) || super::is_root() {
        return None;
    }
    let running = with_state(|info| info.items.iter().find(|i| i.id == id).map(|i| i.running.clone()))?;
    for r in running {
        let open = match r {
            Running::Exe(name) => process_named(&name),
            Running::Path(rel) => std::fs::symlink_metadata(home.join(rel)).is_ok(),
        };
        if open {
            return Some("appopen");
        }
    }
    None
}

fn process_named(name: &str) -> bool {
    let short: String = name.chars().take(15).collect();
    let Ok(entries) = std::fs::read_dir("/proc") else { return false };
    entries.flatten().any(|entry| {
        let pid = entry.file_name();
        if !pid.to_string_lossy().bytes().all(|b| b.is_ascii_digit()) {
            return false;
        }
        let comm_ok = std::fs::read_to_string(entry.path().join("comm")).map(|c| c.trim() == short).unwrap_or(false);
        let exe_ok = std::fs::read_link(entry.path().join("exe"))
            .ok()
            .and_then(|p| p.file_name().map(|n| n.to_string_lossy() == name))
            .unwrap_or(false);
        (comm_ok || exe_ok) && super::process_alive(&entry.path())
    })
}

pub fn write_example(dir: &Path) {
    let path = dir.join("example.xml.sample");
    if !path.exists() {
        let _ = std::fs::write(path, EXAMPLE);
    }
}

pub enum EditMode<'a> {
    Scan,
    Dry,
    Apply { backup: Option<&'a Path> },
}

#[derive(Default)]
pub struct EditOutcome {
    pub found: bool,
    pub entries: u64,
    pub bytes: u64,
    pub failed: u64,
    pub error: Option<&'static str>,
    pub paths: Vec<String>,
}

fn edit_ini(text: &str, section: &str, parameter: Option<&str>) -> Option<(String, u64)> {
    let header = format!("[{}]", section);
    let mut out = String::with_capacity(text.len());
    let mut removed = 0u64;
    let mut inside = false;
    for line in text.split_inclusive('\n') {
        let trimmed = line.trim();
        if trimmed.starts_with('[') {
            inside = trimmed == header;
            if inside && parameter.is_none() {
                removed += 1;
                continue;
            }
            out.push_str(line);
            continue;
        }
        if inside {
            match parameter {
                None => {
                    if !trimmed.is_empty() {
                        removed += 1;
                    }
                    continue;
                }
                Some(p) => {
                    if let Some((key, _)) = trimmed.split_once('=') {
                        let base = key.split('[').next().unwrap_or("").trim();
                        if base.eq_ignore_ascii_case(p) {
                            removed += 1;
                            continue;
                        }
                    }
                }
            }
        }
        out.push_str(line);
    }
    (removed > 0).then_some((out, removed))
}

fn edit_json(text: &str, address: &[String]) -> Option<(String, u64)> {
    let mut value: serde_json::Value = serde_json::from_str(text).ok()?;
    let (last, parents) = address.split_last()?;
    let mut current = &mut value;
    for key in parents {
        current = current.as_object_mut()?.get_mut(key.as_str())?;
    }
    current.as_object_mut()?.shift_remove(last.as_str())?;
    let pretty = text.trim_end().contains('\n');
    let mut out = if pretty { serde_json::to_string_pretty(&value).ok()? } else { serde_json::to_string(&value).ok()? };
    if text.ends_with('\n') {
        out.push('\n');
    }
    Some((out, 1))
}

fn edit_targets(pattern: &str, home: &Path) -> Vec<PathBuf> {
    let rel = pattern.strip_prefix("~/").unwrap_or(pattern);
    if !has_wildcard(rel) {
        return vec![home.join(rel)];
    }
    let full = format!("{}/{}", glob::Pattern::escape(&home.to_string_lossy()), rel);
    glob::glob(&full).map(|g| g.filter_map(Result::ok).collect()).unwrap_or_default()
}

fn state_key(path: &Path, key: &str, mode: &EditMode, out: &mut EditOutcome) {
    use rusqlite::{Connection, OpenFlags, OptionalExtension};
    let flags = if matches!(mode, EditMode::Apply { .. }) {
        OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX
    } else {
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX
    };
    let Ok(conn) = Connection::open_with_flags(path, flags) else {
        out.failed += 1;
        out.error.get_or_insert("unsupported");
        return;
    };
    let _ = conn.busy_timeout(std::time::Duration::from_secs(2));
    let size: Option<i64> = match conn
        .query_row("SELECT length(value) FROM ItemTable WHERE key = ?1", [key], |r| r.get(0))
        .optional()
    {
        Ok(v) => v,
        Err(_) => return,
    };
    let Some(size) = size else { return };
    match mode {
        EditMode::Scan => {}
        EditMode::Dry => {
            if out.paths.len() < super::MAX_LISTED {
                out.paths.push(path.to_string_lossy().to_string());
            }
        }
        EditMode::Apply { backup } => {
            if let Some(root) = backup {
                if super::cleaner::copy_to_backup(root, path).is_err() {
                    out.failed += 1;
                    out.error.get_or_insert("nobackup");
                    return;
                }
            }
            if conn.execute("DELETE FROM ItemTable WHERE key = ?1", [key]).is_err() {
                out.failed += 1;
                out.error.get_or_insert("busy");
                return;
            }
        }
    }
    out.entries += 1;
    out.bytes += size.max(0) as u64;
}

fn note_dry(path: &Path, out: &mut EditOutcome) {
    if out.paths.len() < super::MAX_LISTED {
        out.paths.push(path.to_string_lossy().to_string());
    }
}

fn truncate_file(path: &Path, size: u64, mode: &EditMode, out: &mut EditOutcome) {
    use std::os::unix::fs::OpenOptionsExt;
    if size == 0 {
        return;
    }
    match mode {
        EditMode::Scan => {}
        EditMode::Dry => note_dry(path, out),
        EditMode::Apply { backup } => {
            if let Some(root) = backup {
                if super::cleaner::copy_to_backup(root, path).is_err() {
                    out.failed += 1;
                    out.error.get_or_insert("nobackup");
                    return;
                }
            }
            let done = std::fs::OpenOptions::new()
                .write(true)
                .truncate(true)
                .custom_flags(libc::O_NOFOLLOW)
                .open(path);
            if let Err(e) = done {
                out.failed += 1;
                out.error.get_or_insert(super::error_code(&e));
                return;
            }
        }
    }
    out.entries += 1;
    out.bytes += size;
}

const CHROME_HISTORY_SQL: &[&str] = &[
    "DELETE FROM visits",
    "DELETE FROM urls",
    "DELETE FROM keyword_search_terms",
    "DELETE FROM segments",
    "DELETE FROM segment_usage",
    "DELETE FROM downloads",
    "DELETE FROM downloads_url_chains",
    "DELETE FROM downloads_slices",
    "DELETE FROM visit_source",
    "DELETE FROM content_annotations",
    "DELETE FROM context_annotations",
    "DELETE FROM clusters",
    "DELETE FROM clusters_and_visits",
];

fn sql_plan(kind: SqlKind) -> (&'static str, &'static [&'static str]) {
    match kind {
        SqlKind::ChromeHistory => ("visits", CHROME_HISTORY_SQL),
        SqlKind::ChromeFavicons => ("favicons", &["DELETE FROM icon_mapping", "DELETE FROM favicon_bitmaps", "DELETE FROM favicons"]),
        SqlKind::ChromeAutofill => ("autofill", &["DELETE FROM autofill"]),
        SqlKind::ChromeDatabases => ("Databases", &["DELETE FROM Databases"]),
        SqlKind::MozillaHistory => ("moz_historyvisits", super::browsers::GECKO_HISTORY_SQL),
        SqlKind::MozillaFavicons => ("moz_icons", &["DELETE FROM moz_icons_to_pages", "DELETE FROM moz_pages_w_icons", "DELETE FROM moz_icons"]),
    }
}

fn sqlite_size(path: &Path) -> u64 {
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

fn sqlite_locked(e: &rusqlite::Error) -> bool {
    matches!(
        e.sqlite_error_code(),
        Some(rusqlite::ErrorCode::DatabaseBusy) | Some(rusqlite::ErrorCode::DatabaseLocked)
    )
}

fn sqlite_task(path: &Path, kind: Option<SqlKind>, mode: &EditMode, out: &mut EditOutcome) {
    use rusqlite::{Connection, OpenFlags};
    let apply = matches!(mode, EditMode::Apply { .. });
    let flags = if apply {
        OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX
    } else {
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX
    };
    let Ok(conn) = Connection::open_with_flags(path, flags) else { return };
    let _ = conn.busy_timeout(std::time::Duration::from_millis(0));
    let (count, estimate) = match kind {
        None => {
            let page: i64 = conn.query_row("PRAGMA page_size", [], |r| r.get(0)).unwrap_or(0);
            let free: i64 = conn.query_row("PRAGMA freelist_count", [], |r| r.get(0)).unwrap_or(0);
            let bytes = (page.max(0) * free.max(0)) as u64;
            (u64::from(bytes > 0), bytes)
        }
        Some(k) => {
            let (table, _) = sql_plan(k);
            match conn.query_row(&format!("SELECT COUNT(*) FROM \"{}\"", table), [], |r| r.get::<_, i64>(0)) {
                Ok(n) => (n.max(0) as u64, 0),
                Err(e) if sqlite_locked(&e) => {
                    out.failed += 1;
                    out.error.get_or_insert("appopen");
                    return;
                }
                Err(_) => return,
            }
        }
    };
    if count == 0 {
        return;
    }
    match mode {
        EditMode::Scan => {
            out.entries += count;
            out.bytes += estimate;
        }
        EditMode::Dry => {
            out.entries += count;
            out.bytes += estimate;
            note_dry(path, out);
        }
        EditMode::Apply { backup } => {
            let before = sqlite_size(path);
            if let (Some(root), Some(_)) = (backup, kind) {
                for suffix in ["", "-wal", "-journal"] {
                    let mut p = path.as_os_str().to_owned();
                    p.push(suffix);
                    let p = PathBuf::from(p);
                    if p.is_file() && super::cleaner::copy_to_backup(root, &p).is_err() {
                        out.failed += 1;
                        out.error.get_or_insert("nobackup");
                        return;
                    }
                }
            }
            if let Some(k) = kind {
                let (_, statements) = sql_plan(k);
                let _ = conn.execute_batch("PRAGMA secure_delete = ON;");
                if let Err(e) = conn.execute_batch("BEGIN IMMEDIATE") {
                    out.failed += 1;
                    out.error.get_or_insert(if sqlite_locked(&e) { "appopen" } else { "unsupported" });
                    return;
                }
                for sql in statements {
                    if let Err(e) = conn.execute_batch(sql) {
                        let text = e.to_string();
                        if text.contains("no such table") || text.contains("no such column") {
                            continue;
                        }
                        let _ = conn.execute_batch("ROLLBACK");
                        out.failed += 1;
                        out.error.get_or_insert(if sqlite_locked(&e) { "appopen" } else { "unsupported" });
                        return;
                    }
                }
                if let Err(e) = conn.execute_batch("COMMIT") {
                    let _ = conn.execute_batch("ROLLBACK");
                    out.failed += 1;
                    out.error.get_or_insert(if sqlite_locked(&e) { "appopen" } else { "unsupported" });
                    return;
                }
            }
            if let Err(e) = conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE); VACUUM;") {
                if kind.is_none() {
                    out.failed += 1;
                    out.error.get_or_insert(if sqlite_locked(&e) { "appopen" } else { "unsupported" });
                    return;
                }
            }
            drop(conn);
            out.entries += count;
            out.bytes += before.saturating_sub(sqlite_size(path));
        }
    }
}

fn write_replacing(path: &Path, text: &str, mode: u32) -> std::io::Result<()> {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    let dir = path.parent().ok_or_else(|| std::io::Error::from_raw_os_error(libc::EINVAL))?;
    let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let tmp = dir.join(format!(".{}.hans-{}", name, std::process::id()));
    let result = (|| {
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(mode & 0o7777)
            .custom_flags(libc::O_NOFOLLOW)
            .open(&tmp)?;
        file.write_all(text.as_bytes())?;
        file.sync_all()?;
        std::fs::rename(&tmp, path)
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    result
}

pub fn run_edits(id: &str, home: &Path, mode: EditMode, excluded: &dyn Fn(&Path) -> bool) -> EditOutcome {
    use std::os::unix::fs::MetadataExt;
    let mut out = EditOutcome::default();
    if super::is_root() {
        return out;
    }
    let actions: Vec<Action> = with_state(|info| {
        info.items
            .iter()
            .find(|i| i.id == id)
            .map(|i| i.actions.iter().filter(|a| !matches!(a, Action::Delete { .. })).cloned().collect())
            .unwrap_or_default()
    });
    let me = super::uid();
    for action in &actions {
        for path in edit_targets(action.pattern(), home) {
            let Ok(meta) = std::fs::symlink_metadata(&path) else { continue };
            out.found = true;
            if let Action::StateKey { key, .. } = action {
                if !meta.is_file() || meta.uid() != me || meta.nlink() > 1 || excluded(&path) {
                    continue;
                }
                state_key(&path, key, &mode, &mut out);
                continue;
            }
            if matches!(action, Action::Truncate { .. } | Action::Vacuum { .. } | Action::Sql { .. }) {
                if !meta.is_file() || meta.uid() != me || meta.nlink() > 1 || excluded(&path) {
                    continue;
                }
                if SENSITIVE.iter().any(|s| path.starts_with(home.join(s))) {
                    continue;
                }
                match action {
                    Action::Truncate { .. } => truncate_file(&path, meta.len(), &mode, &mut out),
                    Action::Vacuum { .. } => sqlite_task(&path, None, &mode, &mut out),
                    Action::Sql { kind, .. } => sqlite_task(&path, Some(*kind), &mode, &mut out),
                    _ => {}
                }
                continue;
            }
            if !meta.is_file() || meta.uid() != me || meta.nlink() > 1 || meta.len() > MAX_EDIT_SIZE {
                continue;
            }
            if excluded(&path) || SENSITIVE.iter().any(|s| path.starts_with(home.join(s))) {
                continue;
            }
            let Ok(text) = std::fs::read_to_string(&path) else { continue };
            let edited = match action {
                Action::Ini { section, parameter, .. } => edit_ini(&text, section, parameter.as_deref()),
                Action::Json { address, .. } => edit_json(&text, address),
                _ => None,
            };
            let Some((new_text, entries)) = edited else { continue };
            let saved = text.len().saturating_sub(new_text.len()) as u64;
            match &mode {
                EditMode::Scan => {}
                EditMode::Dry => {
                    if out.paths.len() < super::MAX_LISTED {
                        out.paths.push(path.to_string_lossy().to_string());
                    }
                }
                EditMode::Apply { backup } => {
                    if let Some(root) = backup {
                        if super::cleaner::copy_to_backup(root, &path).is_err() {
                            out.failed += 1;
                            out.error.get_or_insert("nobackup");
                            continue;
                        }
                    }
                    if let Err(e) = write_replacing(&path, &new_text, meta.mode()) {
                        out.failed += 1;
                        out.error.get_or_insert(super::error_code(&e));
                        continue;
                    }
                }
            }
            out.entries += entries;
            out.bytes += saved;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn home() -> PathBuf {
        PathBuf::from("/home/test")
    }

    #[test]
    fn home_relative_paths() {
        let h = home();
        assert_eq!(to_home_relative("~/.cache/app", &h).unwrap(), ".cache/app");
        assert_eq!(to_home_relative("$HOME/.cache/app", &h).unwrap(), ".cache/app");
        assert_eq!(to_home_relative("/home/test/.cache/app", &h).unwrap(), ".cache/app");
        assert!(to_home_relative("/etc/passwd", &h).is_err());
        assert!(to_home_relative("/home/testing/x", &h).is_err());
    }

    #[test]
    fn validation_rejects_dangerous_patterns() {
        for bad in [".cache", ".config/*", ".ssh/known_hosts", ".gnupg", "Documents", "*", ".cache/../x", ".cache/**/x", ".config/$X/a", ".*/id_rsa", ".s*"] {
            assert!(validate(bad, bad).is_err(), "{} must be rejected", bad);
        }
        for ok in [".cache/myapp", ".config/myapp/logs/*.log", ".config/*/Cache", "Documents/old/*.tmp"] {
            assert!(validate(ok, ok).is_ok(), "{} must be accepted", ok);
        }
    }

    #[test]
    fn ini_edit_removes_section_or_key() {
        let text = "[General]\na=1\n[Recent Files]\nFile1=/x\nFile2=/y\n\n[Other]\nb=2\n";
        let (out, n) = edit_ini(text, "Recent Files", None).unwrap();
        assert_eq!(out, "[General]\na=1\n[Other]\nb=2\n");
        assert_eq!(n, 3);
        let (out, n) = edit_ini(text, "Recent Files", Some("file1")).unwrap();
        assert_eq!(out, "[General]\na=1\n[Recent Files]\nFile2=/y\n\n[Other]\nb=2\n");
        assert_eq!(n, 1);
        assert!(edit_ini(text, "Missing", None).is_none());
    }

    #[test]
    fn system_paths_are_limited() {
        assert_eq!(validate_system("/var/cache/app/").as_deref(), Ok("/var/cache/app"));
        assert!(validate_system("/var/log/app/*.log").is_ok());
        assert!(validate_system("/tmp/app-*").is_ok());
        for bad in ["/var/cache", "/var/cache/*", "/var/cache/.*", "/tmp/*", "/etc/app", "/usr/share/app", "/var/lib/app",
            "/var/log/../etc", "/var/cache/$USER", "/var/log/**/x", "/var/cachex/app"] {
            assert!(validate_system(bad).is_err(), "{}", bad);
        }
    }

    #[test]
    fn json_edit_removes_one_key() {
        let (out, n) = edit_json("{\"a\":{\"recent\":[1],\"keep\":2}}", &["a".into(), "recent".into()]).unwrap();
        assert_eq!(out, "{\"a\":{\"keep\":2}}");
        assert_eq!(n, 1);
        assert!(edit_json("{\"a\":1}", &["b".into()]).is_none());
        assert!(edit_json("not json", &["a".into()]).is_none());
    }

    #[test]
    fn builtin_cleaners_parse_without_issues() {
        let h = home();
        let (mut seen, mut items, mut issues) = (Vec::new(), Vec::new(), Vec::new());
        for (name, text) in BUILTIN {
            parse_text(name, text, &h, Source::User, false, &mut seen, &mut items, &mut issues);
        }
        assert!(issues.is_empty(), "{:?}", issues.iter().map(|i| format!("{}: {}", i.file, i.message)).collect::<Vec<_>>());
        assert!(!items.is_empty());
    }

    #[test]
    fn example_parses() {
        let h = home();
        let (mut seen, mut items, mut issues) = (Vec::new(), Vec::new(), Vec::new());
        parse_text("example.xml", EXAMPLE, &h, Source::User, false, &mut seen, &mut items, &mut issues);
        assert!(issues.is_empty());
        assert_eq!(items.len(), 2);
    }
}
