#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    if std::env::args().nth(1).as_deref() == Some(hans_cleaner_lib::HELPER_FLAG) {
        std::process::exit(hans_cleaner_lib::run_helper());
    }
    if std::env::args().nth(1).as_deref() == Some(hans_cleaner_lib::SEARCH_FLAG) {
        let kind = std::env::args().nth(2).unwrap_or_default();
        std::process::exit(hans_cleaner_lib::run_search_tool(&kind));
    }
    if std::env::args().nth(1).as_deref() == Some(hans_cleaner_lib::CLI_FLAG) {
        let args: Vec<String> = std::env::args().skip(2).collect();
        std::process::exit(hans_cleaner_lib::run_cli(&args));
    }
    hans_cleaner_lib::run()
}
