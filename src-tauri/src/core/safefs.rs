use std::ffi::{CString, OsStr};
use std::io::{self, Read, Write};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd, RawFd};
use std::os::unix::ffi::OsStrExt;
use std::path::{Component, Path, PathBuf};

fn errno() -> io::Error {
    io::Error::last_os_error()
}

fn invalid() -> io::Error {
    io::Error::from_raw_os_error(libc::EINVAL)
}

fn cstr(s: &OsStr) -> io::Result<CString> {
    CString::new(s.as_bytes()).map_err(|_| invalid())
}

fn split(path: &Path) -> io::Result<(&Path, &OsStr)> {
    let parent = path.parent().ok_or_else(invalid)?;
    let name = path.file_name().ok_or_else(invalid)?;
    Ok((parent, name))
}

fn open_at(dir: RawFd, name: &CString, flags: i32) -> io::Result<OwnedFd> {
    let fd = unsafe { libc::openat(dir, name.as_ptr(), flags | libc::O_CLOEXEC) };
    if fd < 0 {
        return Err(errno());
    }
    Ok(unsafe { OwnedFd::from_raw_fd(fd) })
}

pub fn open_dir(path: &Path, create: bool) -> io::Result<OwnedFd> {
    if !path.is_absolute() {
        return Err(invalid());
    }
    let dir_flags = libc::O_PATH | libc::O_DIRECTORY | libc::O_NOFOLLOW;
    let root = CString::new("/").map_err(|_| invalid())?;
    let mut current = open_at(libc::AT_FDCWD, &root, libc::O_PATH | libc::O_DIRECTORY)?;
    for component in path.components() {
        let name = match component {
            Component::RootDir => continue,
            Component::Normal(n) => cstr(n)?,
            _ => return Err(invalid()),
        };
        let next = match open_at(current.as_raw_fd(), &name, dir_flags) {
            Err(e) if create && e.raw_os_error() == Some(libc::ENOENT) => {
                let rc = unsafe { libc::mkdirat(current.as_raw_fd(), name.as_ptr(), 0o755) };
                if rc != 0 && errno().raw_os_error() != Some(libc::EEXIST) {
                    return Err(errno());
                }
                open_at(current.as_raw_fd(), &name, dir_flags)?
            }
            other => other?,
        };
        current = next;
    }
    Ok(current)
}

#[derive(Default)]
pub struct DirCache {
    entry: Option<(PathBuf, OwnedFd)>,
}

impl DirCache {
    fn get(&mut self, dir: &Path) -> io::Result<RawFd> {
        let hit = matches!(&self.entry, Some((p, _)) if p.as_path() == dir);
        if !hit {
            let fd = open_dir(dir, false)?;
            self.entry = Some((dir.to_path_buf(), fd));
        }
        match &self.entry {
            Some((_, fd)) => Ok(fd.as_raw_fd()),
            None => Err(invalid()),
        }
    }
}

pub fn unlink(cache: &mut DirCache, path: &Path, is_dir: bool) -> io::Result<()> {
    let (parent, name) = split(path)?;
    let name = cstr(name)?;
    let dir = cache.get(parent)?;
    let flag = if is_dir { libc::AT_REMOVEDIR } else { 0 };
    if unsafe { libc::unlinkat(dir, name.as_ptr(), flag) } != 0 {
        return Err(errno());
    }
    Ok(())
}

pub fn fill_random(buf: &mut [u8], state: &mut u64) {
    for chunk in buf.chunks_mut(8) {
        *state ^= *state << 13;
        *state ^= *state >> 7;
        *state ^= *state << 17;
        let bytes = state.to_le_bytes();
        chunk.copy_from_slice(&bytes[..chunk.len()]);
    }
}

pub fn overwrite_then_unlink(cache: &mut DirCache, path: &Path) -> io::Result<()> {
    use std::os::unix::fs::MetadataExt;
    let before = std::fs::symlink_metadata(path)?;
    if before.is_file() && before.nlink() == 1 && before.len() > 0 {
        let mut opened = open_nofollow(cache, path, libc::O_WRONLY);
        if matches!(&opened, Err(e) if e.raw_os_error() == Some(libc::EACCES))
            && before.uid() == unsafe { libc::geteuid() }
            && make_writable(cache, path, false).is_ok()
        {
            opened = open_nofollow(cache, path, libc::O_WRONLY);
        }
        if let Ok(mut file) = opened {
            let same = file
                .metadata()
                .map(|m| m.is_file() && m.dev() == before.dev() && m.ino() == before.ino() && m.nlink() == 1)
                .unwrap_or(false);
            if same {
                let mut state = (before.ino() ^ before.len().rotate_left(17) ^ std::process::id() as u64) | 1;
                let mut buf = vec![0u8; 1024 * 1024];
                let mut left = before.len();
                while left > 0 {
                    let n = left.min(buf.len() as u64) as usize;
                    fill_random(&mut buf[..n], &mut state);
                    if file.write_all(&buf[..n]).is_err() {
                        break;
                    }
                    left -= n as u64;
                }
                let _ = file.sync_data();
                let _ = file.set_len(0);
            }
        }
    }
    unlink(cache, path, false)
}

pub fn open_nofollow(cache: &mut DirCache, path: &Path, flags: i32) -> io::Result<std::fs::File> {
    let (parent, name) = split(path)?;
    let name = cstr(name)?;
    let dir = cache.get(parent)?;
    let fd = open_at(dir, &name, flags | libc::O_NOFOLLOW | libc::O_NOCTTY | libc::O_NONBLOCK)?;
    Ok(std::fs::File::from(fd))
}

pub fn make_writable(cache: &mut DirCache, path: &Path, is_dir: bool) -> io::Result<()> {
    use std::os::unix::fs::MetadataExt;
    let flags = if is_dir { libc::O_RDONLY | libc::O_DIRECTORY } else { libc::O_RDONLY };
    let file = open_nofollow(cache, path, flags)?;
    let meta = file.metadata()?;
    let add = if is_dir { 0o700 } else { 0o600 };
    if meta.mode() & add == add {
        return Ok(());
    }
    if unsafe { libc::fchmod(file.as_raw_fd(), ((meta.mode() & 0o7777) | add) as libc::mode_t) } != 0 {
        return Err(errno());
    }
    Ok(())
}

pub fn rename_within(cache: &mut DirCache, path: &Path, new_name: &OsStr) -> io::Result<PathBuf> {
    let (parent, name) = split(path)?;
    let from = cstr(name)?;
    let to = cstr(new_name)?;
    let dir = cache.get(parent)?;
    rename_noreplace(dir, &from, dir, &to)?;
    Ok(parent.join(new_name))
}

fn rename_noreplace(from_dir: RawFd, from: &CString, to_dir: RawFd, to: &CString) -> io::Result<()> {
    let rc = unsafe { libc::renameat2(from_dir, from.as_ptr(), to_dir, to.as_ptr(), libc::RENAME_NOREPLACE) };
    if rc == 0 {
        return Ok(());
    }
    let err = errno();
    if matches!(err.raw_os_error(), Some(libc::EINVAL) | Some(libc::ENOSYS)) {
        let mut st: libc::stat = unsafe { std::mem::zeroed() };
        if unsafe { libc::fstatat(to_dir, to.as_ptr(), &mut st, libc::AT_SYMLINK_NOFOLLOW) } == 0 {
            return Err(io::Error::from_raw_os_error(libc::EEXIST));
        }
        if unsafe { libc::renameat(from_dir, from.as_ptr(), to_dir, to.as_ptr()) } != 0 {
            return Err(errno());
        }
        return Ok(());
    }
    Err(err)
}

pub fn rename_path_noreplace(from: &Path, to: &Path) -> io::Result<()> {
    let from = cstr(from.as_os_str())?;
    let to = cstr(to.as_os_str())?;
    rename_noreplace(libc::AT_FDCWD, &from, libc::AT_FDCWD, &to)
}

fn copy_entry(from_dir: RawFd, from: &CString, to_dir: RawFd, to: &CString) -> io::Result<()> {
    let mut st: libc::stat = unsafe { std::mem::zeroed() };
    if unsafe { libc::fstatat(from_dir, from.as_ptr(), &mut st, libc::AT_SYMLINK_NOFOLLOW) } != 0 {
        return Err(errno());
    }
    match st.st_mode & libc::S_IFMT {
        libc::S_IFLNK => {
            let mut buf = vec![0u8; 4096];
            let n = unsafe { libc::readlinkat(from_dir, from.as_ptr(), buf.as_mut_ptr() as *mut libc::c_char, buf.len()) };
            if n < 0 {
                return Err(errno());
            }
            buf.truncate(n as usize);
            let target = CString::new(buf).map_err(|_| invalid())?;
            if unsafe { libc::symlinkat(target.as_ptr(), to_dir, to.as_ptr()) } != 0 {
                return Err(errno());
            }
            Ok(())
        }
        libc::S_IFREG => {
            let src = open_at(from_dir, from, libc::O_RDONLY | libc::O_NOFOLLOW)?;
            let fd = unsafe {
                libc::openat(
                    to_dir,
                    to.as_ptr(),
                    libc::O_WRONLY | libc::O_CREAT | libc::O_EXCL | libc::O_NOFOLLOW | libc::O_CLOEXEC,
                    (st.st_mode & 0o7777) as libc::c_uint,
                )
            };
            if fd < 0 {
                return Err(errno());
            }
            let mut reader = std::fs::File::from(src);
            let mut writer = std::fs::File::from(unsafe { OwnedFd::from_raw_fd(fd) });
            let copied = (|| -> io::Result<()> {
                let mut buf = vec![0u8; 256 * 1024];
                loop {
                    let n = reader.read(&mut buf)?;
                    if n == 0 {
                        break;
                    }
                    writer.write_all(&buf[..n])?;
                }
                writer.sync_all()
            })();
            if let Err(e) = copied {
                unsafe { libc::unlinkat(to_dir, to.as_ptr(), 0) };
                return Err(e);
            }
            Ok(())
        }
        _ => Err(io::Error::from_raw_os_error(libc::EINVAL)),
    }
}

fn move_between(from_dir: RawFd, from: &CString, to_dir: RawFd, to: &CString) -> io::Result<()> {
    match rename_noreplace(from_dir, from, to_dir, to) {
        Err(e) if e.raw_os_error() == Some(libc::EXDEV) => {
            copy_entry(from_dir, from, to_dir, to)?;
            if unsafe { libc::unlinkat(from_dir, from.as_ptr(), 0) } != 0 {
                let err = errno();
                unsafe { libc::unlinkat(to_dir, to.as_ptr(), 0) };
                return Err(err);
            }
            Ok(())
        }
        other => other,
    }
}

pub fn move_out(cache: &mut DirCache, src: &Path, dest: &Path) -> io::Result<()> {
    let (src_parent, src_name) = split(src)?;
    let (dest_parent, dest_name) = split(dest)?;
    let src_name = cstr(src_name)?;
    let dest_name = cstr(dest_name)?;
    let dest_dir = open_dir(dest_parent, true)?;
    let from_dir = cache.get(src_parent)?;
    move_between(from_dir, &src_name, dest_dir.as_raw_fd(), &dest_name)
}

pub fn move_in(src: &Path, dest: &Path) -> io::Result<()> {
    let (src_parent, src_name) = split(src)?;
    let (dest_parent, dest_name) = split(dest)?;
    let src_name = cstr(src_name)?;
    let dest_name = cstr(dest_name)?;
    let from_dir = open_dir(src_parent, false)?;
    let dest_dir = open_dir(dest_parent, true)?;
    move_between(from_dir.as_raw_fd(), &src_name, dest_dir.as_raw_fd(), &dest_name)
}
