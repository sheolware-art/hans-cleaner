use super::{command, command_exists, is_root, merge_results, ItemResult, Scope, MAX_LISTED};
use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

pub const JOURNAL_KEEP_BYTES: u64 = 100 * 1024 * 1024;
const JOURNAL_SLACK_BYTES: u64 = 32 * 1024 * 1024;

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Journal,
    Orphans,
    ResidualConfig,
    OldKernels,
    SnapRevisions,
    FlatpakUnused,
    Containers,
    PrintQueue,
    DnsCache,
}

#[derive(Clone, Copy, PartialEq)]
enum Part {
    User,
    System,
}

impl Kind {
    fn parts(self, scope: Scope) -> Vec<Part> {
        let mut parts = Vec::new();
        let user = matches!(self, Kind::FlatpakUnused | Kind::Containers);
        let system = !matches!(self, Kind::Containers);
        if user && scope.includes_home() {
            parts.push(Part::User);
        }
        if system && scope.includes_system() {
            parts.push(Part::System);
        }
        parts
    }
}

struct Plan {
    bytes: u64,
    files: u64,
    entries: Vec<String>,
    steps: Vec<Vec<String>>,
}

impl Plan {
    fn empty() -> Plan {
        Plan {
            bytes: 0,
            files: 0,
            entries: Vec::new(),
            steps: Vec::new(),
        }
    }
}

pub fn package_manager() -> Option<&'static str> {
    if command_exists("apt-get") && command_exists("dpkg") {
        Some("apt")
    } else if command_exists("dnf") {
        Some("dnf")
    } else if command_exists("pacman") {
        Some("pacman")
    } else if command_exists("zypper") {
        Some("zypper")
    } else {
        None
    }
}

fn stdout_of(program: &str, args: &[&str]) -> Option<String> {
    let out = super::run(command(program).args(args), super::PROBE_SECS, None).ok()?;
    Some(String::from_utf8_lossy(&out.stdout).to_string())
}

fn stdout_ok(program: &str, args: &[&str]) -> Result<String, String> {
    let out = super::run(command(program).args(args), super::PROBE_SECS, None)
        .map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).to_string())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).to_string())
    }
}

fn running_kernel() -> Option<String> {
    std::fs::read_to_string("/proc/sys/kernel/osrelease")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

pub fn version_cmp(a: &str, b: &str) -> Ordering {
    fn chunks(s: &str) -> Vec<(bool, String)> {
        let mut out: Vec<(bool, String)> = Vec::new();
        for c in s.chars() {
            let digit = c.is_ascii_digit();
            match out.last_mut() {
                Some((d, buf)) if *d == digit => buf.push(c),
                _ => out.push((digit, c.to_string())),
            }
        }
        out
    }
    let (ca, cb) = (chunks(a), chunks(b));
    for (x, y) in ca.iter().zip(cb.iter()) {
        let ord = if x.0 && y.0 {
            let xa = x.1.trim_start_matches('0');
            let yb = y.1.trim_start_matches('0');
            xa.len().cmp(&yb.len()).then_with(|| xa.cmp(yb))
        } else {
            x.1.cmp(&y.1)
        };
        if ord != Ordering::Equal {
            return ord;
        }
    }
    ca.len().cmp(&cb.len())
}

fn parse_unit_size(number: &str, unit: &str, decimal: bool) -> Option<u64> {
    let value: f64 = number.trim().parse().ok()?;
    let base: f64 = if decimal { 1000.0 } else { 1024.0 };
    let unit = unit.trim().to_ascii_lowercase();
    let mult = match unit.as_str() {
        "" | "b" | "byte" | "bytes" => 1.0,
        "k" | "kb" | "kib" => base,
        "m" | "mb" | "mib" => base.powi(2),
        "g" | "gb" | "gib" => base.powi(3),
        "t" | "tb" | "tib" => base.powi(4),
        _ => return None,
    };
    Some((value * mult) as u64)
}

pub fn parse_compact_size(token: &str, decimal: bool) -> Option<u64> {
    let token = token.trim().trim_end_matches('.');
    let split = token
        .find(|c: char| !(c.is_ascii_digit() || c == '.'))
        .unwrap_or(token.len());
    let (num, unit) = token.split_at(split);
    if num.is_empty() {
        return None;
    }
    parse_unit_size(num, unit, decimal)
}

fn parse_spaced_size(text: &str, decimal: bool) -> Option<u64> {
    let mut parts = text.split_whitespace();
    let first = parts.next()?;
    match parts.next() {
        Some(unit) => parse_unit_size(first, unit, decimal),
        None => parse_compact_size(first, decimal),
    }
}

fn dpkg_sizes(names: &[String]) -> HashMap<String, u64> {
    let mut sizes = HashMap::new();
    if names.is_empty() {
        return sizes;
    }
    let mut args: Vec<&str> = vec!["-W", "-f=${Package}|${Installed-Size}\n"];
    args.extend(names.iter().map(String::as_str));
    if let Some(text) = stdout_of("dpkg-query", &args) {
        for line in text.lines() {
            if let Some((name, kib)) = line.split_once('|') {
                let kib: u64 = kib.trim().parse().unwrap_or(0);
                sizes.insert(
                    name.split(':').next().unwrap_or(name).to_string(),
                    kib * 1024,
                );
            }
        }
    }
    sizes
}

fn rpm_sizes(names: &[String]) -> u64 {
    if names.is_empty() {
        return 0;
    }
    let mut args: Vec<&str> = vec!["-q", "--qf", "%{SIZE}\n"];
    args.extend(names.iter().map(String::as_str));
    stdout_of("rpm", &args)
        .map(|t| t.lines().filter_map(|l| l.trim().parse::<u64>().ok()).sum())
        .unwrap_or(0)
}

fn pacman_sizes(names: &[String]) -> u64 {
    if names.is_empty() {
        return 0;
    }
    let mut args: Vec<&str> = vec!["-Qi"];
    args.extend(names.iter().map(String::as_str));
    stdout_of("pacman", &args)
        .map(|t| {
            t.lines()
                .filter(|l| l.starts_with("Installed Size"))
                .filter_map(|l| l.split_once(':').map(|(_, v)| v.trim().to_string()))
                .filter_map(|v| parse_spaced_size(&v, false))
                .sum()
        })
        .unwrap_or(0)
}

fn step(parts: &[&str]) -> Vec<String> {
    parts.iter().map(|s| s.to_string()).collect()
}

fn step_with(prefix: &[&str], rest: &[String]) -> Vec<String> {
    let mut v = step(prefix);
    v.extend(rest.iter().cloned());
    v
}

fn package_plan(names: Vec<String>, bytes: u64, steps: Vec<Vec<String>>) -> Plan {
    if names.is_empty() {
        return Plan::empty();
    }
    Plan {
        bytes,
        files: names.len() as u64,
        entries: names,
        steps,
    }
}

fn journal_usage() -> Option<u64> {
    let text = stdout_of("journalctl", &["--disk-usage"])?;
    let after = text.split("take up").nth(1)?;
    parse_compact_size(after.split_whitespace().next()?, false)
}

fn journal_files() -> Vec<(PathBuf, std::fs::Metadata)> {
    ["/var/log/journal", "/run/log/journal"]
        .iter()
        .flat_map(|d| {
            walkdir::WalkDir::new(d)
                .follow_links(false)
                .into_iter()
                .filter_map(Result::ok)
        })
        .filter(|e| e.file_type().is_file())
        .filter_map(|e| e.metadata().ok().map(|m| (e.into_path(), m)))
        .collect()
}

fn plan_journal() -> Result<Plan, &'static str> {
    if !command_exists("journalctl") {
        return Err("missing");
    }
    let usage = journal_usage().ok_or("unsupported")?;
    let bytes = usage.saturating_sub(JOURNAL_KEEP_BYTES);
    if bytes <= JOURNAL_SLACK_BYTES {
        return Ok(Plan::empty());
    }
    let mut archived: Vec<(std::time::SystemTime, u64)> = journal_files()
        .into_iter()
        .filter(|(path, _)| {
            let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
            name.contains('@') || name.ends_with('~')
        })
        .map(|(_, meta)| (meta.modified().unwrap_or(std::time::UNIX_EPOCH), meta.len()))
        .collect();
    archived.sort_by_key(|(t, _)| *t);
    let mut files = 0u64;
    let mut sum = 0u64;
    for (_, len) in archived {
        if sum >= bytes {
            break;
        }
        sum += len;
        files += 1;
    }
    let arg = format!("--vacuum-size={}M", JOURNAL_KEEP_BYTES / 1024 / 1024);
    Ok(Plan {
        bytes,
        files: files.max(1),
        entries: vec![format!("journalctl {}", arg)],
        steps: vec![
            vec!["journalctl".to_string(), "--rotate".to_string()],
            vec!["journalctl".to_string(), arg],
        ],
    })
}

fn plan_orphans() -> Result<Plan, &'static str> {
    match package_manager() {
        Some("apt") => {
            let text =
                stdout_of("apt-get", &["-s", "autoremove", "--purge"]).ok_or("unsupported")?;
            let names: Vec<String> = text
                .lines()
                .filter(|l| l.starts_with("Purg ") || l.starts_with("Remv "))
                .filter_map(|l| l.split_whitespace().nth(1))
                .map(|n| n.split(':').next().unwrap_or(n).to_string())
                .collect();
            let bytes = dpkg_sizes(&names).values().sum();
            Ok(package_plan(
                names,
                bytes,
                vec![step(&["apt-get", "autoremove", "--purge", "-y"])],
            ))
        }
        Some("dnf") => {
            let text = stdout_of(
                "dnf",
                &["-q", "repoquery", "--unneeded", "--qf", "%{name}\n"],
            )
            .unwrap_or_default();
            let mut seen = HashSet::new();
            let names: Vec<String> = text
                .lines()
                .map(str::trim)
                .filter(|l| !l.is_empty() && !l.contains(' '))
                .filter(|l| seen.insert(l.to_string()))
                .map(str::to_string)
                .collect();
            let bytes = rpm_sizes(&names);
            Ok(package_plan(
                names,
                bytes,
                vec![step(&["dnf", "autoremove", "-y"])],
            ))
        }
        Some("pacman") => {
            let text = stdout_of("pacman", &["-Qtdq"]).unwrap_or_default();
            let names: Vec<String> = text
                .lines()
                .map(str::trim)
                .filter(|l| !l.is_empty())
                .map(str::to_string)
                .collect();
            let steps = vec![step_with(&["pacman", "-Rns", "--noconfirm"], &names)];
            let mut args: Vec<&str> = vec!["-Rnsp", "--print-format", "%n"];
            args.extend(names.iter().map(String::as_str));
            let cascade: Vec<String> = if names.is_empty() {
                Vec::new()
            } else {
                stdout_ok("pacman", &args)
                    .map(|t| t.lines().map(str::trim).filter(|l| !l.is_empty()).map(str::to_string).collect())
                    .unwrap_or_default()
            };
            let all = if cascade.len() >= names.len() { cascade } else { names };
            let bytes = pacman_sizes(&all);
            Ok(package_plan(all, bytes, steps))
        }
        Some(_) => Err("unsupported"),
        None => Err("missing"),
    }
}

fn plan_residual_config() -> Result<Plan, &'static str> {
    if package_manager() != Some("apt") {
        return Err("unsupported");
    }
    let text = stdout_of("dpkg-query", &["-W", "-f=${db:Status-Abbrev}|${Package}\n"])
        .ok_or("unsupported")?;
    let names: Vec<String> = text
        .lines()
        .filter_map(|l| l.split_once('|'))
        .filter(|(status, _)| status.trim() == "rc")
        .map(|(_, name)| name.trim().to_string())
        .collect();
    if names.is_empty() {
        return Ok(Plan::empty());
    }
    let mut args: Vec<&str> = vec!["-W", "-f=${Conffiles}\n"];
    args.extend(names.iter().map(String::as_str));
    let bytes = stdout_of("dpkg-query", &args)
        .map(|t| {
            t.lines()
                .filter_map(|l| l.split_whitespace().next())
                .filter(|p| p.starts_with('/'))
                .filter_map(|p| std::fs::symlink_metadata(p).ok())
                .map(|m| m.len())
                .sum()
        })
        .unwrap_or(0);
    let steps = vec![step_with(&["dpkg", "--purge"], &names)];
    Ok(package_plan(names, bytes, steps))
}

fn plan_old_kernels() -> Result<Plan, &'static str> {
    let running = running_kernel().ok_or("unsupported")?;
    match package_manager() {
        Some("apt") => {
            let text = stdout_of(
                "dpkg-query",
                &[
                    "-W",
                    "-f=${db:Status-Abbrev}|${Package}|${Installed-Size}\n",
                    "linux-image-*",
                    "linux-modules-*",
                    "linux-headers-*",
                ],
            )
            .unwrap_or_default();
            let mut installed: Vec<(String, u64)> = Vec::new();
            for line in text.lines() {
                let fields: Vec<&str> = line.split('|').collect();
                if fields.len() == 3 && fields[0].trim() == "ii" {
                    let kib: u64 = fields[2].trim().parse().unwrap_or(0);
                    installed.push((fields[1].trim().to_string(), kib * 1024));
                }
            }
            let mut versions: Vec<String> = installed
                .iter()
                .filter_map(|(n, _)| {
                    n.strip_prefix("linux-image-unsigned-")
                        .or_else(|| n.strip_prefix("linux-image-"))
                })
                .filter(|v| {
                    v.chars()
                        .next()
                        .map(|c| c.is_ascii_digit())
                        .unwrap_or(false)
                })
                .map(str::to_string)
                .collect();
            versions.sort_by(|a, b| version_cmp(a, b));
            versions.dedup();
            if !versions.contains(&running) {
                return Err("unsupported");
            }
            let mut keep: HashSet<String> = HashSet::new();
            keep.insert(running.clone());
            let mut newest: HashMap<String, String> = HashMap::new();
            for v in &versions {
                let flavour = v.splitn(3, '-').nth(2).unwrap_or("").to_string();
                newest.insert(flavour, v.clone());
            }
            keep.extend(newest.into_values());
            let remove: HashSet<String> = versions
                .into_iter()
                .filter(|v| !keep.contains(v))
                .collect();
            let shared_with_kept = |v: &str| keep.iter().any(|k| k == v || k.starts_with(&format!("{}-", v)));
            let prefixes = [
                "linux-image-",
                "linux-image-unsigned-",
                "linux-modules-",
                "linux-modules-extra-",
                "linux-headers-",
            ];
            let mut names = Vec::new();
            let mut bytes = 0;
            for (name, size) in &installed {
                let matches = prefixes.iter().any(|p| {
                    name.strip_prefix(p)
                        .map(|v| {
                            remove
                                .iter()
                                .any(|r| r == v || r.starts_with(&format!("{}-", v)))
                                && !shared_with_kept(v)
                        })
                        .unwrap_or(false)
                });
                if matches {
                    names.push(name.clone());
                    bytes += size;
                }
            }
            let steps = vec![step_with(&["apt-get", "purge", "-y"], &names)];
            Ok(package_plan(names, bytes, steps))
        }
        Some("dnf") => {
            let text = stdout_of(
                "rpm",
                &[
                    "-q",
                    "--qf",
                    "%{NAME}|%{VERSION}-%{RELEASE}.%{ARCH}|%{SIZE}\n",
                    "kernel",
                    "kernel-core",
                    "kernel-modules",
                    "kernel-modules-core",
                    "kernel-modules-extra",
                ],
            )
            .unwrap_or_default();
            let rows: Vec<(String, String, u64)> = text
                .lines()
                .filter_map(|l| {
                    let f: Vec<&str> = l.split('|').collect();
                    (f.len() == 3).then(|| {
                        (
                            f[0].to_string(),
                            f[1].to_string(),
                            f[2].trim().parse().unwrap_or(0),
                        )
                    })
                })
                .collect();
            let mut versions: Vec<String> = rows
                .iter()
                .filter(|(n, _, _)| n == "kernel-core" || n == "kernel")
                .map(|(_, v, _)| v.clone())
                .collect();
            versions.sort_by(|a, b| version_cmp(a, b));
            versions.dedup();
            if !versions.contains(&running) {
                return Err("unsupported");
            }
            let newest = versions.last().cloned().unwrap_or_default();
            let mut names = Vec::new();
            let mut bytes = 0;
            for (name, vra, size) in &rows {
                if *vra != running && *vra != newest {
                    names.push(format!("{}-{}", name, vra));
                    bytes += size;
                }
            }
            let steps = vec![step_with(&["dnf", "remove", "-y"], &names)];
            Ok(package_plan(names, bytes, steps))
        }
        Some("pacman") => plan_leftover_modules(&running),
        Some("zypper") => plan_zypper_kernels(),
        Some(_) => Err("unsupported"),
        None => Err("missing"),
    }
}

const MODULES_ROOT: &str = "/usr/lib/modules";

fn plan_leftover_modules(running: &str) -> Result<Plan, &'static str> {
    let entries = std::fs::read_dir(MODULES_ROOT).map_err(|_| "missing")?;
    let mut entries_out = Vec::new();
    let mut steps = Vec::new();
    let mut bytes = 0;
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        let is_dir = entry.file_type().map(|t| t.is_dir()).unwrap_or(false);
        let version_like = name.starts_with(|c: char| c.is_ascii_digit())
            && name.contains('.')
            && name.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-+".contains(&b));
        if !is_dir || !version_like || name == running {
            continue;
        }
        let path = format!("{}/{}", MODULES_ROOT, name);
        let owned = super::run(command("pacman").args(["-Qoq", &path]), super::PROBE_SECS, None)
            .map(|o| o.status.success())
            .unwrap_or(true);
        if owned {
            continue;
        }
        bytes += walkdir::WalkDir::new(&path)
            .follow_links(false)
            .same_file_system(true)
            .into_iter()
            .filter_map(Result::ok)
            .filter(|e| e.file_type().is_file())
            .filter_map(|e| e.metadata().ok())
            .map(|m| m.len())
            .sum::<u64>();
        entries_out.push(path.clone());
        steps.push(vec!["rm".to_string(), "-rf".to_string(), "--one-file-system".to_string(), "--".to_string(), path]);
    }
    let files = entries_out.len() as u64;
    Ok(Plan {
        bytes,
        files,
        entries: entries_out,
        steps,
    })
}

fn plan_zypper_kernels() -> Result<Plan, &'static str> {
    let text = stdout_of("zypper", &["--non-interactive", "purge-kernels", "--dry-run"]).ok_or("unsupported")?;
    let mut names = Vec::new();
    let mut listing = false;
    for line in text.lines() {
        if line.contains("going to be REMOVED") {
            listing = true;
            continue;
        }
        if listing {
            if line.trim().is_empty() {
                if !names.is_empty() {
                    break;
                }
                continue;
            }
            if !line.starts_with(' ') {
                break;
            }
            names.extend(line.split_whitespace().map(str::to_string));
        }
    }
    let bytes = rpm_sizes(&names);
    let steps = vec![step(&["zypper", "--non-interactive", "purge-kernels"])];
    Ok(package_plan(names, bytes, steps))
}

fn plan_snap_revisions() -> Result<Plan, &'static str> {
    if !command_exists("snap") {
        return Err("missing");
    }
    let text = stdout_ok("snap", &["list", "--all"]).map_err(|_| "stopped")?;
    let mut entries = Vec::new();
    let mut steps = Vec::new();
    let mut bytes = 0;
    for line in text.lines().skip(1) {
        let cols: Vec<&str> = line.split_whitespace().collect();
        if cols.len() < 4
            || !cols
                .last()
                .map(|n| n.split(',').any(|x| x == "disabled"))
                .unwrap_or(false)
        {
            continue;
        }
        let (name, rev) = (cols[0], cols[2]);
        if !rev.chars().all(|c| c.is_ascii_digit() || c == 'x') {
            continue;
        }
        bytes += std::fs::metadata(format!("/var/lib/snapd/snaps/{}_{}.snap", name, rev))
            .map(|m| m.len())
            .unwrap_or(0);
        entries.push(format!("{} (revision {})", name, rev));
        steps.push(vec![
            "snap".to_string(),
            "remove".to_string(),
            name.to_string(),
            format!("--revision={}", rev),
        ]);
    }
    let files = entries.len() as u64;
    Ok(Plan {
        bytes,
        files,
        entries,
        steps,
    })
}

fn flatpak_flag(part: Part) -> &'static str {
    if part == Part::User {
        "--user"
    } else {
        "--system"
    }
}

pub fn parse_flatpak_unused(text: &str) -> Vec<(String, String)> {
    text.lines()
        .filter_map(|line| {
            let mut tokens = line.split_whitespace();
            let index = tokens.next()?;
            let numbered = index.ends_with('.')
                && index[..index.len() - 1].chars().all(|c| c.is_ascii_digit())
                && index.len() > 1;
            if !numbered {
                return None;
            }
            let id = tokens.next()?.to_string();
            let branch = tokens.next().unwrap_or("").to_string();
            Some((id, branch))
        })
        .collect()
}

pub fn parse_flatpak_sizes(text: &str) -> HashMap<(String, String), u64> {
    let mut sizes = HashMap::new();
    for line in text.lines() {
        let (id, branch, size) = if line.contains('\t') {
            let f: Vec<&str> = line.split('\t').map(str::trim).collect();
            if f.len() < 3 {
                continue;
            }
            (f[0].to_string(), f[1].to_string(), f[2..].join(" "))
        } else {
            let f: Vec<&str> = line.split_whitespace().collect();
            if f.len() < 3 {
                continue;
            }
            (f[0].to_string(), f[1].to_string(), f[2..].join(" "))
        };
        if let Some(bytes) = parse_spaced_size(&size, true) {
            sizes.insert((id, branch), bytes);
        }
    }
    sizes
}

fn plan_flatpak(part: Part) -> Result<Plan, &'static str> {
    if !command_exists("flatpak") {
        return Err("missing");
    }
    let flag = flatpak_flag(part);
    let out = super::run(
        command("flatpak").args(["uninstall", "--unused", flag]),
        super::PROBE_SECS,
        Some(b"n\n"),
    )
    .map_err(|_| "unsupported")?;
    let mut text = String::from_utf8_lossy(&out.stdout).to_string();
    text.push_str(&String::from_utf8_lossy(&out.stderr));
    let unused = parse_flatpak_unused(&text);
    if unused.is_empty() {
        return Ok(Plan::empty());
    }
    let sizes = stdout_of(
        "flatpak",
        &[
            "list",
            "--runtime",
            "--columns=application,branch,size",
            flag,
        ],
    )
    .map(|t| parse_flatpak_sizes(&t))
    .unwrap_or_default();
    let bytes = unused
        .iter()
        .map(|key| sizes.get(key).copied().unwrap_or(0))
        .sum();
    let entries = unused
        .iter()
        .map(|(id, branch)| format!("{}//{}", id, branch))
        .collect::<Vec<_>>();
    Ok(Plan {
        bytes,
        files: entries.len() as u64,
        entries,
        steps: vec![step(&[
            "flatpak",
            "uninstall",
            "--unused",
            "-y",
            "--noninteractive",
            flag,
        ])],
    })
}

fn container_engine() -> Option<&'static str> {
    if command_exists("docker") {
        Some("docker")
    } else if command_exists("podman") {
        Some("podman")
    } else {
        None
    }
}

fn dangling_images(engine: &str) -> u64 {
    stdout_of(
        engine,
        &[
            "images",
            "--filter",
            "dangling=true",
            "--format",
            "{{.Size}}",
        ],
    )
    .map(|t| t.lines().filter_map(|l| parse_spaced_size(l, true)).sum())
    .unwrap_or(0)
}

fn plan_containers() -> Result<Plan, &'static str> {
    let engine = container_engine().ok_or("missing")?;
    let out = super::run(
        command(engine).args(["system", "df", "--format", "{{.Type}}|{{.Reclaimable}}"]),
        super::PROBE_SECS,
        None,
    )
    .map_err(|e| {
        if e.kind() == std::io::ErrorKind::TimedOut {
            "stopped"
        } else {
            "unsupported"
        }
    })?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr).to_lowercase();
        return Err(if err.contains("permission denied") {
            "nogroup"
        } else if err.contains("cannot connect")
            || err.contains("daemon running")
            || err.contains("no such file")
        {
            "stopped"
        } else {
            "unsupported"
        });
    }
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    let mut bytes = 0;
    let mut entries = Vec::new();
    for line in text.lines() {
        let Some((kind, reclaimable)) = line.split_once('|') else {
            continue;
        };
        let kind_lower = kind.to_lowercase();
        if kind_lower.contains("volume") {
            continue;
        }
        let size = if kind_lower.contains("image") {
            dangling_images(engine)
        } else {
            reclaimable
                .split_whitespace()
                .next()
                .and_then(|t| parse_compact_size(t, true))
                .unwrap_or(0)
        };
        if size > 0 {
            bytes += size;
            entries.push(format!("{}: {}", kind.trim(), super::human_size(size)));
        }
    }
    if bytes == 0 {
        return Ok(Plan::empty());
    }
    Ok(Plan {
        bytes,
        files: entries.len() as u64,
        entries,
        steps: vec![step(&[engine, "system", "prune", "-f"])],
    })
}

pub fn has_resolved() -> bool {
    command_exists("resolvectl") && Path::new("/run/systemd/resolve").exists()
}

pub fn dns_cache_size(stats: &str) -> Option<u64> {
    stats.lines().find_map(|l| {
        let (k, v) = l.split_once(':')?;
        (k.trim() == "Current Cache Size").then(|| v.trim().parse().ok()).flatten()
    })
}

fn plan_dns_cache() -> Result<Plan, &'static str> {
    if !has_resolved() {
        return Err("missing");
    }
    let text = stdout_ok("resolvectl", &["statistics"]).map_err(|_| "stopped")?;
    let size = dns_cache_size(&text).unwrap_or(0);
    if size == 0 {
        return Ok(Plan::empty());
    }
    Ok(Plan {
        bytes: 0,
        files: size,
        entries: vec![format!("{} cached DNS entries", size)],
        steps: vec![step(&["resolvectl", "flush-caches"])],
    })
}

fn plan_print_queue() -> Result<Plan, &'static str> {
    if !command_exists("lpstat") || !command_exists("cancel") {
        return Err("missing");
    }
    let text = stdout_ok("lpstat", &["-o"]).map_err(|_| "stopped")?;
    let jobs: Vec<String> = text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(str::to_string)
        .collect();
    if jobs.is_empty() {
        return Ok(Plan::empty());
    }
    let bytes = std::fs::read_dir("/var/spool/cups")
        .map(|d| {
            d.flatten()
                .filter(|e| e.file_name().to_string_lossy().starts_with('d'))
                .filter_map(|e| e.metadata().ok())
                .filter(|m| m.is_file())
                .map(|m| m.len())
                .sum()
        })
        .unwrap_or(0);
    Ok(Plan {
        bytes,
        files: jobs.len() as u64,
        entries: jobs,
        steps: vec![step(&["cancel", "-a", "-x"])],
    })
}

fn plan(kind: Kind, part: Part) -> Result<Plan, &'static str> {
    if part == Part::System && !is_root() {
        return Err("denied");
    }
    match kind {
        Kind::Journal => plan_journal(),
        Kind::Orphans => plan_orphans(),
        Kind::ResidualConfig => plan_residual_config(),
        Kind::OldKernels => plan_old_kernels(),
        Kind::SnapRevisions => plan_snap_revisions(),
        Kind::FlatpakUnused => plan_flatpak(part),
        Kind::Containers => plan_containers(),
        Kind::PrintQueue => plan_print_queue(),
        Kind::DnsCache => plan_dns_cache(),
    }
}

fn run_steps(steps: &[Vec<String>]) -> (usize, Vec<String>) {
    let mut failed = 0;
    let mut log = Vec::new();
    for s in steps {
        let Some((program, args)) = s.split_first() else {
            continue;
        };
        match super::run(command(program).args(args), super::ACTION_SECS, None) {
            Ok(out) if out.status.success() => {}
            Ok(out) => {
                failed += 1;
                log.push(format!(
                    "{}\n{}",
                    String::from_utf8_lossy(&out.stderr).trim(),
                    String::from_utf8_lossy(&out.stdout).trim()
                ));
            }
            Err(e) => {
                failed += 1;
                log.push(e.to_string());
            }
        }
    }
    (failed, log)
}

fn run_part(id: &str, kind: Kind, part: Part, dry_run: Option<bool>) -> ItemResult {
    let before = match plan(kind, part) {
        Ok(p) => p,
        Err(code) => return ItemResult::with_error(id, code),
    };
    let mut r = ItemResult::new(id);
    match dry_run {
        None => {
            r.bytes = before.bytes;
            r.files = before.files;
        }
        Some(true) => {
            r.bytes = before.bytes;
            r.files = before.files;
            for s in &before.steps {
                if r.paths.len() < MAX_LISTED {
                    r.paths.push(format!("$ {}", s.join(" ")));
                }
            }
            let room = MAX_LISTED.saturating_sub(r.paths.len());
            r.paths.extend(before.entries.iter().take(room).map(|e| format!("  {}", e)));
        }
        Some(false) => {
            if before.files == 0 {
                return r;
            }
            let journal_before: Vec<PathBuf> = if kind == Kind::Journal {
                journal_files().into_iter().map(|(p, _)| p).collect()
            } else {
                Vec::new()
            };
            let (failed_steps, log) = run_steps(&before.steps);
            let after = plan(kind, part).unwrap_or_else(|_| Plan::empty());
            r.bytes = before.bytes.saturating_sub(after.bytes);
            r.files = if kind == Kind::Journal {
                journal_before.iter().filter(|p| !p.exists()).count() as u64
            } else {
                before.files.saturating_sub(after.files)
            };
            let leftover = if kind == Kind::Containers {
                0
            } else {
                after.files
            };
            if failed_steps > 0 || leftover > 0 {
                r.failed = leftover.max(failed_steps as u64);
                let locked = log.iter().any(|l| {
                    let l = l.to_lowercase();
                    l.contains("could not get lock")
                        || l.contains("unable to lock")
                        || l.contains("database is locked")
                        || l.contains("waiting for cache lock")
                        || l.contains("unable to acquire")
                        || l.contains("another snap change")
                });
                let code = if locked {
                    "busy"
                } else if is_root() || part == Part::User {
                    "unsupported"
                } else {
                    "denied"
                };
                if r.files == 0 {
                    r.error = Some(code.to_string());
                } else {
                    r.failure = Some(code.to_string());
                }
            }
        }
    }
    r
}

pub fn scan(id: &str, kind: Kind, scope: Scope) -> Option<ItemResult> {
    kind.parts(scope)
        .into_iter()
        .map(|p| Some(run_part(id, kind, p, None)))
        .fold(None, merge_results)
}

pub fn clean(id: &str, kind: Kind, scope: Scope, dry_run: bool) -> Option<ItemResult> {
    kind.parts(scope)
        .into_iter()
        .map(|p| Some(run_part(id, kind, p, Some(dry_run))))
        .fold(None, merge_results)
}

pub fn has_snap() -> bool {
    command_exists("snap") && Path::new("/var/lib/snapd").exists()
}

pub fn has_flatpak() -> bool {
    command_exists("flatpak")
}

pub fn has_containers() -> bool {
    container_engine().is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_compare_numerically() {
        assert_eq!(version_cmp("6.10.0", "6.9.0"), Ordering::Greater);
        assert_eq!(version_cmp("6.8.0-45-generic", "6.8.0-100-generic"), Ordering::Less);
        assert_eq!(version_cmp("6.8.0", "6.8.0"), Ordering::Equal);
        assert_eq!(version_cmp("6.8", "6.8.0"), Ordering::Less);
        assert_eq!(version_cmp("007", "7"), Ordering::Equal);
    }

    #[test]
    fn sizes_parse() {
        assert_eq!(parse_compact_size("1.5GB", true), Some(1_500_000_000));
        assert_eq!(parse_compact_size("2K", false), Some(2048));
        assert_eq!(parse_compact_size("120M.", false), Some(120 * 1024 * 1024));
        assert_eq!(parse_compact_size("abc", false), None);
        assert_eq!(parse_spaced_size("3.0 MiB", false), Some(3 * 1024 * 1024));
        assert_eq!(parse_spaced_size("10 parsecs", false), None);
    }

    #[test]
    fn flatpak_unused_listing() {
        let text = "\n        ID                                   Branch\n 1.     org.freedesktop.Platform.GL.default  23.08\n 2.     org.gnome.Platform                   45\n\nProceed with these changes? [Y/n]: n\n";
        let list = parse_flatpak_unused(text);
        assert_eq!(list, vec![
            ("org.freedesktop.Platform.GL.default".to_string(), "23.08".to_string()),
            ("org.gnome.Platform".to_string(), "45".to_string()),
        ]);
    }

    #[test]
    fn flatpak_sizes() {
        let sizes = parse_flatpak_sizes("org.gnome.Platform\t45\t1.2 GB\norg.kde.Platform 6.6 800.5 MB\nbroken line\n");
        assert_eq!(sizes.get(&("org.gnome.Platform".to_string(), "45".to_string())), Some(&1_200_000_000));
        assert_eq!(sizes.get(&("org.kde.Platform".to_string(), "6.6".to_string())), Some(&800_500_000));
        assert_eq!(sizes.len(), 2);
    }
}
