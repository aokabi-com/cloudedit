use std::{ptr, slice};

use anyhow::{Result, bail};
use cloudedit_core::{APP_NAME, secret::SecretStore};
use cloudedit_i18n::err;
use windows_sys::Win32::Foundation::{ERROR_NOT_FOUND, GetLastError};
use windows_sys::Win32::Security::Credentials::{
    CRED_PERSIST_LOCAL_MACHINE, CRED_TYPE_GENERIC, CREDENTIALW, CredDeleteW, CredFree, CredReadW,
    CredWriteW,
};

/// 汎用資格情報の BLOB 上限（CRED_MAX_CREDENTIAL_BLOB_SIZE = 5 * 512）。
const MAX_BLOB_SIZE: usize = 5 * 512;

/// Windows 資格情報マネージャーに `CloudEdit:<key>` という名前で保存する。
pub struct CredentialStore;

fn target_name(key: &str) -> Vec<u16> {
    format!("{APP_NAME}:{key}")
        .encode_utf16()
        .chain(Some(0))
        .collect()
}

impl SecretStore for CredentialStore {
    fn get(&self, key: &str) -> Result<Option<String>> {
        let target = target_name(key);
        let mut cred: *mut CREDENTIALW = ptr::null_mut();
        // SAFETY: target は NUL 終端済みで、呼び出し中は生存している。
        if unsafe { CredReadW(target.as_ptr(), CRED_TYPE_GENERIC, 0, &mut cred) } == 0 {
            let err = unsafe { GetLastError() };
            if err == ERROR_NOT_FOUND {
                return Ok(None);
            }
            bail!(err!("credential-read-failed", error = err));
        }
        // SAFETY: 成功時、cred は CredFree で解放するまで有効な CREDENTIALW を指す。
        let bytes = unsafe {
            let c = &*cred;
            let blob = if c.CredentialBlob.is_null() {
                Vec::new()
            } else {
                slice::from_raw_parts(c.CredentialBlob, c.CredentialBlobSize as usize).to_vec()
            };
            CredFree(cred.cast());
            blob
        };
        Ok(Some(String::from_utf8(bytes)?))
    }

    fn set(&self, key: &str, value: &str) -> Result<()> {
        if value.len() > MAX_BLOB_SIZE {
            bail!(err!("credential-too-large", size = value.len()));
        }
        let mut target = target_name(key);
        let mut blob = value.as_bytes().to_vec();
        let cred = CREDENTIALW {
            Type: CRED_TYPE_GENERIC,
            TargetName: target.as_mut_ptr(),
            CredentialBlobSize: blob.len() as u32,
            CredentialBlob: blob.as_mut_ptr(),
            Persist: CRED_PERSIST_LOCAL_MACHINE,
            ..Default::default()
        };
        // SAFETY: cred が参照するバッファはすべてこの関数内で生存している。
        if unsafe { CredWriteW(&cred, 0) } == 0 {
            let err = unsafe { GetLastError() };
            bail!(err!("credential-save-failed", error = err));
        }
        Ok(())
    }

    fn delete(&self, key: &str) -> Result<()> {
        let target = target_name(key);
        // SAFETY: target は NUL 終端済み。
        if unsafe { CredDeleteW(target.as_ptr(), CRED_TYPE_GENERIC, 0) } == 0 {
            let err = unsafe { GetLastError() };
            if err != ERROR_NOT_FOUND {
                bail!(err!("credential-delete-failed", error = err));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let store = CredentialStore;
        let key = "test-roundtrip";
        store.delete(key).unwrap();
        assert_eq!(store.get(key).unwrap(), None);
        store.set(key, "秘密 value").unwrap();
        assert_eq!(store.get(key).unwrap().as_deref(), Some("秘密 value"));
        store.delete(key).unwrap();
        assert_eq!(store.get(key).unwrap(), None);
        store.delete(key).unwrap(); // 存在しなくても成功
    }
}
