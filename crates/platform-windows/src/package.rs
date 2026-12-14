//! MSIX パッケージとして動いているかの判定。

use std::{env, path::PathBuf, ptr, sync::OnceLock};

use windows_sys::Win32::Foundation::APPMODEL_ERROR_NO_PACKAGE;
use windows_sys::Win32::Foundation::ERROR_SUCCESS;
use windows_sys::Win32::Storage::Packaging::Appx::{
    GetCurrentPackageFamilyName, GetCurrentPackageFullName,
};

/// MSIX パッケージ（Microsoft Store 版）として動いているか。
///
/// パッケージでは、関連付けや右クリックメニュー、アンインストールを Windows が manifest から
/// 行うので、自己インストール（`--install` など）は使わない。
pub fn is_packaged() -> bool {
    static PACKAGED: OnceLock<bool> = OnceLock::new();
    *PACKAGED.get_or_init(|| {
        let mut len = 0u32;
        // SAFETY: 長さ 0 のバッファを渡して、パッケージがあるかだけを調べる。
        let err = unsafe { GetCurrentPackageFullName(&mut len, ptr::null_mut()) };
        err != APPMODEL_ERROR_NO_PACKAGE
    })
}

/// パッケージ専用のデータフォルダ（`%LOCALAPPDATA%\Packages\<ファミリー名>\LocalState`）。
/// パッケージとして動いていなければ `None`。
///
/// AppData への書き込みは Windows がパッケージ専用の場所に移すが、書き込む先のフォルダが
/// パッケージを入れる前からあった場合（自己インストール版から移った人など）は本来の場所に
/// 書かれ、アンインストールしても残る。ここに直接書けば、必ずアンインストールで消える。
pub fn local_state_dir() -> Option<PathBuf> {
    let mut len = 0u32;
    // SAFETY: 長さ 0 で呼んで、必要な長さ（NUL を含む）を受け取る。
    unsafe { GetCurrentPackageFamilyName(&mut len, ptr::null_mut()) };
    if len == 0 {
        return None;
    }
    let mut buf = vec![0u16; len as usize];
    // SAFETY: buf は len 文字分ある。
    if unsafe { GetCurrentPackageFamilyName(&mut len, buf.as_mut_ptr()) } != ERROR_SUCCESS {
        return None;
    }
    let family = String::from_utf16_lossy(&buf[..buf.iter().position(|&c| c == 0)?]);
    let local = env::var_os("LOCALAPPDATA")?;
    Some(
        PathBuf::from(local)
            .join("Packages")
            .join(family)
            .join("LocalState"),
    )
}
