use super::cleaner::{self, CleanOptions, SYSTEM_BACKUP_ROOT};
use super::tools::{self, ToolResult};
use super::{is_root, scanner, ItemResult, Scope};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

pub const HELPER_FLAG: &str = "--elevated-helper";
const READY: &str = "hans-helper-ready";
const CANCEL_LINE: &str = "{\"op\":\"cancel\"}";

#[derive(Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum Request {
    Ping,
    Scan {
        ids: Vec<String>,
        excludes: Vec<PathBuf>,
        #[serde(default)]
        keep_locales: Vec<String>,
    },
    Clean {
        ids: Vec<String>,
        excludes: Vec<PathBuf>,
        dry_run: bool,
        protect: bool,
        backup: bool,
        #[serde(default)]
        keep_locales: Vec<String>,
        #[serde(default)]
        overwrite: bool,
        #[serde(default)]
        backup_id: Option<String>,
    },
    Tool {
        id: String,
    },
    ListBackups,
    RemoveLeftovers {
        paths: Vec<String>,
    },
    ServiceAction {
        name: String,
        action: String,
    },
    RemovePackage {
        kind: String,
        name: String,
        user: bool,
    },
    SetRepo {
        id: String,
        enabled: bool,
    },
    EndProcess {
        pid: u32,
        force: bool,
    },
    HostsAdd {
        ip: String,
        names: String,
        comment: String,
    },
    HostsSet {
        line: usize,
        expect: String,
        enabled: bool,
    },
    HostsRemove {
        line: usize,
        expect: String,
    },
    FileSearch {
        query: super::filesearch::Query,
    },
    Restore {
        name: String,
    },
}

#[derive(Serialize, Deserialize)]
pub struct Response {
    pub ok: Option<Value>,
    pub err: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct RemoteBackup {
    pub name: String,
    pub created: u64,
    pub bytes: u64,
}

fn to_value<T: Serialize>(r: Result<T, String>) -> Response {
    match r.and_then(|v| serde_json::to_value(v).map_err(|e| e.to_string())) {
        Ok(v) => Response {
            ok: Some(v),
            err: None,
        },
        Err(e) => Response {
            ok: None,
            err: Some(e),
        },
    }
}

fn handle(req: Request) -> Response {
    match req {
        Request::Ping => to_value(Ok(READY)),
        Request::Scan {
            ids,
            excludes,
            keep_locales,
        } => to_value(scanner::scan(&ids, Scope::System, excludes, &keep_locales)),
        Request::Clean {
            ids,
            excludes,
            dry_run,
            protect,
            backup,
            keep_locales,
            overwrite,
            backup_id,
        } => {
            let opts = CleanOptions {
                dry_run,
                protect,
                backup_root: backup.then(|| PathBuf::from(SYSTEM_BACKUP_ROOT)),
                excludes,
                keep_locales,
                overwrite,
                backup_id,
            };
            to_value(cleaner::clean(&ids, Scope::System, &opts))
        }
        Request::Tool { id } => to_value::<ToolResult>(match id.as_str() {
            "trim" => tools::trim(),
            "snapd-purge" => tools::purge_snapd(),
            _ => Err(format!("tool not allowed in helper: {}", id)),
        }),
        Request::RemoveLeftovers { paths } => to_value(super::leftovers::remove_system(&paths)),
        Request::ServiceAction { name, action } => to_value(super::startup::service_action(&name, &action, false)),
        Request::RemovePackage { kind, name, user } => to_value(super::packages::remove(&kind, &name, user)),
        Request::SetRepo { id, enabled } => to_value(super::packages::set_repo(&id, enabled)),
        Request::EndProcess { pid, force } => to_value(super::sysinfo::end_process(pid, force)),
        Request::HostsAdd { ip, names, comment } => to_value(super::hosts::add(&ip, &names, &comment)),
        Request::HostsSet { line, expect, enabled } => to_value(super::hosts::set_enabled(line, &expect, enabled)),
        Request::HostsRemove { line, expect } => to_value(super::hosts::remove(line, &expect)),
        Request::FileSearch { query } => to_value(super::filesearch::search(&query, Path::new("/root"))),
        Request::ListBackups => to_value(cleaner::list_backups(Path::new(SYSTEM_BACKUP_ROOT)).map(
            |list| {
                list.into_iter()
                    .map(|b| RemoteBackup {
                        name: b.name,
                        created: b.created,
                        bytes: b.bytes,
                    })
                    .collect::<Vec<_>>()
            },
        )),
        Request::Restore { name } => to_value(cleaner::restore_backup(
            Path::new(SYSTEM_BACKUP_ROOT),
            &name,
        )),
    }
}

fn with_progress(work: impl FnOnce() -> Response) -> Response {
    scanner::reset_live();
    let done = std::sync::Arc::new(AtomicBool::new(false));
    let flag = done.clone();
    let ticker = std::thread::spawn(move || {
        let mut last = (0, None);
        while !flag.load(Ordering::SeqCst) {
            std::thread::sleep(std::time::Duration::from_millis(PROGRESS_MS));
            let now = (scanner::live_files(), scanner::live_path());
            if now != last && !flag.load(Ordering::SeqCst) {
                let line = serde_json::json!({ "progress": now.0, "path": now.1 });
                last = now;
                let mut out = std::io::stdout().lock();
                let _ = writeln!(out, "{}", line).and_then(|_| out.flush());
            }
        }
    });
    let response = work();
    done.store(true, Ordering::SeqCst);
    let _ = ticker.join();
    response
}

pub const PROGRESS_MS: u64 = 150;

pub fn serve() -> i32 {
    if !is_root() {
        eprintln!("{} must run as root", HELPER_FLAG);
        return 1;
    }
    unsafe {
        libc::umask(0o022);
    }
    let mut stdout = std::io::stdout();
    if writeln!(stdout, "{}", READY)
        .and_then(|_| stdout.flush())
        .is_err()
    {
        return 1;
    }
    let (tx, rx) = std::sync::mpsc::channel::<String>();
    std::thread::spawn(move || {
        for line in std::io::stdin().lock().lines() {
            let Ok(line) = line else { break };
            if line.trim() == CANCEL_LINE {
                super::cancel_operation();
                super::filesearch::cancel();
                continue;
            }
            if tx.send(line).is_err() {
                break;
            }
        }
    });
    for line in rx {
        if line.trim().is_empty() {
            continue;
        }
        let response = match serde_json::from_str::<Request>(&line) {
            Ok(req @ (Request::Scan { .. } | Request::Clean { .. })) => with_progress(|| {
                super::begin_operation();
                handle(req)
            }),
            Ok(req) => handle(req),
            Err(e) => Response {
                ok: None,
                err: Some(format!("bad request: {}", e)),
            },
        };
        let text =
            serde_json::to_string(&response).unwrap_or_else(|_| "{\"err\":\"encode\"}".to_string());
        if writeln!(stdout, "{}", text)
            .and_then(|_| stdout.flush())
            .is_err()
        {
            break;
        }
    }
    0
}

struct Client {
    child: Child,
    stdout: BufReader<ChildStdout>,
}

static CLIENT: Mutex<Option<Client>> = Mutex::new(None);
static STDIN: Mutex<Option<ChildStdin>> = Mutex::new(None);

fn send_line(line: &str) -> bool {
    let mut stdin = STDIN.lock().unwrap_or_else(|e| e.into_inner());
    match stdin.as_mut() {
        Some(s) => writeln!(s, "{}", line).and_then(|_| s.flush()).is_ok(),
        None => false,
    }
}

pub fn send_cancel() {
    if active() {
        send_line(CANCEL_LINE);
    }
}
static ACTIVE: AtomicBool = AtomicBool::new(false);
static STARTING: Mutex<()> = Mutex::new(());

pub fn active() -> bool {
    ACTIVE.load(Ordering::SeqCst)
}

fn helper_program() -> Result<PathBuf, String> {
    std::env::current_exe().map_err(|e| format!("cannot locate the app binary: {}", e))
}

pub fn root_owned_chain(path: &Path) -> bool {
    use std::os::unix::fs::MetadataExt;
    let mut cur = Some(path);
    while let Some(p) = cur {
        match std::fs::symlink_metadata(p) {
            Ok(m) if m.uid() == 0 && m.mode() & 0o022 == 0 => {}
            _ => return false,
        }
        cur = p.parent();
    }
    true
}

pub fn safe_location() -> bool {
    cfg!(debug_assertions)
        || helper_program()
            .and_then(|p| std::fs::canonicalize(p).map_err(|e| e.to_string()))
            .map(|p| root_owned_chain(&p))
            .unwrap_or(false)
}

pub fn can_elevate() -> bool {
    super::command_exists("pkexec") && helper_program().is_ok() && safe_location()
}

pub fn start() -> Result<(), String> {
    let _starting = STARTING.lock().unwrap_or_else(|e| e.into_inner());
    if active() {
        return Ok(());
    }
    let pkexec = super::which("pkexec").ok_or("pkexec-missing")?;
    if !safe_location() {
        return Err("unsafe-location".to_string());
    }
    let program = std::fs::canonicalize(helper_program()?).map_err(|e| e.to_string())?;
    let mut child = std::process::Command::new(&pkexec)
        .arg(&program)
        .arg(HELPER_FLAG)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("cannot start pkexec: {}", e))?;
    let stdin = child.stdin.take().ok_or("helper stdin unavailable")?;
    let mut stdout = BufReader::new(child.stdout.take().ok_or("helper stdout unavailable")?);
    let mut ready = false;
    for _ in 0..64 {
        let mut line = String::new();
        if stdout.read_line(&mut line).unwrap_or(0) == 0 {
            break;
        }
        if line.trim() == READY {
            ready = true;
            break;
        }
    }
    if !ready {
        let mut err = String::new();
        if let Some(mut e) = child.stderr.take() {
            let _ = e.read_to_string(&mut err);
        }
        let status = child.wait().ok().and_then(|s| s.code());
        return Err(match status {
            Some(126) => "cancelled".to_string(),
            Some(127) if err.to_lowercase().contains("authentication agent") => {
                "no-agent".to_string()
            }
            Some(127) => "not-authorized".to_string(),
            _ if err.trim().is_empty() => "helper failed to start".to_string(),
            _ => err.trim().to_string(),
        });
    }
    if let Some(mut e) = child.stderr.take() {
        std::thread::spawn(move || {
            let mut sink = Vec::new();
            let _ = e.read_to_end(&mut sink);
        });
    }
    let mut guard = CLIENT.lock().unwrap_or_else(|e| e.into_inner());
    *guard = Some(Client { child, stdout });
    *STDIN.lock().unwrap_or_else(|e| e.into_inner()) = Some(stdin);
    ACTIVE.store(true, Ordering::SeqCst);
    Ok(())
}

pub fn stop() {
    ACTIVE.store(false, Ordering::SeqCst);
    {
        let mut guard = CLIENT.lock().unwrap_or_else(|e| e.into_inner());
        STDIN.lock().unwrap_or_else(|e| e.into_inner()).take();
        if let Some(mut c) = guard.take() {
            let _ = c.child.wait();
        }
    }
}

pub fn call(req: &Request) -> Result<Value, String> {
    call_with_progress(req, &|_, _| {})
}

fn progress_of(line: &str) -> Option<(u64, Option<PathBuf>)> {
    let line = line.trim();
    if !line.starts_with("{\"progress\":") {
        return None;
    }
    let v: Value = serde_json::from_str(line).ok()?;
    let files = v.get("progress")?.as_u64()?;
    let path = v.get("path").and_then(Value::as_str).map(PathBuf::from);
    Some((files, path))
}

pub fn call_with_progress(req: &Request, on_progress: &dyn Fn(u64, Option<PathBuf>)) -> Result<Value, String> {
    let mut guard = CLIENT.lock().unwrap_or_else(|e| e.into_inner());
    let client = guard.as_mut().ok_or("not-elevated")?;
    let line = serde_json::to_string(req).map_err(|e| e.to_string())?;
    let mut reply = String::new();
    let mut got = send_line(&line);
    while got {
        reply.clear();
        got = client.stdout.read_line(&mut reply).map(|n| n > 0).unwrap_or(false);
        match progress_of(&reply) {
            Some((n, path)) if got => on_progress(n, path),
            _ => break,
        }
    }
    if !got {
        ACTIVE.store(false, Ordering::SeqCst);
        STDIN.lock().unwrap_or_else(|e| e.into_inner()).take();
        if let Some(mut c) = guard.take() {
            let _ = c.child.kill();
            let _ = c.child.wait();
        }
        return Err("helper-lost".to_string());
    }
    let resp: Response =
        serde_json::from_str(&reply).map_err(|e| format!("bad helper reply: {}", e))?;
    match (resp.ok, resp.err) {
        (_, Some(e)) => Err(e),
        (Some(v), None) => Ok(v),
        (None, None) => Ok(Value::Null),
    }
}

pub fn call_items_with_progress(req: &Request, on_progress: &dyn Fn(u64, Option<PathBuf>)) -> Result<Vec<Option<ItemResult>>, String> {
    serde_json::from_value(call_with_progress(req, on_progress)?).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    #[test]
    fn only_root_owned_paths_are_trusted() {
        assert!(super::root_owned_chain(std::path::Path::new("/usr/bin")));
        assert!(!super::root_owned_chain(std::path::Path::new("/tmp")));
        let home = std::env::temp_dir().join(format!("hans-owner-{}", std::process::id()));
        std::fs::write(&home, b"x").unwrap();
        let trusted = super::root_owned_chain(&home);
        let _ = std::fs::remove_file(&home);
        assert!(!trusted);
    }

    #[test]
    fn progress_lines_are_told_apart_from_replies() {
        assert_eq!(super::progress_of("{\"progress\":42,\"path\":null}\n"), Some((42, None)));
        assert_eq!(
            super::progress_of("{\"progress\":7,\"path\":\"/var/cache/a b\\\"c\"}"),
            Some((7, Some(std::path::PathBuf::from("/var/cache/a b\"c"))))
        );
        assert_eq!(super::progress_of("{\"ok\":[],\"err\":null}\n"), None);
        assert_eq!(super::progress_of("{\"progress\":x}"), None);
    }

    #[test]
    fn a_unit_reply_counts_as_success() {
        let reply = serde_json::to_string(&super::to_value(Ok::<(), String>(()))).unwrap();
        let resp: super::Response = serde_json::from_str(&reply).unwrap();
        assert!(resp.ok.is_none() && resp.err.is_none());
    }
}
