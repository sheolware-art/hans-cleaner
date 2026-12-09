use crate::core::cleaner::{self, CleanOptions};
use crate::core::helper::{self, RemoteBackup, Request};
use crate::core::tools::{self, ToolResult};
use crate::core::trash::{self, TrashResult};
use crate::core::{
    expand_excludes, is_root, merge_results, scanner, system, targets, ItemResult, Scope,
};
use serde::Serialize;
use std::ffi::CString;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use tauri::{AppHandle, Emitter};

#[derive(Serialize)]
pub struct SystemInfo {
    pub is_root: bool,
    pub elevated: bool,
    pub uid: u32,
    pub can_elevate: bool,
    pub unsafe_location: bool,
    pub package_manager: Option<&'static str>,
    pub has_snap: bool,
    pub has_flatpak: bool,
    pub has_containers: bool,
    pub version: &'static str,
    pub locale: Option<String>,
    pub absent: Vec<&'static str>,
    pub custom: crate::core::custom::CustomInfo,
}

#[derive(Serialize)]
pub struct DiskUsage {
    pub total: u64,
    pub free: u64,
    pub used: u64,
}

#[derive(Serialize)]
pub struct BackupEntry {
    pub name: String,
    pub created: u64,
    pub bytes: u64,
    pub scope: &'static str,
}

async fn blocking<T, F>(f: F) -> Result<T, String>
where
    T: Send + 'static,
    F: FnOnce() -> Result<T, String> + Send + 'static,
{
    tauri::async_runtime::spawn_blocking(f)
        .await
        .map_err(|e| e.to_string())?
}

fn home() -> PathBuf {
    crate::core::home_dir()
        .and_then(|h| std::fs::canonicalize(&h).ok().or(Some(h)))
        .unwrap_or_else(|| PathBuf::from("/nonexistent"))
}

fn use_helper() -> bool {
    !is_root() && helper::active()
}

fn notify_lost(app: &AppHandle, err: &str) {
    if err == "helper-lost" {
        let _ = app.emit("privileges-lost", ());
    }
}

fn finalize(ids: &[String], results: Vec<Option<ItemResult>>) -> Vec<ItemResult> {
    let fallback = "missing";
    ids.iter()
        .zip(results)
        .map(|(id, r)| r.unwrap_or_else(|| ItemResult::with_error(id, fallback)))
        .collect()
}

fn merge_lists(a: Vec<Option<ItemResult>>, b: Vec<Option<ItemResult>>) -> Vec<Option<ItemResult>> {
    a.into_iter()
        .zip(b)
        .map(|(x, y)| merge_results(x, y))
        .collect()
}

fn system_locale() -> Option<String> {
    for key in ["LANGUAGE", "LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Ok(value) = std::env::var(key) {
            let first = value.split(':').next().unwrap_or("").trim();
            if !first.is_empty() && first != "C" && first != "POSIX" && !first.starts_with("C.") {
                return Some(first.to_string());
            }
        }
    }
    None
}

#[tauri::command]
pub fn get_system_info() -> SystemInfo {
    SystemInfo {
        is_root: is_root(),
        elevated: is_root() || helper::active(),
        uid: crate::core::uid(),
        can_elevate: helper::can_elevate(),
        unsafe_location: !helper::safe_location(),
        package_manager: system::package_manager(),
        has_snap: system::has_snap(),
        has_flatpak: system::has_flatpak(),
        has_containers: system::has_containers(),
        version: env!("CARGO_PKG_VERSION"),
        locale: system_locale(),
        absent: crate::core::guard::Guard::new(true)
            .map(|g| {
                targets::ALL_IDS
                    .iter()
                    .copied()
                    .filter(|id| !targets::present(id, &g))
                    .collect()
            })
            .unwrap_or_default(),
        custom: crate::core::custom::reload(),
    }
}

#[tauri::command]
pub fn get_disk_usage(path: Option<String>) -> Result<DiskUsage, String> {
    let target = path
        .or_else(|| crate::core::home_dir().map(|h| h.to_string_lossy().to_string()))
        .unwrap_or_else(|| "/".to_string());
    let c_path = CString::new(target).map_err(|e| e.to_string())?;
    unsafe {
        let mut st: libc::statvfs = std::mem::zeroed();
        if libc::statvfs(c_path.as_ptr(), &mut st) != 0 {
            return Err("statvfs failed".to_string());
        }
        let block = st.f_frsize as u64;
        let total = st.f_blocks as u64 * block;
        let free = st.f_bavail as u64 * block;
        Ok(DiskUsage {
            total,
            free,
            used: total.saturating_sub(free),
        })
    }
}

#[tauri::command]
pub async fn list_backups(app: AppHandle) -> Result<Vec<BackupEntry>, String> {
    blocking(move || {
        let mut out: Vec<BackupEntry> = Vec::new();
        if let Some(root) = cleaner::user_backup_root() {
            for b in cleaner::list_backups(&root)? {
                out.push(BackupEntry {
                    name: b.name,
                    created: b.created,
                    bytes: b.bytes,
                    scope: "user",
                });
            }
        }
        if use_helper() {
            match helper::call(&Request::ListBackups) {
                Ok(v) => {
                    let remote: Vec<RemoteBackup> =
                        serde_json::from_value(v).map_err(|e| e.to_string())?;
                    for b in remote {
                        out.push(BackupEntry {
                            name: b.name,
                            created: b.created,
                            bytes: b.bytes,
                            scope: "system",
                        });
                    }
                }
                Err(e) => notify_lost(&app, &e),
            }
        }
        out.sort_by_key(|b| std::cmp::Reverse(b.created));
        Ok(out)
    })
    .await
}

#[tauri::command]
pub async fn restore_backup(
    app: AppHandle,
    name: String,
    scope: Option<String>,
) -> Result<u32, String> {
    blocking(move || {
        if scope.as_deref() == Some("system") {
            if !use_helper() {
                return Err("Root access is needed to restore system files".to_string());
            }
            let v =
                helper::call(&Request::Restore { name }).inspect_err(|e| notify_lost(&app, e))?;
            return serde_json::from_value(v).map_err(|e| e.to_string());
        }
        let root =
            cleaner::user_backup_root().ok_or_else(|| "home directory not found".to_string())?;
        cleaner::restore_backup(&root, &name)
    })
    .await
}

#[tauri::command]
pub async fn request_privileges() -> Result<bool, String> {
    if is_root() {
        return Ok(true);
    }
    blocking(|| helper::start().map(|_| true)).await
}

#[tauri::command]
pub async fn drop_privileges() -> Result<bool, String> {
    if is_root() {
        return Err("running-as-root".to_string());
    }
    blocking(|| {
        helper::stop();
        Ok(false)
    })
    .await
}

static OPERATION: std::sync::Mutex<()> = std::sync::Mutex::new(());

struct Live {
    remote: Arc<AtomicU64>,
    remote_path: Arc<std::sync::Mutex<Option<PathBuf>>>,
    done: Arc<AtomicBool>,
    ticker: Option<std::thread::JoinHandle<()>>,
}

impl Live {
    fn start(app: &AppHandle, run: u64) -> Live {
        scanner::reset_live();
        let remote = Arc::new(AtomicU64::new(0));
        let remote_path = Arc::new(std::sync::Mutex::new(None));
        let done = Arc::new(AtomicBool::new(false));
        let ticker = {
            let (app, remote, remote_path, done) = (app.clone(), remote.clone(), remote_path.clone(), done.clone());
            let home = home();
            std::thread::spawn(move || {
                let mut last = (0, None);
                while !done.load(Ordering::SeqCst) {
                    std::thread::sleep(std::time::Duration::from_millis(helper::PROGRESS_MS));
                    let files = scanner::live_files() + remote.load(Ordering::Relaxed);
                    let path = remote_path.lock().ok().and_then(|p| p.clone()).or_else(scanner::live_path);
                    let now = (files, path);
                    if now != last && !done.load(Ordering::SeqCst) {
                        let shown = now.1.as_ref().map(|p| match p.strip_prefix(&home) {
                            Ok(rest) => format!("~/{}", rest.display()),
                            Err(_) => p.display().to_string(),
                        });
                        let _ = app.emit("op-progress", serde_json::json!({ "files": now.0, "run": run, "path": shown }));
                        last = now;
                    }
                }
            })
        };
        Live { remote, remote_path, done, ticker: Some(ticker) }
    }

    fn remote(&self, n: u64, path: Option<PathBuf>) {
        self.remote.store(n, Ordering::Relaxed);
        if path.is_some() {
            if let Ok(mut p) = self.remote_path.lock() {
                *p = path;
            }
        }
    }
}

impl Drop for Live {
    fn drop(&mut self) {
        self.done.store(true, Ordering::SeqCst);
        if let Some(t) = self.ticker.take() {
            let _ = t.join();
        }
    }
}

fn begin(app: &AppHandle, run: Option<u64>) -> (std::sync::MutexGuard<'static, ()>, Live) {
    let lock = OPERATION.lock().unwrap_or_else(|e| e.into_inner());
    crate::core::begin_operation();
    (lock, Live::start(app, run.unwrap_or(0)))
}

#[tauri::command]
pub fn cancel_operation() {
    crate::core::cancel_operation();
    helper::send_cancel();
}

const CACHE_WATCH: &[&str] = &[
    "browser-cache", "user-cache", "electron-apps", "thumbnails", "chat-apps", "ide-cache", "steam-shader",
    "npm", "pip", "cargo", "jvm-caches", "js-stores", "go-cargo-src", "conda-pkgs",
];

#[tauri::command]
pub async fn cache_sizes(exclude: Option<Vec<String>>) -> Result<Vec<(String, u64)>, String> {
    blocking(move || {
        let Ok(_lock) = OPERATION.try_lock() else { return Ok(Vec::new()) };
        crate::core::begin_operation();
        let ids: Vec<String> = CACHE_WATCH.iter().map(|s| s.to_string()).collect();
        let excludes = expand_excludes(&exclude.unwrap_or_default(), &home());
        let results = scanner::scan(&ids, Scope::Home, excludes, &[])?;
        Ok(results
            .into_iter()
            .flatten()
            .filter(|r| r.error.is_none() && r.bytes > 0)
            .map(|r| (r.id, r.bytes))
            .collect())
    })
    .await
}

#[tauri::command]
pub async fn scan_items(
    app: AppHandle,
    ids: Vec<String>,
    exclude: Option<Vec<String>>,
    keep_locales: Option<Vec<String>>,
    keep_cookies: Option<Vec<String>>,
    run: Option<u64>,
) -> Result<Vec<ItemResult>, String> {
    blocking(move || {
        let excludes = expand_excludes(&exclude.unwrap_or_default(), &home());
        let keep = keep_locales.unwrap_or_default();
        crate::core::browsers::set_keep_cookies(&keep_cookies.unwrap_or_default());
        let (_lock, live) = begin(&app, run);
        if !use_helper() {
            return Ok(finalize(&ids, scanner::scan(&ids, Scope::All, excludes, &keep)?));
        }
        let local = scanner::scan(&ids, Scope::Home, excludes.clone(), &keep)?;
        if crate::core::cancelled() {
            return Ok(finalize(&ids, local));
        }
        let request = Request::Scan {
            ids: ids.clone(),
            excludes: excludes.clone(),
            keep_locales: keep.clone(),
        };
        let remote = match helper::call_items_with_progress(&request, &|n, path| live.remote(n, path)) {
            Ok(r) => r,
            Err(e) => {
                notify_lost(&app, &e);
                scanner::scan(&ids, Scope::System, excludes, &keep)?
            }
        };
        drop(live);
        Ok(finalize(&ids, merge_lists(local, remote)))
    })
    .await
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn clean_items(
    app: AppHandle,
    ids: Vec<String>,
    dry_run: bool,
    protect_system: bool,
    backup: bool,
    exclude: Option<Vec<String>>,
    keep_locales: Option<Vec<String>>,
    overwrite: Option<bool>,
    backup_id: Option<String>,
    keep_cookies: Option<Vec<String>>,
    run: Option<u64>,
) -> Result<Vec<ItemResult>, String> {
    blocking(move || {
        crate::core::browsers::set_keep_cookies(&keep_cookies.unwrap_or_default());
        let excludes = expand_excludes(&exclude.unwrap_or_default(), &home());
        let keep = keep_locales.unwrap_or_default();
        let overwrite = overwrite.unwrap_or(false);
        let opts = CleanOptions {
            dry_run,
            protect: protect_system,
            backup_root: if backup {
                cleaner::user_backup_root()
            } else {
                None
            },
            excludes: excludes.clone(),
            keep_locales: keep.clone(),
            overwrite,
            backup_id: backup_id.clone(),
        };
        let (_lock, live) = begin(&app, run);
        if !use_helper() {
            return Ok(finalize(&ids, cleaner::clean(&ids, Scope::All, &opts)?));
        }
        let local = cleaner::clean(&ids, Scope::Home, &opts)?;
        if crate::core::cancelled() {
            return Ok(finalize(&ids, local));
        }
        let request = Request::Clean {
            ids: ids.clone(),
            excludes,
            dry_run,
            protect: protect_system,
            backup,
            keep_locales: keep,
            overwrite,
            backup_id,
        };
        let remote = match helper::call_items_with_progress(&request, &|n, path| live.remote(n, path)) {
            Ok(r) => r,
            Err(e) => {
                notify_lost(&app, &e);
                cleaner::clean(&ids, Scope::System, &opts)?
            }
        };
        drop(live);
        Ok(finalize(&ids, merge_lists(local, remote)))
    })
    .await
}

#[tauri::command]
pub async fn run_tool(
    app: AppHandle,
    id: String,
    paths: Option<Vec<String>>,
    run: Option<u64>,
) -> Result<ToolResult, String> {
    blocking(move || {
        let needs_root = id == "trim" || id == "snapd-purge";
        if needs_root && use_helper() {
            let v = helper::call(&Request::Tool { id }).inspect_err(|e| notify_lost(&app, e))?;
            return serde_json::from_value(v).map_err(|e| e.to_string());
        }
        let run_id = run.unwrap_or(1);
        tools::begin_run(run_id);
        let emitter = app.clone();
        let tool_id = id.clone();
        let progress = move |percent: u32| {
            let _ = emitter.emit(
                "tool-progress",
                serde_json::json!({ "id": tool_id, "percent": percent, "run": run_id }),
            );
        };
        match id.as_str() {
            "trim" => tools::trim(),
            "duplicates" | "big-files" | "leftovers" => crate::core::search::run(&id, run_id, &progress),
            "snapd-purge" => tools::purge_snapd(),
            "shred" | "shred-folder" => tools::shred(paths.unwrap_or_default(), &progress),
            "wipe-free" => {
                tools::wipe_free_space(paths.and_then(|p| p.into_iter().next()), &progress)
            }
            _ => Err(format!("unknown tool: {}", id)),
        }
    })
    .await
}

#[tauri::command]
pub async fn remove_system_leftovers(app: AppHandle, paths: Vec<String>) -> Result<crate::core::trash::TrashResult, String> {
    blocking(move || {
        if use_helper() {
            let v = helper::call(&Request::RemoveLeftovers { paths }).inspect_err(|e| notify_lost(&app, e))?;
            return serde_json::from_value(v).map_err(|e| e.to_string());
        }
        crate::core::leftovers::remove_system(&paths)
    })
    .await
}

#[tauri::command]
pub async fn reload_custom_cleaners() -> Result<crate::core::custom::CustomInfo, String> {
    blocking(|| Ok(crate::core::custom::reload())).await
}

#[tauri::command]
pub async fn open_custom_folder(app: AppHandle) -> Result<String, String> {
    use tauri_plugin_opener::OpenerExt;
    let dir = crate::core::custom::folder().ok_or_else(|| "home directory not found".to_string())?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    crate::core::custom::write_example(&dir);
    let path = dir.to_string_lossy().to_string();
    app.opener()
        .open_path(path.clone(), None::<&str>)
        .map_err(|e| e.to_string())?;
    Ok(path)
}

#[tauri::command]
pub fn take_pending_shred() -> Vec<String> {
    crate::core::integration::take_pending()
}

#[tauri::command]
pub async fn file_manager_status() -> Result<crate::core::integration::Status, String> {
    blocking(crate::core::integration::status).await
}

#[tauri::command]
pub async fn set_file_manager_integration(enable: bool, label: String) -> Result<crate::core::integration::Status, String> {
    blocking(move || {
        if enable {
            crate::core::integration::install(&label)
        } else {
            crate::core::integration::uninstall()
        }
    })
    .await
}

#[tauri::command]
pub fn cancel_tool(run: Option<u64>) {
    match run {
        Some(run) => {
            tools::cancel_run(run);
            crate::core::search::cancel(run);
        }
        None => tools::cancel(),
    }
}

#[tauri::command]
pub async fn trash_files(paths: Vec<String>) -> Result<TrashResult, String> {
    blocking(move || trash::trash_files(&paths)).await
}

use crate::core::{packages, startup, sysinfo};

fn elevated_call(app: &AppHandle, req: Request, local: impl FnOnce() -> Result<(), String>) -> Result<(), String> {
    if is_root() {
        return local();
    }
    if !use_helper() {
        return Err("not-elevated".to_string());
    }
    helper::call(&req).inspect_err(|e| notify_lost(app, e)).map(|_| ())
}

#[tauri::command]
pub async fn sys_overview() -> Result<sysinfo::Overview, String> {
    blocking(|| Ok(sysinfo::overview())).await
}

#[tauri::command]
pub async fn sys_resources() -> Result<sysinfo::Resources, String> {
    blocking(|| Ok(sysinfo::resources())).await
}

#[tauri::command]
pub async fn sys_processes() -> Result<Vec<sysinfo::ProcessInfo>, String> {
    blocking(|| Ok(sysinfo::processes())).await
}

#[tauri::command]
pub async fn end_process(app: AppHandle, pid: u32, force: bool) -> Result<(), String> {
    blocking(move || match sysinfo::end_process(pid, force) {
        Err(e) if e == "denied" && use_helper() => elevated_call(&app, Request::EndProcess { pid, force }, || Err(e)),
        other => other,
    })
    .await
}

#[tauri::command]
pub async fn startup_list() -> Result<Vec<startup::StartupEntry>, String> {
    blocking(|| Ok(startup::list())).await
}

#[tauri::command]
pub async fn startup_set(id: String, enabled: bool) -> Result<(), String> {
    blocking(move || startup::set_enabled(&id, enabled)).await
}

#[tauri::command]
pub async fn startup_add(name: String, command: String, comment: Option<String>) -> Result<startup::StartupEntry, String> {
    blocking(move || startup::add(&name, &command, &comment.unwrap_or_default())).await
}

#[tauri::command]
pub async fn startup_remove(id: String) -> Result<(), String> {
    blocking(move || startup::remove(&id)).await
}

#[tauri::command]
pub async fn services_list(user: bool) -> Result<Vec<startup::Service>, String> {
    blocking(move || startup::services(user)).await
}

#[tauri::command]
pub async fn service_action(app: AppHandle, name: String, action: String, user: bool) -> Result<(), String> {
    blocking(move || {
        if user {
            return startup::service_action(&name, &action, true);
        }
        if !startup::valid_service(&name) || !startup::valid_action(&action) {
            return Err("invalid".to_string());
        }
        if startup::is_protected(&name) && action != "start" && action != "enable" {
            return Err("protected".to_string());
        }
        let (n, a) = (name.clone(), action.clone());
        elevated_call(&app, Request::ServiceAction { name, action }, move || startup::service_action(&n, &a, false))
    })
    .await
}

#[tauri::command]
pub async fn packages_list() -> Result<Vec<packages::Package>, String> {
    blocking(|| Ok(packages::list())).await
}

#[tauri::command]
pub async fn package_plan(kind: String, name: String, user: bool) -> Result<packages::RemovalPlan, String> {
    blocking(move || packages::plan(&kind, &name, user)).await
}

#[tauri::command]
pub async fn package_remove(app: AppHandle, kind: String, name: String, user: bool) -> Result<(), String> {
    blocking(move || {
        let plan = packages::plan(&kind, &name, user)?;
        if let Some(b) = plan.blocked {
            return Err(format!("protected:{}", b));
        }
        if !plan.needs_root {
            return packages::remove(&kind, &name, user);
        }
        let (k, n) = (kind.clone(), name.clone());
        elevated_call(&app, Request::RemovePackage { kind, name, user }, move || packages::remove(&k, &n, user))
    })
    .await
}

#[tauri::command]
pub async fn repos_list() -> Result<Vec<packages::Repo>, String> {
    blocking(|| Ok(packages::repos())).await
}

#[tauri::command]
pub async fn repo_set(app: AppHandle, id: String, enabled: bool) -> Result<(), String> {
    blocking(move || {
        let i = id.clone();
        elevated_call(&app, Request::SetRepo { id, enabled }, move || packages::set_repo(&i, enabled))
    })
    .await
}

use crate::core::{filesearch, hosts};

#[tauri::command]
pub async fn file_search(app: AppHandle, query: filesearch::Query) -> Result<filesearch::Found, String> {
    blocking(move || {
        let done = Arc::new(AtomicBool::new(false));
        let ticker = {
            let (app, done) = (app.clone(), done.clone());
            std::thread::spawn(move || {
                while !done.load(Ordering::SeqCst) {
                    std::thread::sleep(std::time::Duration::from_millis(200));
                    if !done.load(Ordering::SeqCst) {
                        let _ = app.emit("search-progress", serde_json::json!({ "scanned": filesearch::scanned() }));
                    }
                }
            })
        };
        let result = if query.as_root && !is_root() {
            let mut q = query.clone();
            let h = home();
            let raw = q.root.clone().unwrap_or_default();
            let raw = raw.trim();
            q.root = Some(if raw.is_empty() || raw == "~" {
                h.to_string_lossy().to_string()
            } else if let Some(rest) = raw.strip_prefix("~/") {
                h.join(rest).to_string_lossy().to_string()
            } else {
                raw.to_string()
            });
            if !use_helper() {
                Err("not-elevated".to_string())
            } else {
                helper::call(&Request::FileSearch { query: q })
                    .inspect_err(|e| notify_lost(&app, e))
                    .and_then(|v| serde_json::from_value(v).map_err(|e| e.to_string()))
            }
        } else {
            filesearch::search(&query, &home())
        };
        done.store(true, Ordering::SeqCst);
        let _ = ticker.join();
        result
    })
    .await
}

#[tauri::command]
pub fn file_search_cancel() {
    filesearch::cancel();
    helper::send_cancel();
}

#[tauri::command]
pub fn self_autostart() -> bool {
    startup::self_autostart()
}

#[tauri::command]
pub async fn set_self_autostart(enabled: bool) -> Result<bool, String> {
    blocking(move || startup::set_self_autostart(enabled).map(|_| startup::self_autostart())).await
}

#[tauri::command]
pub async fn check_update() -> Result<crate::core::update::UpdateInfo, String> {
    blocking(crate::core::update::check).await
}

#[tauri::command]
pub fn open_url(app: AppHandle, url: String) -> Result<(), String> {
    use tauri_plugin_opener::OpenerExt;
    if !crate::core::update::safe_url(&url) {
        return Err("invalid".to_string());
    }
    app.opener().open_url(url, None::<&str>).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn reveal_path(app: AppHandle, path: String) -> Result<(), String> {
    use tauri_plugin_opener::OpenerExt;
    let p = std::path::PathBuf::from(&path);
    if !p.is_absolute() || std::fs::symlink_metadata(&p).is_err() {
        return Err("missing".to_string());
    }
    app.opener().reveal_item_in_dir(&p).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn hosts_list() -> Result<Vec<hosts::HostEntry>, String> {
    blocking(hosts::list).await
}

#[tauri::command]
pub async fn hosts_add(app: AppHandle, ip: String, names: String, comment: Option<String>) -> Result<(), String> {
    blocking(move || {
        let comment = comment.unwrap_or_default();
        hosts::check_new(&ip, &names, &comment)?;
        let (i, n, c) = (ip.clone(), names.clone(), comment.clone());
        elevated_call(&app, Request::HostsAdd { ip, names, comment }, move || hosts::add(&i, &n, &c))
    })
    .await
}

#[tauri::command]
pub async fn hosts_set(app: AppHandle, line: usize, expect: String, enabled: bool) -> Result<(), String> {
    blocking(move || {
        let e = expect.clone();
        elevated_call(&app, Request::HostsSet { line, expect, enabled }, move || hosts::set_enabled(line, &e, enabled))
    })
    .await
}

#[tauri::command]
pub async fn hosts_remove(app: AppHandle, line: usize, expect: String) -> Result<(), String> {
    blocking(move || {
        let e = expect.clone();
        elevated_call(&app, Request::HostsRemove { line, expect }, move || hosts::remove(line, &e))
    })
    .await
}

#[tauri::command]
pub async fn cookie_hosts() -> Result<Vec<(String, u64)>, String> {
    blocking(|| Ok(crate::core::browsers::cookie_hosts(&home()))).await
}

#[tauri::command]
pub fn save_preset(preset: crate::core::cli::Preset) -> Result<(), String> {
    crate::core::cli::save_preset(&preset)
}
