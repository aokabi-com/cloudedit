//! DPAPI で暗号化したファイルに秘密情報を保存する（Microsoft Store 版用）。
//!
//! 資格情報マネージャーに書いたものは、MSIX パッケージをアンインストールしても残る。
//! パッケージの AppData（Windows がパッケージ専用の場所に移し、アンインストールで消す）に
//! 置けば、アンインストールで一緒に消える。暗号化はログオン中のユーザーにひも付くので、
//! ほかのユーザーや別の PC では読めない。

use std::{fs, io, path::PathBuf, ptr, slice};

use anyhow::{Context, Result, bail};
use cloudedit_core::{secret::SecretStore, writeback::write_atomic};
use cloudedit_i18n::err;
use windows_sys::Win32::Foundation::{GetLastError, LocalFree};
use windows_sys::Win32::Security::Cryptography::{
    CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData, CryptUnprotectData,
};

/// `<dir>/<key>.bin` に保存する。
pub struct ProtectedFileStore {
    dir: PathBuf,
}

impl ProtectedFileStore {
    pub fn new(dir: PathBuf) -> Self {
        Self { dir }
    }

    fn path(&self, key: &str) -> PathBuf {
        self.dir.join(format!("{key}.bin"))
    }
}

impl SecretStore for ProtectedFileStore {
    fn get(&self, key: &str) -> Result<Option<String>> {
        let bytes = match fs::read(self.path(key)) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e).context(err!("credential-read-failed-file")),
        };
        Ok(Some(String::from_utf8(unprotect(&bytes)?)?))
    }

    fn set(&self, key: &str, value: &str) -> Result<()> {
        fs::create_dir_all(&self.dir).with_context(|| {
            err!(
                "folder-create-failed",
                path = self.dir.display().to_string()
            )
        })?;
        write_atomic(&self.path(key), &protect(value.as_bytes())?)
            .context(err!("credential-save-failed-file"))
    }

    fn delete(&self, key: &str) -> Result<()> {
        match fs::remove_file(self.path(key)) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => {
                Err(e).context(err!("credential-delete-failed-file"))
            }
            _ => Ok(()),
        }
    }
}

fn blob(data: &[u8]) -> CRYPT_INTEGER_BLOB {
    CRYPT_INTEGER_BLOB {
        cbData: data.len() as u32,
        pbData: data.as_ptr().cast_mut(),
    }
}

/// DPAPI が LocalAlloc で確保した出力を Vec に移して解放する。
///
/// # Safety
/// `out` は成功した CryptProtectData / CryptUnprotectData の出力であること。
unsafe fn take(out: CRYPT_INTEGER_BLOB) -> Vec<u8> {
    let bytes = unsafe { slice::from_raw_parts(out.pbData, out.cbData as usize) }.to_vec();
    unsafe { LocalFree(out.pbData.cast()) };
    bytes
}

fn protect(data: &[u8]) -> Result<Vec<u8>> {
    let input = blob(data);
    let mut out = CRYPT_INTEGER_BLOB {
        cbData: 0,
        pbData: ptr::null_mut(),
    };
    // SAFETY: input は data を指し、呼び出し中は生存している。
    let ok = unsafe {
        CryptProtectData(
            &input,
            ptr::null(),
            ptr::null(),
            ptr::null(),
            ptr::null(),
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut out,
        )
    };
    if ok == 0 {
        bail!(err!(
            "credential-encrypt-failed",
            error = unsafe { GetLastError() }
        ));
    }
    // SAFETY: 成功したので out は DPAPI が確保した出力。
    Ok(unsafe { take(out) })
}

fn unprotect(data: &[u8]) -> Result<Vec<u8>> {
    let input = blob(data);
    let mut out = CRYPT_INTEGER_BLOB {
        cbData: 0,
        pbData: ptr::null_mut(),
    };
    // SAFETY: input は data を指し、呼び出し中は生存している。
    let ok = unsafe {
        CryptUnprotectData(
            &input,
            ptr::null_mut(),
            ptr::null(),
            ptr::null(),
            ptr::null(),
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut out,
        )
    };
    if ok == 0 {
        bail!(err!(
            "credential-decrypt-failed",
            error = unsafe { GetLastError() }
        ));
    }
    // SAFETY: 成功したので out は DPAPI が確保した出力。
    Ok(unsafe { take(out) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let dir = std::env::temp_dir().join(format!("cloudedit-protected-{}", std::process::id()));
        let store = ProtectedFileStore::new(dir.clone());
        let key = "test-roundtrip";
        assert_eq!(store.get(key).unwrap(), None);
        store.set(key, "秘密 value").unwrap();
        assert_eq!(store.get(key).unwrap().as_deref(), Some("秘密 value"));
        // 平文では保存しない。
        let raw = fs::read(dir.join(format!("{key}.bin"))).unwrap();
        assert!(!raw.windows(5).any(|w| w == b"value"));
        store.delete(key).unwrap();
        assert_eq!(store.get(key).unwrap(), None);
        store.delete(key).unwrap(); // 存在しなくても成功
        let _ = fs::remove_dir_all(dir);
    }
}
