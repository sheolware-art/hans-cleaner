use serde::Serialize;
use std::collections::HashMap;
use std::path::Path;
use std::sync::Mutex;
use std::time::Instant;

#[derive(Serialize, Clone)]
pub struct DiskInfo {
    pub mount: String,
    pub device: String,
    pub fs: String,
    pub total: u64,
    pub used: u64,
}

#[derive(Serialize, Clone)]
pub struct Overview {
    pub hostname: String,
    pub os: String,
    pub kernel: String,
    pub arch: String,
    pub desktop: String,
    pub session: String,
    pub shell: String,
    pub uptime: u64,
    pub cpu_model: String,
    pub cpu_cores: usize,
    pub mem_total: u64,
    pub swap_total: u64,
    pub gpu: Vec<String>,
    pub packages: Vec<(String, u64)>,
    pub disks: Vec<DiskInfo>,
}

#[derive(Serialize, Clone, Default)]
pub struct Resources {
    pub cpu: f32,
    pub cores: Vec<f32>,
    pub mem_used: u64,
    pub mem_total: u64,
    pub swap_used: u64,
    pub swap_total: u64,
    pub net_rx: u64,
    pub net_tx: u64,
    pub disk_read: u64,
    pub disk_write: u64,
    pub load: [f32; 3],
}

#[derive(Serialize, Clone)]
pub struct ProcessInfo {
    pub pid: u32,
    pub name: String,
    pub user: String,
    pub cpu: f32,
    pub mem: u64,
    pub threads: u32,
    pub cmd: String,
    pub own: bool,
}

fn read(path: impl AsRef<Path>) -> String {
    std::fs::read_to_string(path).unwrap_or_default()
}

fn first_line(path: &str) -> String {
    read(path).lines().next().unwrap_or("").trim().to_string()
}

fn os_name() -> String {
    for file in ["/etc/os-release", "/usr/lib/os-release"] {
        let text = read(file);
        let value = |key: &str| {
            text.lines()
                .find_map(|l| l.strip_prefix(&format!("{}=", key)))
                .map(|v| v.trim().trim_matches('"').to_string())
                .filter(|v| !v.is_empty())
        };
        if let Some(v) = value("PRETTY_NAME").or_else(|| value("NAME")) {
            return v;
        }
    }
    "Linux".to_string()
}

fn meminfo() -> HashMap<String, u64> {
    read("/proc/meminfo")
        .lines()
        .filter_map(|l| {
            let (k, v) = l.split_once(':')?;
            let kb: u64 = v.split_whitespace().next()?.parse().ok()?;
            Some((k.trim().to_string(), kb * 1024))
        })
        .collect()
}

fn cpu_model() -> (String, usize) {
    let text = read("/proc/cpuinfo");
    let model = text
        .lines()
        .find_map(|l| {
            let (k, v) = l.split_once(':')?;
            matches!(k.trim(), "model name" | "Hardware" | "Processor").then(|| v.trim().to_string())
        })
        .unwrap_or_default();
    let cores = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
    (model.split_whitespace().collect::<Vec<_>>().join(" "), cores)
}

fn gpus() -> Vec<String> {
    let Some(_) = super::which("lspci") else { return Vec::new() };
    let Ok(out) = super::run(super::command("lspci").arg("-mm"), Some(5), None) else { return Vec::new() };
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter(|l| l.contains("VGA") || l.contains("3D controller") || l.contains("Display controller"))
        .filter_map(|l| {
            let parts: Vec<&str> = l.split('"').filter(|p| !p.trim().is_empty()).collect();
            (parts.len() >= 4).then(|| format!("{} {}", parts[2], parts[3]))
        })
        .collect()
}

fn count_lines(program: &str, args: &[&str]) -> Option<u64> {
    super::which(program)?;
    let out = super::run(super::command(program).args(args), Some(20), None).ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).lines().filter(|l| !l.trim().is_empty()).count() as u64)
}

fn package_counts() -> Vec<(String, u64)> {
    let mut out = Vec::new();
    let probes: [(&str, &str, &[&str]); 5] = [
        ("pacman", "pacman", &["-Qq"]),
        ("dpkg", "dpkg-query", &["-f", "${binary:Package}\n", "-W"]),
        ("rpm", "rpm", &["-qa"]),
        ("flatpak", "flatpak", &["list", "--app", "--columns=application"]),
        ("snap", "snap", &["list"]),
    ];
    for (label, program, args) in probes {
        if let Some(mut n) = count_lines(program, args) {
            if label == "snap" {
                n = n.saturating_sub(1);
            }
            if n > 0 {
                out.push((label.to_string(), n));
            }
        }
    }
    out
}

const PSEUDO_FS: &[&str] = &[
    "proc", "sysfs", "tmpfs", "devtmpfs", "devpts", "cgroup", "cgroup2", "securityfs", "pstore", "bpf", "debugfs",
    "tracefs", "configfs", "fusectl", "mqueue", "hugetlbfs", "autofs", "efivarfs", "ramfs", "squashfs", "overlay",
    "nsfs", "binfmt_misc", "fuse.portal", "fuse.gvfsd-fuse", "rpc_pipefs", "selinuxfs", "zram",
];

pub fn disks() -> Vec<DiskInfo> {
    let mut out: Vec<DiskInfo> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for line in read("/proc/self/mounts").lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 3 {
            continue;
        }
        let (device, mount, fs) = (parts[0], parts[1].replace("\\040", " "), parts[2]);
        if PSEUDO_FS.contains(&fs) || !device.starts_with('/') || mount.starts_with("/snap/") || mount.starts_with("/var/lib/snapd") {
            continue;
        }
        if !seen.insert(device.to_string()) {
            continue;
        }
        let Ok(c) = std::ffi::CString::new(mount.as_bytes()) else { continue };
        let mut st: libc::statvfs = unsafe { std::mem::zeroed() };
        if unsafe { libc::statvfs(c.as_ptr(), &mut st) } != 0 {
            continue;
        }
        let total = st.f_blocks as u64 * st.f_frsize as u64;
        let free = st.f_bavail as u64 * st.f_frsize as u64;
        if total == 0 {
            continue;
        }
        out.push(DiskInfo { mount, device: device.to_string(), fs: fs.to_string(), total, used: total.saturating_sub(free) });
    }
    out.sort_by(|a, b| a.mount.cmp(&b.mount));
    out
}

pub fn overview() -> Overview {
    let mem = meminfo();
    let (cpu_model, cpu_cores) = cpu_model();
    let uptime = read("/proc/uptime").split_whitespace().next().and_then(|v| v.parse::<f64>().ok()).unwrap_or(0.0) as u64;
    let mut uts: libc::utsname = unsafe { std::mem::zeroed() };
    let (kernel, arch, node) = if unsafe { libc::uname(&mut uts) } == 0 {
        let s = |f: &[libc::c_char]| unsafe { std::ffi::CStr::from_ptr(f.as_ptr()) }.to_string_lossy().to_string();
        (s(&uts.release), s(&uts.machine), s(&uts.nodename))
    } else {
        (String::new(), String::new(), String::new())
    };
    let hostname = Some(first_line("/etc/hostname")).filter(|h| !h.is_empty()).unwrap_or(node);
    let env = |k: &str| std::env::var(k).unwrap_or_default();
    let shell = env("SHELL").rsplit('/').next().unwrap_or("").to_string();
    Overview {
        hostname,
        os: os_name(),
        kernel,
        arch,
        desktop: env("XDG_CURRENT_DESKTOP").replace(':', " / "),
        session: env("XDG_SESSION_TYPE"),
        shell,
        uptime,
        cpu_model,
        cpu_cores,
        mem_total: *mem.get("MemTotal").unwrap_or(&0),
        swap_total: *mem.get("SwapTotal").unwrap_or(&0),
        gpu: gpus(),
        packages: package_counts(),
        disks: disks(),
    }
}

struct Sample {
    at: Instant,
    cpu: Vec<(u64, u64)>,
    net: (u64, u64),
    disk: (u64, u64),
}

static LAST: Mutex<Option<Sample>> = Mutex::new(None);
static LAST_RATES: Mutex<Option<Resources>> = Mutex::new(None);
const MIN_SAMPLE_SECS: f64 = 0.4;

fn cpu_times() -> Vec<(u64, u64)> {
    read("/proc/stat")
        .lines()
        .filter(|l| l.starts_with("cpu"))
        .map(|l| {
            let v: Vec<u64> = l.split_whitespace().skip(1).filter_map(|x| x.parse().ok()).collect();
            let idle = v.get(3).copied().unwrap_or(0) + v.get(4).copied().unwrap_or(0);
            let total: u64 = v.iter().take(8).sum();
            (idle, total)
        })
        .collect()
}

fn net_bytes() -> (u64, u64) {
    read("/proc/net/dev")
        .lines()
        .skip(2)
        .filter_map(|l| {
            let (name, rest) = l.split_once(':')?;
            if name.trim() == "lo" {
                return None;
            }
            let v: Vec<u64> = rest.split_whitespace().filter_map(|x| x.parse().ok()).collect();
            Some((*v.first()?, *v.get(8)?))
        })
        .fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1))
}

fn is_whole_disk(name: &str) -> bool {
    let sys = Path::new("/sys/block").join(name);
    sys.exists() && !name.starts_with("loop") && !name.starts_with("ram") && !name.starts_with("zram") && !name.starts_with("dm-")
}

fn disk_bytes() -> (u64, u64) {
    read("/proc/diskstats")
        .lines()
        .filter_map(|l| {
            let v: Vec<&str> = l.split_whitespace().collect();
            if v.len() < 10 || !is_whole_disk(v[2]) {
                return None;
            }
            let r: u64 = v[5].parse().ok()?;
            let w: u64 = v[9].parse().ok()?;
            Some((r * 512, w * 512))
        })
        .fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1))
}

fn usage(prev: (u64, u64), now: (u64, u64)) -> f32 {
    let total = now.1.saturating_sub(prev.1);
    let idle = now.0.saturating_sub(prev.0);
    if total == 0 {
        return 0.0;
    }
    ((total - idle.min(total)) as f32 / total as f32 * 100.0).clamp(0.0, 100.0)
}

pub fn resources() -> Resources {
    let now = Sample { at: Instant::now(), cpu: cpu_times(), net: net_bytes(), disk: disk_bytes() };
    let mem = meminfo();
    let get = |k: &str| *mem.get(k).unwrap_or(&0);
    let mut r = Resources {
        mem_total: get("MemTotal"),
        mem_used: get("MemTotal").saturating_sub(get("MemAvailable")),
        swap_total: get("SwapTotal"),
        swap_used: get("SwapTotal").saturating_sub(get("SwapFree")),
        ..Default::default()
    };
    let loads: Vec<f32> = read("/proc/loadavg").split_whitespace().take(3).filter_map(|v| v.parse().ok()).collect();
    for (i, v) in loads.iter().enumerate() {
        r.load[i] = *v;
    }
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    let mut rates = LAST_RATES.lock().unwrap_or_else(|e| e.into_inner());
    if let (Some(prev), Some(old)) = (last.as_ref(), rates.as_ref()) {
        if now.at.duration_since(prev.at).as_secs_f64() < MIN_SAMPLE_SECS {
            r.cpu = old.cpu;
            r.cores = old.cores.clone();
            r.net_rx = old.net_rx;
            r.net_tx = old.net_tx;
            r.disk_read = old.disk_read;
            r.disk_write = old.disk_write;
            return r;
        }
    }
    if let Some(prev) = last.as_ref() {
        let secs = now.at.duration_since(prev.at).as_secs_f64().max(MIN_SAMPLE_SECS);
        let per = |a: u64, b: u64| (a.saturating_sub(b) as f64 / secs) as u64;
        if let (Some(p), Some(n)) = (prev.cpu.first(), now.cpu.first()) {
            r.cpu = usage(*p, *n);
        }
        r.cores = prev.cpu.iter().skip(1).zip(now.cpu.iter().skip(1)).map(|(p, n)| usage(*p, *n)).collect();
        r.net_rx = per(now.net.0, prev.net.0);
        r.net_tx = per(now.net.1, prev.net.1);
        r.disk_read = per(now.disk.0, prev.disk.0);
        r.disk_write = per(now.disk.1, prev.disk.1);
    } else {
        r.cores = vec![0.0; now.cpu.len().saturating_sub(1)];
    }
    *last = Some(now);
    *rates = Some(r.clone());
    r
}

struct ProcSample {
    at: Instant,
    ticks: HashMap<u32, u64>,
}

static PROC_LAST: Mutex<Option<ProcSample>> = Mutex::new(None);

fn user_names() -> HashMap<u32, String> {
    read("/etc/passwd")
        .lines()
        .filter_map(|l| {
            let f: Vec<&str> = l.split(':').collect();
            Some((f.get(2)?.parse().ok()?, f.first()?.to_string()))
        })
        .collect()
}

fn clock_ticks() -> f64 {
    let t = unsafe { libc::sysconf(libc::_SC_CLK_TCK) };
    if t > 0 { t as f64 } else { 100.0 }
}

fn page_size() -> u64 {
    let p = unsafe { libc::sysconf(libc::_SC_PAGESIZE) };
    if p > 0 { p as u64 } else { 4096 }
}

pub fn processes() -> Vec<ProcessInfo> {
    use std::os::unix::fs::MetadataExt;
    let users = user_names();
    let me = super::uid();
    let root = super::is_root();
    let page = page_size();
    let hz = clock_ticks();
    let cores = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1) as f64;
    let now = Instant::now();
    let mut ticks = HashMap::new();
    let mut out = Vec::new();
    let Ok(entries) = std::fs::read_dir("/proc") else { return out };
    let mut last = PROC_LAST.lock().unwrap_or_else(|e| e.into_inner());
    let secs = last.as_ref().map(|l| now.duration_since(l.at).as_secs_f64()).filter(|s| *s > 0.05);
    for entry in entries.flatten() {
        let Some(pid) = entry.file_name().to_str().and_then(|s| s.parse::<u32>().ok()) else { continue };
        let dir = entry.path();
        let stat = read(dir.join("stat"));
        let Some(close) = stat.rfind(')') else { continue };
        let name = stat[stat.find('(').map(|i| i + 1).unwrap_or(0)..close].to_string();
        let f: Vec<&str> = stat[close + 1..].split_whitespace().collect();
        if f.len() < 22 {
            continue;
        }
        let utime: u64 = f[11].parse().unwrap_or(0);
        let stime: u64 = f[12].parse().unwrap_or(0);
        let threads: u32 = f[17].parse().unwrap_or(1);
        let rss: u64 = f[21].parse::<u64>().unwrap_or(0) * page;
        let total = utime + stime;
        ticks.insert(pid, total);
        let cpu = match (secs, last.as_ref().and_then(|l| l.ticks.get(&pid))) {
            (Some(s), Some(prev)) => ((total.saturating_sub(*prev) as f64 / hz / s / cores) * 100.0) as f32,
            _ => 0.0,
        };
        let uid = std::fs::metadata(&dir).map(|m| m.uid()).unwrap_or(0);
        let cmd = std::fs::read(dir.join("cmdline"))
            .map(|b| b.split(|c| *c == 0).filter(|p| !p.is_empty()).map(|p| String::from_utf8_lossy(p).to_string()).collect::<Vec<_>>().join(" "))
            .unwrap_or_default();
        if cmd.is_empty() && rss == 0 {
            continue;
        }
        out.push(ProcessInfo {
            pid,
            name,
            user: users.get(&uid).cloned().unwrap_or_else(|| uid.to_string()),
            cpu: cpu.clamp(0.0, 100.0),
            mem: rss,
            threads,
            cmd: cmd.chars().take(400).collect(),
            own: root || uid == me,
        });
    }
    *last = Some(ProcSample { at: now, ticks });
    out.sort_by(|a, b| b.cpu.partial_cmp(&a.cpu).unwrap_or(std::cmp::Ordering::Equal).then(b.mem.cmp(&a.mem)));
    out
}

pub fn end_process(pid: u32, force: bool) -> Result<(), String> {
    use std::os::unix::fs::MetadataExt;
    if pid <= 1 || pid == std::process::id() || pid as i32 == unsafe { libc::getppid() } {
        return Err("protected".to_string());
    }
    let dir = Path::new("/proc").join(pid.to_string());
    let meta = std::fs::metadata(&dir).map_err(|_| "gone".to_string())?;
    if !super::is_root() && meta.uid() != super::uid() {
        return Err("denied".to_string());
    }
    let comm = read(dir.join("comm"));
    if PROTECTED_PROCESSES.contains(&comm.trim()) {
        return Err("protected".to_string());
    }
    let sig = if force { libc::SIGKILL } else { libc::SIGTERM };
    if unsafe { libc::kill(pid as i32, sig) } != 0 {
        return Err(super::error_code(&std::io::Error::last_os_error()).to_string());
    }
    Ok(())
}

const PROTECTED_PROCESSES: &[&str] = &[
    "systemd", "init", "kthreadd", "dbus-daemon", "dbus-broker", "Xorg", "Xwayland", "kwin_wayland", "kwin_x11",
    "gnome-shell", "plasmashell", "sddm", "gdm", "lightdm", "pipewire", "wireplumber", "pulseaudio", "polkitd",
    "systemd-logind", "systemd-journald", "systemd-udevd", "hans-cleaner",
];

#[cfg(test)]
mod tests {
    #[test]
    fn cpu_usage_from_two_samples() {
        assert_eq!(super::usage((100, 1000), (150, 1100)), 50.0);
        assert_eq!(super::usage((100, 1000), (100, 1000)), 0.0);
        assert_eq!(super::usage((100, 1000), (200, 1100)), 0.0);
    }

    #[test]
    fn readings_work_on_this_machine() {
        let o = super::overview();
        assert!(!o.kernel.is_empty());
        assert!(o.cpu_cores >= 1);
        assert!(o.mem_total > 0);
        let _ = super::resources();
        let r = super::resources();
        assert!(r.mem_total > 0 && r.mem_used <= r.mem_total);
        assert!(r.cpu >= 0.0 && r.cpu <= 100.0);
        let p = super::processes();
        assert!(p.iter().any(|x| x.pid == std::process::id()));
    }

    #[test]
    fn the_app_and_init_cannot_be_ended() {
        assert_eq!(super::end_process(1, false), Err("protected".to_string()));
        assert_eq!(super::end_process(std::process::id(), false), Err("protected".to_string()));
    }
}
