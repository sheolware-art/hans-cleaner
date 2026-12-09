mod commands;
mod core;

use tauri::{Emitter, LogicalSize, Manager, PhysicalPosition, WebviewWindow};

pub use core::helper::HELPER_FLAG;
pub use core::cli::CLI_FLAG;
pub use core::search::SEARCH_FLAG;

const BASE_WIDTH: f64 = 992.0;
const BASE_HEIGHT: f64 = 612.0;
const MIN_ZOOM: f64 = 0.6;

pub fn run_search_tool(kind: &str) -> i32 {
    core::search::child_main(kind)
}

pub fn run_cli(args: &[String]) -> i32 {
    core::cli::main(args)
}

pub fn run_helper() -> i32 {
    core::helper::serve()
}

fn fit_to_screen(win: &WebviewWindow) {
    let monitor = match win.current_monitor() {
        Ok(Some(m)) => m,
        _ => match win.primary_monitor() {
            Ok(Some(m)) => m,
            _ => return,
        },
    };
    let scale = monitor.scale_factor();
    if scale <= 0.0 {
        return;
    }
    let area = monitor.work_area();
    let avail_w = area.size.width as f64 / scale;
    let avail_h = area.size.height as f64 / scale;
    let zoom = (avail_w / BASE_WIDTH).min(avail_h / BASE_HEIGHT);
    if zoom >= 1.0 {
        let _ = win.set_size(LogicalSize::new(BASE_WIDTH, BASE_HEIGHT));
        return;
    }
    let zoom = zoom.max(MIN_ZOOM);
    let width = (BASE_WIDTH * zoom).ceil();
    let height = (BASE_HEIGHT * zoom).ceil();
    let _ = win.set_zoom(zoom);
    let _ = win.set_size(LogicalSize::new(width, height));
    let phys_w = (width * scale).round() as i32;
    let phys_h = (height * scale).round() as i32;
    let x = area.position.x + ((area.size.width as i32 - phys_w) / 2).max(0);
    let y = area.position.y + ((area.size.height as i32 - phys_h) / 2).max(0);
    let _ = win.set_position(PhysicalPosition::new(x, y));
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let args: Vec<String> = std::env::args().collect();
    let cwd = std::env::current_dir().ok();
    core::integration::set_pending(core::integration::shred_paths(&args, cwd.as_deref()));
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, args, cwd| {
            if let Some(win) = app.get_webview_window("main") {
                let _ = win.unminimize();
                let _ = win.show();
                let _ = win.set_focus();
            }
            let paths = core::integration::shred_paths(&args, Some(std::path::Path::new(&cwd)));
            if !paths.is_empty() {
                let _ = app.emit("shred-request", paths);
            }
        }))
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            if let Some(win) = app.get_webview_window("main") {
                fit_to_screen(&win);
            }
            std::thread::spawn(|| {
                core::tools::recover_interrupted_wipe();
                if let Some(root) = core::cleaner::user_backup_root() {
                    core::cleaner::prune_backups(&root);
                }
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_system_info,
            commands::get_disk_usage,
            commands::list_backups,
            commands::restore_backup,
            commands::request_privileges,
            commands::drop_privileges,
            commands::scan_items,
            commands::cache_sizes,
            commands::clean_items,
            commands::cancel_operation,
            commands::run_tool,
            commands::trash_files,
            commands::remove_system_leftovers,
            commands::cancel_tool,
            commands::reload_custom_cleaners,
            commands::open_custom_folder,
            commands::take_pending_shred,
            commands::file_manager_status,
            commands::set_file_manager_integration,
            commands::sys_overview,
            commands::sys_resources,
            commands::sys_processes,
            commands::end_process,
            commands::startup_list,
            commands::startup_set,
            commands::startup_add,
            commands::startup_remove,
            commands::services_list,
            commands::service_action,
            commands::packages_list,
            commands::package_plan,
            commands::package_remove,
            commands::repos_list,
            commands::repo_set,
            commands::file_search,
            commands::file_search_cancel,
            commands::reveal_path,
            commands::hosts_list,
            commands::hosts_add,
            commands::hosts_set,
            commands::hosts_remove,
            commands::self_autostart,
            commands::set_self_autostart,
            commands::check_update,
            commands::open_url,
            commands::cookie_hosts,
            commands::save_preset,
        ])
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|app, event| {
            if let tauri::RunEvent::Exit = event {
                core::tools::abort_running();
                core::helper::stop();
                if let Ok(dir) = app.path().app_local_data_dir() {
                    let _ = std::fs::remove_dir_all(dir.join("WebKitCache"));
                    let _ = std::fs::remove_dir_all(dir.join("CacheStorage"));
                }
            }
        });
}
