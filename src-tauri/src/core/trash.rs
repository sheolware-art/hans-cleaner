use serde::{Deserialize, Serialize};
use std::fs::OpenOptions;
use std::io::Write;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

#[derive(Serialize, Deserialize, Default)]
pub struct TrashResult {
    pub moved: Vec<String>,
    pub bytes: u64,
    pub errors: Vec<String>,
}

fn trash_dir(home: &Path) -> PathBuf {
    std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or_else(|| home.join(".local/share"))
        .join("Trash")
}

fn percent_encode(path: &Path) -> String {
    let mut out = String::new();
    for &b in path.as_os_str().as_bytes() {
        let keep = b.is_ascii_alphanumeric() || b"/-_.~".contains(&b);
        if keep {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{:02X}", b));
        }
    }
    out
}

fn local_timestamp() -> String {
    let now = unsafe { libc::time(std::ptr::null_mut()) };
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    unsafe { libc::localtime_r(&now, &mut tm) };
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}",
        tm.tm_year + 1900,
        tm.tm_mon + 1,
        tm.tm_mday,
        tm.tm_hour,
        tm.tm_min,
        tm.tm_sec
    )
}

fn validate(path: &Path, home: &Path, trash: &Path, uid: u32) -> Result<std::fs::Metadata, String> {
    if !path.is_absolute() {
        return Err("not an absolute path".to_string());
    }
    let meta = std::fs::symlink_metadata(path).map_err(|e| e.to_string())?;
    let parent = std::fs::canonicalize(path.parent().ok_or("no parent folder")?).map_err(|e| e.to_string())?;
    let real = parent.join(path.file_name().ok_or("no file name")?);
    let leftover_dir = meta.file_type().is_dir() && super::leftovers::is_leftover_root(home, &real);
    if !(meta.file_type().is_file() || meta.file_type().is_symlink() || leftover_dir) {
        return Err("not a regular file".to_string());
    }
    if !real.starts_with(home) || real == home {
        return Err("only files inside your home folder can be moved to the Trash".to_string());
    }
    if real.starts_with(trash) {
        return Err("already in the Trash".to_string());
    }
    if meta.uid() != uid && unsafe { libc::geteuid() } != 0 {
        return Err("not owned by you".to_string());
    }
    Ok(meta)
}

fn move_into_trash(path: &Path, files_dir: &Path, info_dir: &Path, original: &Path) -> std::io::Result<()> {
    let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let stem = Path::new(&name)
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| name.clone());
    let ext = Path::new(&name)
        .extension()
        .map(|e| format!(".{}", e.to_string_lossy()))
        .unwrap_or_default();
    for n in 1..10_000u32 {
        let candidate = if n == 1 { name.clone() } else { format!("{}.{}{}", stem, n, ext) };
        let target = files_dir.join(&candidate);
        if std::fs::symlink_metadata(&target).is_ok() {
            continue;
        }
        let info_path = info_dir.join(format!("{}.trashinfo", candidate));
        let mut info = match OpenOptions::new().write(true).create_new(true).mode(0o600).open(&info_path) {
            Ok(f) => f,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        };
        let written = write!(
            info,
            "[Trash Info]\nPath={}\nDeletionDate={}\n",
            percent_encode(original),
            local_timestamp()
        );
        if let Err(e) = written {
            let _ = std::fs::remove_file(&info_path);
            return Err(e);
        }
        match super::safefs::rename_path_noreplace(path, &target) {
            Ok(()) => return Ok(()),
            Err(e) => {
                let _ = std::fs::remove_file(&info_path);
                if e.raw_os_error() == Some(libc::EEXIST) {
                    continue;
                }
                return Err(e);
            }
        }
    }
    Err(std::io::Error::other("too many files with the same name in the Trash"))
}

pub fn trash_files(paths: &[String]) -> Result<TrashResult, String> {
    let home = std::fs::canonicalize(super::home_dir().ok_or("home directory not found")?).map_err(|e| e.to_string())?;
    let trash = trash_dir(&home);
    let files_dir = trash.join("files");
    let info_dir = trash.join("info");
    for d in [&files_dir, &info_dir] {
        std::fs::create_dir_all(d).map_err(|e| format!("cannot create Trash folder: {}", e))?;
    }
    let trash = std::fs::canonicalize(&trash).unwrap_or(trash);
    let uid = unsafe { libc::geteuid() };
    let mut result = TrashResult::default();
    for raw in paths {
        let path = PathBuf::from(raw);
        let meta = match validate(&path, &home, &trash, uid) {
            Ok(m) => m,
            Err(e) => {
                result.errors.push(format!("{}: {}", raw, e));
                continue;
            }
        };
        let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        let original = std::fs::canonicalize(path.parent().unwrap_or(Path::new("/")))
            .map(|p| p.join(&name))
            .unwrap_or_else(|_| path.clone());
        let bytes = if meta.is_dir() { super::leftovers::folder_size(&path) } else { 0 };
        match move_into_trash(&path, &files_dir, &info_dir, &original) {
            Ok(()) => {
                result.bytes += if meta.is_dir() { bytes } else { meta.len() };
                result.moved.push(raw.clone());
            }
            Err(e) => {
                let reason = if e.raw_os_error() == Some(libc::EXDEV) {
                    "file is on another drive".to_string()
                } else {
                    e.to_string()
                };
                result.errors.push(format!("{}: {}", raw, reason));
            }
        }
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trashinfo_paths_are_percent_encoded() {
        assert_eq!(percent_encode(Path::new("/home/u/a b%.txt")), "/home/u/a%20b%25.txt");
        assert_eq!(percent_encode(Path::new("/home/u/ç")), "/home/u/%C3%A7");
    }
}
