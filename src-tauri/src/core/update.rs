use serde::{Deserialize, Serialize};

pub const UPDATE_URL: &str = "https://sheolware.com/hans/latest.json";

#[derive(Deserialize)]
struct Manifest {
    version: String,
    #[serde(default)]
    url: String,
    #[serde(default)]
    notes: String,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct UpdateInfo {
    pub current: String,
    pub latest: String,
    pub newer: bool,
    pub url: String,
    pub notes: String,
}

pub fn current() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

fn parts(v: &str) -> Vec<u64> {
    v.trim()
        .trim_start_matches(['v', 'V'])
        .split(['.', '-', '+'])
        .take(3)
        .map(|p| p.chars().take_while(|c| c.is_ascii_digit()).collect::<String>().parse().unwrap_or(0))
        .collect()
}

pub fn is_newer(latest: &str, current: &str) -> bool {
    let (mut a, mut b) = (parts(latest), parts(current));
    a.resize(3, 0);
    b.resize(3, 0);
    a > b
}

pub fn safe_url(url: &str) -> bool {
    url.starts_with("https://") && url.len() < 500 && !url.contains(char::is_whitespace)
}

pub fn parse(text: &str, current: &str) -> Result<UpdateInfo, String> {
    let m: Manifest = serde_json::from_str(text).map_err(|_| "bad-reply".to_string())?;
    if parts(&m.version).iter().all(|n| *n == 0) {
        return Err("bad-reply".to_string());
    }
    Ok(UpdateInfo {
        current: current.to_string(),
        newer: is_newer(&m.version, current),
        latest: m.version.trim().chars().take(40).collect(),
        url: if safe_url(&m.url) { m.url } else { "https://sheolware.com".to_string() },
        notes: m.notes.chars().take(600).collect(),
    })
}

pub fn check() -> Result<UpdateInfo, String> {
    super::which("curl").ok_or("curl-missing")?;
    let out = super::run(
        super::command("curl").args(["-fsSL", "--max-time", "10", "--proto", "=https", "--max-filesize", "65536", UPDATE_URL]),
        Some(15),
        None,
    )
    .map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err("offline".to_string());
    }
    parse(&String::from_utf8_lossy(&out.stdout), current())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_are_compared() {
        assert!(is_newer("1.0.4", "1.0.3"));
        assert!(is_newer("v1.1", "1.0.9"));
        assert!(is_newer("2.0.0-beta", "1.9.9"));
        assert!(!is_newer("1.0.3", "1.0.3"));
        assert!(!is_newer("1.0.2", "1.0.3"));
        let i = parse(r#"{"version":"1.2.0","url":"https://sheolware.com/hans","notes":"New"}"#, "1.0.3").unwrap();
        assert!(i.newer && i.url == "https://sheolware.com/hans");
        let j = parse(r#"{"version":"1.2.0","url":"javascript:alert(1)"}"#, "1.0.3").unwrap();
        assert_eq!(j.url, "https://sheolware.com");
        assert!(parse("<html>", "1.0.3").is_err());
        assert!(parse(r#"{"version":"abc"}"#, "1.0.3").is_err());
        assert!(parse("", "1.0.3").is_err());
        assert!(parse("<!DOCTYPE html><title>Soon</title>", "1.1.0").is_err());
        assert!(parse(r#"{"url":"https://sheolware.com"}"#, "1.1.0").is_err());
        assert!(parse(r#"[1,2,3]"#, "1.1.0").is_err());
        assert!(parse(&format!(r#"{{"version":"{}"}}"#, "9".repeat(200)), "1.1.0").is_err());
        let long = format!(r#"{{"version":"1.2.0{}","notes":"{}"}}"#, "-rc".repeat(50), "x".repeat(5000));
        let k = parse(&long, "1.1.0").unwrap();
        assert!(k.latest.chars().count() <= 40 && k.notes.chars().count() <= 600 && k.url == "https://sheolware.com");
        let same = parse(r#"{"version":"v1.1.0","url":"https://sheolware.com/hans"}"#, "1.1.0").unwrap();
        assert!(!same.newer);
        let old = parse(r#"{"version":"1.0.9"}"#, "1.1.0").unwrap();
        assert!(!old.newer);
        let spaced = parse(r#"{"version":"1.2.0","url":"https://x.com/a b"}"#, "1.1.0").unwrap();
        assert_eq!(spaced.url, "https://sheolware.com");
    }
}
