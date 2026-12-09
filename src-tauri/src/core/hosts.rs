use serde::Serialize;
use std::net::IpAddr;
use std::path::Path;

pub const HOSTS: &str = "/etc/hosts";
const BACKUP: &str = "/var/backups/hans-hosts";

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct HostEntry {
    pub line: usize,
    pub ip: String,
    pub names: Vec<String>,
    pub comment: String,
    pub enabled: bool,
    pub locked: bool,
    pub raw: String,
}

const LOCKED_NAMES: &[&str] = &[
    "localhost", "localhost.localdomain", "localhost4", "localhost6", "ip6-localhost", "ip6-loopback", "ip6-localnet",
    "ip6-mcastprefix", "ip6-allnodes", "ip6-allrouters", "ip6-allhosts", "broadcasthost",
];

fn hostname() -> String {
    std::fs::read_to_string("/etc/hostname").unwrap_or_default().trim().to_lowercase()
}

pub fn valid_host(name: &str) -> bool {
    let name = name.trim_end_matches('.');
    !name.is_empty()
        && name.len() <= 253
        && name.split('.').all(|l| {
            !l.is_empty() && l.len() <= 63 && !l.starts_with('-') && !l.ends_with('-') && l.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        })
}

fn parse_line(i: usize, raw: &str, host: &str) -> Option<HostEntry> {
    let t = raw.trim();
    let (enabled, body) = match t.strip_prefix('#') {
        Some(rest) => (false, rest.trim()),
        None => (true, t),
    };
    let (data, comment) = match body.split_once('#') {
        Some((d, c)) => (d.trim(), c.trim().to_string()),
        None => (body, String::new()),
    };
    let mut parts = data.split_whitespace();
    let ip_text = parts.next()?;
    let ip: IpAddr = ip_text.parse().ok()?;
    let names: Vec<String> = parts.map(String::from).collect();
    if names.is_empty() || !names.iter().all(|n| valid_host(n)) {
        return None;
    }
    let locked = names.iter().any(|n| {
        let l = n.to_lowercase();
        LOCKED_NAMES.contains(&l.as_str()) || (!host.is_empty() && (l == host || l.starts_with(&format!("{}.", host))))
    }) || (ip.is_loopback() && enabled && names.iter().any(|n| n.to_lowercase().contains("localhost")));
    Some(HostEntry { line: i, ip: ip.to_string(), names, comment, enabled, locked, raw: raw.to_string() })
}

pub fn parse(text: &str, host: &str) -> Vec<HostEntry> {
    text.lines().enumerate().filter_map(|(i, l)| parse_line(i, l, host)).collect()
}

pub fn list_in(path: &Path) -> Result<Vec<HostEntry>, String> {
    let text = std::fs::read_to_string(path).map_err(|e| super::error_code(&e).to_string())?;
    Ok(parse(&text, &hostname()))
}

pub fn list() -> Result<Vec<HostEntry>, String> {
    list_in(Path::new(HOSTS))
}

pub fn check_new(ip: &str, names: &str, comment: &str) -> Result<(IpAddr, Vec<String>, String), String> {
    let ip: IpAddr = ip.trim().parse().map_err(|_| "bad-ip".to_string())?;
    let names: Vec<String> = names.split([' ', ',', '\t']).map(|n| n.trim().to_lowercase()).filter(|n| !n.is_empty()).collect();
    if names.is_empty() || names.len() > 20 || !names.iter().all(|n| valid_host(n)) {
        return Err("bad-name".to_string());
    }
    if names.iter().any(|n| LOCKED_NAMES.contains(&n.as_str())) {
        return Err("protected".to_string());
    }
    let comment = comment.trim();
    if comment.contains(['\n', '\r']) || comment.len() > 200 {
        return Err("invalid".to_string());
    }
    Ok((ip, names, comment.to_string()))
}

fn write_with_backup(path: &Path, backup_dir: &Path, text: &str) -> Result<(), String> {
    let meta = std::fs::metadata(path).map_err(|e| super::error_code(&e).to_string())?;
    std::fs::create_dir_all(backup_dir).map_err(|e| super::error_code(&e).to_string())?;
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
    let mut target = backup_dir.join(format!("hosts.{}", stamp));
    let mut n = 1;
    while target.exists() {
        target = backup_dir.join(format!("hosts.{}-{}", stamp, n));
        n += 1;
    }
    std::fs::copy(path, &target).map_err(|e| super::error_code(&e).to_string())?;
    super::prune_file_backups(backup_dir, "hosts", super::KEEP_FILE_BACKUPS);
    let tmp = path.with_file_name(".hosts.hans-tmp");
    std::fs::write(&tmp, text).map_err(|e| super::error_code(&e).to_string())?;
    let _ = std::fs::set_permissions(&tmp, meta.permissions());
    std::fs::rename(&tmp, path).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        super::error_code(&e).to_string()
    })
}

fn lines_of(path: &Path) -> Result<Vec<String>, String> {
    Ok(std::fs::read_to_string(path).map_err(|e| super::error_code(&e).to_string())?.lines().map(String::from).collect())
}

fn join(lines: &[String]) -> String {
    let mut s = lines.join("\n");
    s.push('\n');
    s
}

fn target(lines: &[String], line: usize, expect: &str) -> Result<HostEntry, String> {
    let raw = lines.get(line).ok_or("changed")?;
    if raw != expect {
        return Err("changed".to_string());
    }
    let e = parse_line(line, raw, &hostname()).ok_or("changed")?;
    if e.locked {
        return Err("protected".to_string());
    }
    Ok(e)
}

pub fn add_in(path: &Path, backup_dir: &Path, ip: &str, names: &str, comment: &str) -> Result<(), String> {
    let (ip, names, comment) = check_new(ip, names, comment)?;
    let mut lines = lines_of(path)?;
    let existing = parse(&join(&lines), &hostname());
    if names.iter().any(|n| existing.iter().any(|e| e.enabled && e.names.iter().any(|x| x.eq_ignore_ascii_case(n)))) {
        return Err("exists".to_string());
    }
    let mut line = format!("{}\t{}", ip, names.join(" "));
    if !comment.is_empty() {
        line.push_str(&format!("\t# {}", comment));
    }
    while lines.last().map(|l| l.trim().is_empty()).unwrap_or(false) {
        lines.pop();
    }
    lines.push(line);
    write_with_backup(path, backup_dir, &join(&lines))
}

pub fn set_enabled_in(path: &Path, backup_dir: &Path, line: usize, expect: &str, enabled: bool) -> Result<(), String> {
    let mut lines = lines_of(path)?;
    let e = target(&lines, line, expect)?;
    if e.enabled == enabled {
        return Ok(());
    }
    lines[line] = if enabled {
        lines[line].trim_start().trim_start_matches('#').trim_start().to_string()
    } else {
        format!("# {}", lines[line].trim_start())
    };
    write_with_backup(path, backup_dir, &join(&lines))
}

pub fn remove_in(path: &Path, backup_dir: &Path, line: usize, expect: &str) -> Result<(), String> {
    let mut lines = lines_of(path)?;
    target(&lines, line, expect)?;
    lines.remove(line);
    write_with_backup(path, backup_dir, &join(&lines))
}

fn need_root() -> Result<(), String> {
    if super::is_root() { Ok(()) } else { Err("not-elevated".to_string()) }
}

pub fn add(ip: &str, names: &str, comment: &str) -> Result<(), String> {
    need_root()?;
    add_in(Path::new(HOSTS), Path::new(BACKUP), ip, names, comment)
}

pub fn set_enabled(line: usize, expect: &str, enabled: bool) -> Result<(), String> {
    need_root()?;
    set_enabled_in(Path::new(HOSTS), Path::new(BACKUP), line, expect, enabled)
}

pub fn remove(line: usize, expect: &str) -> Result<(), String> {
    need_root()?;
    remove_in(Path::new(HOSTS), Path::new(BACKUP), line, expect)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hosts_lines_are_read() {
        let text = "# Static table lookup\n127.0.0.1\tlocalhost\n::1 localhost ip6-localhost\n127.0.1.1 mybox.lan mybox\n0.0.0.0 ads.example.com tracker.example.com # block\n# 10.0.0.5 nas.local\n# just a comment\n";
        let list = parse(text, "mybox");
        assert_eq!(list.len(), 5);
        assert!(list[0].locked && list[1].locked && list[2].locked);
        assert!(!list[3].locked && list[3].enabled && list[3].comment == "block");
        assert_eq!(list[3].names, vec!["ads.example.com", "tracker.example.com"]);
        assert!(!list[4].enabled && list[4].ip == "10.0.0.5");
    }

    #[test]
    fn old_hosts_backups_are_pruned() {
        let dir = std::env::temp_dir().join(format!("hans-hosts-prune-{}", std::process::id()));
        let backups = dir.join("backups");
        std::fs::create_dir_all(&backups).unwrap();
        let hosts = dir.join("hosts");
        std::fs::write(&hosts, "127.0.0.1\tlocalhost\n").unwrap();
        std::fs::write(backups.join("hosts.txt"), "keep").unwrap();
        std::fs::write(backups.join("hostsx.1"), "keep").unwrap();
        std::fs::write(backups.join("hosts.1"), "old").unwrap();
        for i in 0..30 {
            add_in(&hosts, &backups, "0.0.0.0", &format!("ad{}.example.com", i), "").unwrap();
        }
        let names: Vec<String> = std::fs::read_dir(&backups).unwrap().flatten().map(|e| e.file_name().to_string_lossy().to_string()).collect();
        let kept = names.iter().filter(|n| super::super::backup_stamp(n, "hosts").is_some()).count();
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(kept, super::super::KEEP_FILE_BACKUPS);
        assert!(names.contains(&"hosts.txt".to_string()) && names.contains(&"hostsx.1".to_string()));
        assert!(!names.contains(&"hosts.1".to_string()));
    }

    #[test]
    fn new_entries_are_checked() {
        assert!(check_new("0.0.0.0", "ads.example.com", "").is_ok());
        assert!(check_new("::1", "dev.test, api.test", "x").is_ok());
        assert_eq!(check_new("999.1.1.1", "a.com", "").unwrap_err(), "bad-ip");
        assert_eq!(check_new("1.2.3.4", "bad host!", "").unwrap_err(), "bad-name");
        assert_eq!(check_new("1.2.3.4", "localhost", "").unwrap_err(), "protected");
        assert_eq!(check_new("1.2.3.4", "a.com", "x\ny").unwrap_err(), "invalid");
        assert!(!valid_host("-a.com"));
        assert!(valid_host("my_host.local"));
    }

    #[test]
    fn changes_need_root() {
        if super::super::is_root() {
            return;
        }
        assert_eq!(add("1.2.3.4", "a.com", ""), Err("not-elevated".to_string()));
        assert_eq!(remove(0, "x"), Err("not-elevated".to_string()));
    }
}
