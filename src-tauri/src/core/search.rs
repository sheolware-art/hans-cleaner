use super::tools::{self, ToolResult};
use std::io::{BufRead, BufReader, Read};
use std::process::{Command, Stdio};
use std::sync::Mutex;

pub const SEARCH_FLAG: &str = "--hans-search-tool";
const PROGRESS_PREFIX: &str = "HANS-PROGRESS ";
const ERROR_PREFIX: &str = "HANS-ERROR ";

static CHILD: Mutex<Option<(u64, u32)>> = Mutex::new(None);

pub fn child_main(kind: &str) -> i32 {
    let progress = |p: u32| eprintln!("{}{}", PROGRESS_PREFIX, p);
    let result = match kind {
        "duplicates" => tools::duplicates(&progress),
        "big-files" => tools::large_files(&progress),
        "leftovers" => super::leftovers::run(&progress),
        _ => Err(format!("unknown tool: {}", kind)),
    };
    match result.and_then(|r| serde_json::to_string(&r).map_err(|e| e.to_string())) {
        Ok(json) => {
            println!("{}", json);
            0
        }
        Err(e) => {
            eprintln!("{}{}", ERROR_PREFIX, e.replace('\n', " "));
            2
        }
    }
}

fn kill(pid: u32) {
    unsafe {
        libc::kill(pid as libc::pid_t, libc::SIGKILL);
    }
}

fn stopped_result() -> ToolResult {
    ToolResult {
        output: "Stopped by the user. The search was ended at once and nothing was changed.".to_string(),
        stats: ["—".to_string(), "—".to_string(), "stopped".to_string()],
        items: Vec::new(),
    }
}

pub fn run(kind: &str, run: u64, progress: &dyn Fn(u32)) -> Result<ToolResult, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let mut child = Command::new(exe)
        .arg(SEARCH_FLAG)
        .arg(kind)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;
    if let Ok(mut slot) = CHILD.lock() {
        *slot = Some((run, child.id()));
        if tools::run_cancelled(run) {
            kill(child.id());
        }
    }
    let mut stdout = child.stdout.take();
    let reader = std::thread::spawn(move || {
        let mut text = String::new();
        if let Some(out) = stdout.as_mut() {
            let _ = out.read_to_string(&mut text);
        }
        text
    });
    let mut error = None;
    if let Some(err) = child.stderr.take() {
        for line in BufReader::new(err).lines().map_while(Result::ok) {
            if let Some(p) = line.strip_prefix(PROGRESS_PREFIX) {
                if let Ok(p) = p.trim().parse::<u32>() {
                    progress(p.min(100));
                }
            } else if let Some(e) = line.strip_prefix(ERROR_PREFIX) {
                error = Some(e.to_string());
            }
        }
    }
    if let Ok(mut slot) = CHILD.lock() {
        *slot = None;
    }
    let status = child.wait().map_err(|e| e.to_string())?;
    let text = reader.join().unwrap_or_default();
    if tools::run_cancelled(run) {
        return Ok(stopped_result());
    }
    if !status.success() {
        return Err(error.unwrap_or_else(|| "the search stopped unexpectedly".to_string()));
    }
    serde_json::from_str(text.trim()).map_err(|e| e.to_string())
}

pub fn cancel(run: u64) {
    if let Ok(slot) = CHILD.lock() {
        if let Some((child_run, pid)) = *slot {
            if child_run <= run {
                kill(pid);
            }
        }
    }
}

pub fn kill_all() {
    if let Ok(slot) = CHILD.lock() {
        if let Some((_, pid)) = *slot {
            kill(pid);
        }
    }
}
