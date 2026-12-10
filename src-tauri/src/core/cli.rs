use super::cleaner::{self, CleanOptions, SYSTEM_BACKUP_ROOT};
use super::{human_size, is_root, scanner, targets, ItemResult, Scope};
use std::io::{BufRead, IsTerminal, Write};
use std::path::PathBuf;

pub const CLI_FLAG: &str = "--cli";

const USAGE: &str = "Hans Cleaner command line

  hans-cleaner --cli list [--json]
      Scan every item and show what can be cleaned.
  hans-cleaner --cli preview ID... [--json]
      Show the files that would be removed. Nothing is changed.
  hans-cleaner --cli clean ID... [--backup] [--overwrite] [--yes] [--json]
      Clean the given items. Asks first unless --yes is given.
  hans-cleaner --cli shred FILE... [--yes]
      Overwrite and delete files so they cannot be recovered.
  hans-cleaner --cli wipe-free-space FOLDER [--yes]
      Fill the free space of that drive with random data, then release it.
  hans-cleaner --cli sysinfo
      Show information about this computer.
  hans-cleaner --cli help

Options:
  --preset            Use the items, excluded paths and kept cookies chosen in the app.
  --except ID,ID      Leave these items out. Can be given more than once.
  --debug-log FILE    Write a detailed log of the run to FILE.
  --version, -V       Show the version.

Run as your own user for the home folder items. Run with sudo for the system items.
Item ids are shown by the list command. Use all-safe instead of ids to clean every item
that is selected by default in the app.";

const NOT_BY_DEFAULT: &[&str] = &[
    "locales",
    "deep-backup",
    "browser-history",
    "browser-cookies",
    "browser-session",
    "browser-forms",
    "browser-passwords",
    "browser-sitedata",
    "shell-history",
    "activity-history",
    "grub-leftovers",
    "snapshots",
    "libvirt-images",
    "virtualbox",
    "samba-cache",
    "old-kernels",
    "kdump",
    "kdump-config",
    "external-trash",
    "docker",
    "flatpak-orphans",
];

struct Args {
    command: String,
    rest: Vec<String>,
    json: bool,
    yes: bool,
    backup: bool,
    overwrite: bool,
    preset: bool,
    except: Vec<String>,
    debug_log: Option<PathBuf>,
}

#[derive(serde::Serialize, serde::Deserialize, Default, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct Preset {
    pub targets: Vec<String>,
    pub exclude: Vec<String>,
    pub keep_locales: Vec<String>,
    pub keep_cookies: Vec<String>,
    pub overwrite: bool,
    pub backup: bool,
}

pub fn preset_path() -> Option<PathBuf> {
    super::custom::folder().and_then(|f| f.parent().map(|p| p.join("preset.json")))
}

pub fn save_preset(p: &Preset) -> Result<(), String> {
    let path = preset_path().ok_or("home directory not found")?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let text = serde_json::to_string_pretty(p).map_err(|e| e.to_string())?;
    if text.len() > 512 * 1024 {
        return Err("too large".to_string());
    }
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, text).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, &path).map_err(|e| e.to_string())
}

pub fn load_preset() -> Option<Preset> {
    let text = std::fs::read_to_string(preset_path()?).ok()?;
    serde_json::from_str(&text).ok()
}

fn parse(args: &[String]) -> Result<Args, String> {
    let mut out = Args {
        command: String::new(),
        rest: Vec::new(),
        json: false,
        yes: false,
        backup: false,
        overwrite: false,
        preset: false,
        except: Vec::new(),
        debug_log: None,
    };
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let (flag, inline) = match a.split_once('=') {
            Some((f, v)) if f.starts_with("--") => (f, Some(v.to_string())),
            _ => (a.as_str(), None),
        };
        let mut value = |name: &str| -> Result<String, String> {
            inline.clone().or_else(|| it.next().cloned()).filter(|v| !v.is_empty()).ok_or(format!("{} needs a value", name))
        };
        match flag {
            "--json" => out.json = true,
            "--yes" | "-y" => out.yes = true,
            "--backup" => out.backup = true,
            "--overwrite" => out.overwrite = true,
            "--preset" => out.preset = true,
            "--except" => out.except.extend(value("--except")?.split(',').map(|v| v.trim().to_string()).filter(|v| !v.is_empty())),
            "--debug-log" => out.debug_log = Some(PathBuf::from(value("--debug-log")?)),
            "--version" | "-V" => out.command = "version".to_string(),
            "--sysinfo" => out.command = "sysinfo".to_string(),
            "--help" | "-h" => out.command = "help".to_string(),
            other if other.starts_with("--") => return Err(format!("unknown option: {}", other)),
            other if out.command.is_empty() => out.command = other.to_string(),
            other => out.rest.push(other.to_string()),
        }
    }
    if out.command.is_empty() && out.preset {
        out.command = "help".to_string();
    }
    if out.command.is_empty() {
        out.command = "help".to_string();
    }
    Ok(out)
}

fn scope() -> Scope {
    if is_root() {
        Scope::System
    } else {
        Scope::Home
    }
}

fn all_ids() -> Vec<String> {
    let mut ids: Vec<String> = targets::ALL_IDS.iter().map(|s| s.to_string()).collect();
    ids.extend(super::custom::ids());
    ids
}

fn safe_ids() -> Vec<String> {
    all_ids()
        .into_iter()
        .filter(|id| !NOT_BY_DEFAULT.contains(&id.as_str()) && !id.starts_with("custom:bb-"))
        .collect()
}

fn resolve(args: &Args) -> Result<Vec<String>, String> {
    let known = all_ids();
    for id in &args.except {
        if !known.contains(id) {
            return Err(format!("unknown item: {} (see: hans-cleaner --cli list)", id));
        }
    }
    let ids = &args.rest;
    let chosen: Vec<String> = if args.preset && ids.is_empty() {
        let p = load_preset().ok_or("no saved selection yet: open the app once and choose items")?;
        p.targets.into_iter().filter(|id| known.contains(id)).collect()
    } else if ids.is_empty() {
        return Err("give at least one item id, all-safe or --preset".to_string());
    } else if ids.len() == 1 && ids[0] == "all-safe" {
        safe_ids()
    } else {
        for id in ids {
            if !known.contains(id) {
                return Err(format!("unknown item: {} (see: hans-cleaner --cli list)", id));
            }
        }
        ids.to_vec()
    };
    let out: Vec<String> = chosen.into_iter().filter(|id| !args.except.contains(id)).collect();
    if out.is_empty() {
        return Err("no items left to run".to_string());
    }
    Ok(out)
}

fn log_line(args: &Args, text: &str) {
    let Some(path) = &args.debug_log else { return };
    use std::io::Write as _;
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(f, "[{}] {}", stamp, text);
    }
}

fn log_results(args: &Args, results: &[Option<ItemResult>]) {
    for r in results.iter().flatten() {
        log_line(args, &format!(
            "{} bytes={} files={} failed={} error={:?} failure={:?}",
            r.id, r.bytes, r.files, r.failed, r.error, r.failure
        ));
        for p in r.paths.iter().take(50) {
            log_line(args, &format!("  {}", p));
        }
    }
}

fn sysinfo(args: &Args) -> i32 {
    let o = super::sysinfo::overview();
    if args.json {
        println!("{}", serde_json::to_string_pretty(&o).unwrap_or_default());
        return 0;
    }
    println!("Hans Cleaner {}", super::update::current());
    println!("{:<12}{}", "Host", o.hostname);
    println!("{:<12}{}", "System", o.os);
    println!("{:<12}{} {}", "Kernel", o.kernel, o.arch);
    println!("{:<12}{} {}", "Desktop", o.desktop, o.session);
    println!("{:<12}{} ({} threads)", "Processor", o.cpu_model, o.cpu_cores);
    for g in &o.gpu {
        println!("{:<12}{}", "Graphics", g);
    }
    println!("{:<12}{}", "Memory", human_size(o.mem_total));
    println!("{:<12}{}", "Swap", human_size(o.swap_total));
    println!("{:<12}{}", "Packages", o.packages.iter().map(|(k, n)| format!("{} {}", n, k)).collect::<Vec<_>>().join(", "));
    for d in &o.disks {
        println!("{:<12}{} {} {} / {}", "Drive", d.mount, d.fs, human_size(d.used), human_size(d.total));
    }
    println!("{:<12}{} s", "Uptime", o.uptime);
    println!("{:<12}{}", "Root", is_root());
    0
}

fn informational(code: &str) -> bool {
    matches!(code, "missing" | "unsupported" | "stopped" | "notimpl" | "protected" | "nobackup" | "busy")
}

fn status(r: &ItemResult) -> String {
    match (&r.error, &r.failure) {
        (Some(e), _) => match e.as_str() {
            "notimpl" => "manual".to_string(),
            "unsupported" => "n/a".to_string(),
            "stopped" => "off".to_string(),
            _ => e.clone(),
        },
        (None, Some(f)) => format!("partly: {}", f),
        _ => "ok".to_string(),
    }
}

fn print_table(results: &[ItemResult], with_paths: bool) {
    let width = results.iter().map(|r| r.id.len()).max().unwrap_or(4).max(4);
    println!("{:<width$}  {:>10}  {:>8}  STATUS", "ITEM", "SIZE", "FILES", width = width);
    for r in results {
        println!("{:<width$}  {:>10}  {:>8}  {}", r.id, human_size(r.bytes), r.files, status(r), width = width);
        if with_paths {
            for p in &r.paths {
                println!("{:width$}    {}", "", p, width = width);
            }
        }
    }
    let bytes: u64 = results.iter().map(|r| r.bytes).sum();
    let files: u64 = results.iter().map(|r| r.files).sum();
    println!("{:<width$}  {:>10}  {:>8}", "TOTAL", human_size(bytes), files, width = width);
}

fn print_json(results: &[ItemResult]) {
    let list: Vec<serde_json::Value> = results
        .iter()
        .map(|r| {
            serde_json::json!({
                "id": r.id, "bytes": r.bytes, "files": r.files, "error": r.error,
                "failed": r.failed, "failure": r.failure, "paths": r.paths,
            })
        })
        .collect();
    println!("{}", serde_json::Value::Array(list));
}

fn confirm(question: &str) -> bool {
    if !std::io::stdin().is_terminal() {
        eprintln!("{} Add --yes to confirm when running without a terminal.", question);
        return false;
    }
    print!("{} [y/N] ", question);
    let _ = std::io::stdout().flush();
    let mut line = String::new();
    if std::io::stdin().lock().read_line(&mut line).is_err() {
        return false;
    }
    matches!(line.trim().to_lowercase().as_str(), "y" | "yes" | "e" | "evet")
}

fn options(dry_run: bool, args: &Args) -> Result<CleanOptions, String> {
    let preset = if args.preset { load_preset() } else { None };
    let backup = args.backup || preset.as_ref().map(|p| p.backup).unwrap_or(false);
    if let Some(p) = &preset {
        super::browsers::set_keep_cookies(&p.keep_cookies);
    }
    let excludes = preset
        .as_ref()
        .and_then(|p| super::home_dir().map(|h| super::expand_excludes(&p.exclude, &h)))
        .unwrap_or_default();
    let keep_locales = preset.as_ref().map(|p| p.keep_locales.clone()).unwrap_or_default();
    let overwrite = args.overwrite || preset.as_ref().map(|p| p.overwrite && !p.backup).unwrap_or(false);
    let backup_root = if backup && !dry_run {
        Some(if is_root() { PathBuf::from(SYSTEM_BACKUP_ROOT) } else { cleaner::user_backup_root().ok_or("home folder not found")? })
    } else {
        None
    };
    Ok(CleanOptions {
        dry_run,
        protect: true,
        backup_root,
        excludes,
        keep_locales,
        overwrite,
        backup_id: None,
    })
}

fn report(results: Vec<Option<ItemResult>>, args: &Args, with_paths: bool) -> i32 {
    let results: Vec<ItemResult> = results.into_iter().flatten().collect();
    if args.json {
        print_json(&results);
    } else {
        print_table(&results, with_paths);
    }
    if results.iter().any(|r| r.failure.is_some() || r.error.as_deref().is_some_and(|e| !informational(e))) {
        2
    } else {
        0
    }
}

fn run_tool(result: Result<super::tools::ToolResult, String>) -> i32 {
    match result {
        Ok(r) => {
            if !r.output.trim().is_empty() {
                println!("{}", r.output.trim_end());
            }
            println!("{} · {} · {}", r.stats[0], r.stats[1], r.stats[2]);
            if r.stats.iter().any(|s| s == "partial") {
                2
            } else {
                0
            }
        }
        Err(e) => {
            eprintln!("{}", e);
            1
        }
    }
}

pub fn main(args: &[String]) -> i32 {
    let args = match parse(args) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("{}\n\n{}", e, USAGE);
            return 1;
        }
    };
    let progress = |_: u32| {};
    let outcome: Result<i32, String> = (|| match args.command.as_str() {
        "help" => {
            println!("{}", USAGE);
            Ok(0)
        }
        "version" => {
            println!("hans-cleaner {}", super::update::current());
            Ok(0)
        }
        "sysinfo" => Ok(sysinfo(&args)),
        "list" => {
            let ids = all_ids();
            let results = scanner::scan(&ids, scope(), Vec::new(), &[])?;
            let shown: Vec<Option<ItemResult>> = results
                .into_iter()
                .map(|r| r.filter(|r| r.error.as_deref() != Some("missing")))
                .collect();
            Ok(report(shown, &args, false))
        }
        "preview" => {
            let ids = resolve(&args)?;
            log_line(&args, &format!("preview {}", ids.join(",")));
            let results = cleaner::clean(&ids, scope(), &options(true, &args)?)?;
            log_results(&args, &results);
            Ok(report(results, &args, !args.json))
        }
        "clean" => {
            let ids = resolve(&args)?;
            log_line(&args, &format!("clean {} root={}", ids.join(","), is_root()));
            if !args.yes && !confirm(&format!("Clean {} item(s)?", ids.len())) {
                eprintln!("Nothing was changed.");
                return Ok(1);
            }
            let results = cleaner::clean(&ids, scope(), &options(false, &args)?)?;
            log_results(&args, &results);
            Ok(report(results, &args, false))
        }
        "shred" => {
            if args.rest.is_empty() {
                return Err("give at least one file".to_string());
            }
            if !args.yes && !confirm(&format!("Overwrite and delete {} item(s)? This cannot be undone.", args.rest.len())) {
                eprintln!("Nothing was changed.");
                return Ok(1);
            }
            let paths: Vec<String> = args
                .rest
                .iter()
                .map(|p| std::fs::canonicalize(p).map(|c| c.to_string_lossy().to_string()).unwrap_or_else(|_| p.clone()))
                .collect();
            Ok(run_tool(super::tools::shred(paths, &progress)))
        }
        "wipe-free-space" => {
            let [folder] = args.rest.as_slice() else {
                return Err("give exactly one folder".to_string());
            };
            if !args.yes && !confirm("Fill the free space of this drive with random data? This can take a long time.") {
                eprintln!("Nothing was changed.");
                return Ok(1);
            }
            let folder = std::fs::canonicalize(folder).map(|c| c.to_string_lossy().to_string()).unwrap_or_else(|_| folder.clone());
            Ok(run_tool(super::tools::wipe_free_space(Some(folder), &progress)))
        }
        other => Err(format!("unknown command: {}", other)),
    })();
    match outcome {
        Ok(code) => code,
        Err(e) => {
            log_line(&args, &format!("error: {}", e));
            eprintln!("{}\n\n{}", e, USAGE);
            1
        }
    }
}

#[cfg(test)]
mod default_tests {
    use super::safe_ids;

    #[test]
    fn all_safe_leaves_out_risky_items() {
        let ids = safe_ids();
        for risky in ["docker", "flatpak-orphans", "browser-passwords", "browser-cookies", "old-kernels", "snapshots"] {
            assert!(!ids.iter().any(|i| i == risky), "{}", risky);
        }
        assert!(ids.iter().any(|i| i == "thumbnails"));
    }
}
