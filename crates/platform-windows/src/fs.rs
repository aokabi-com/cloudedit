use std::{io, os::windows::ffi::OsStrExt, path::Path, ptr};

use cloudedit_core::writeback::FileReplacer;
use windows_sys::Win32::Storage::FileSystem::{REPLACEFILE_IGNORE_MERGE_ERRORS, ReplaceFileW};
use windows_sys::Win32::System::SystemInformation::GetLocalTime;

/// `ReplaceFileW` による置き換え。元のファイルの属性・ACL・作成日時を引き継ぎ、
/// 失敗した場合は元のファイルを残す。
pub struct WindowsReplacer;

impl FileReplacer for WindowsReplacer {
    fn replace(&self, target: &Path, replacement: &Path) -> io::Result<()> {
        let target = wide(target);
        let replacement = wide(replacement);
        // SAFETY: どちらのパスも NUL 終端済みで、呼び出し中は生存している。
        let ok = unsafe {
            ReplaceFileW(
                target.as_ptr(),
                replacement.as_ptr(),
                ptr::null(),
                REPLACEFILE_IGNORE_MERGE_ERRORS,
                ptr::null(),
                ptr::null(),
            )
        };
        if ok == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }
}

/// ローカル時刻の `YYYYMMDD-hhmmss`（バックアップのファイル名用）。
pub fn local_timestamp() -> String {
    // SAFETY: GetLocalTime は失敗しない。
    let t = unsafe {
        let mut t = std::mem::zeroed();
        GetLocalTime(&mut t);
        t
    };
    format!(
        "{:04}{:02}{:02}-{:02}{:02}{:02}",
        t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond
    )
}

fn wide(path: &Path) -> Vec<u16> {
    path.as_os_str().encode_wide().chain(Some(0)).collect()
}

#[cfg(test)]
mod tests {
    use std::{fs, os::windows::fs::OpenOptionsExt};

    use cloudedit_core::writeback::{Backups, write_back};

    use super::*;

    struct TempDir(std::path::PathBuf);
    impl TempDir {
        fn new(name: &str) -> Self {
            let p = std::env::temp_dir()
                .join(format!("cloudedit-test-win-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&p);
            fs::create_dir_all(&p).unwrap();
            Self(p)
        }
    }
    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn replaces_file() {
        let dir = TempDir::new("replace");
        let target = dir.0.join("a.xlsx");
        let backups = Backups {
            dir: dir.0.join("backups"),
            keep: 3,
        };
        fs::write(&target, b"old").unwrap();
        let written = write_back(&target, b"new", &WindowsReplacer, Some(&backups), "t").unwrap();
        assert_eq!(fs::read(&target).unwrap(), b"new");
        assert_eq!(fs::read(written.backup.unwrap()).unwrap(), b"old");
        assert_eq!(fs::read_dir(&dir.0).unwrap().count(), 2); // a.xlsx と backups だけ
    }

    #[test]
    fn locked_file_is_left_intact() {
        let dir = TempDir::new("locked");
        let target = dir.0.join("a.xlsx");
        fs::write(&target, b"old").unwrap();
        // Excel が開いている状態を模す（共有を一切許可しない）。
        let lock = fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(&target)
            .unwrap();
        let err = write_back(&target, b"new", &WindowsReplacer, None, "t").unwrap_err();
        assert!(format!("{err:#}").contains("Excel"), "{err:#}");
        drop(lock);
        assert_eq!(fs::read(&target).unwrap(), b"old");
        assert_eq!(fs::read_dir(&dir.0).unwrap().count(), 1); // 一時ファイルが残らない
    }

    #[test]
    fn succeeds_on_retry_after_unlock() {
        let dir = TempDir::new("retry");
        let target = dir.0.join("a.csv");
        fs::write(&target, b"old").unwrap();
        let lock = fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(&target)
            .unwrap();
        assert!(write_back(&target, b"new", &WindowsReplacer, None, "t").is_err());
        drop(lock);
        // ロックが外れたら再試行で成功する。
        write_back(&target, b"new", &WindowsReplacer, None, "t").unwrap();
        assert_eq!(fs::read(&target).unwrap(), b"new");
    }

    #[test]
    fn timestamp_format() {
        let s = local_timestamp();
        assert_eq!(s.len(), 15, "{s}");
        assert_eq!(&s[8..9], "-");
    }
}
