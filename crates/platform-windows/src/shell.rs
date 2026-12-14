use std::{path::PathBuf, ptr};

use windows_sys::Win32::System::Com::CoTaskMemFree;
use windows_sys::Win32::System::Console::{ATTACH_PARENT_PROCESS, AttachConsole, GetConsoleWindow};
use windows_sys::Win32::UI::Shell::{FOLDERID_Documents, SHGetKnownFolderPath};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    IDYES, MB_DEFBUTTON2, MB_ICONERROR, MB_ICONINFORMATION, MB_ICONQUESTION, MB_ICONWARNING, MB_OK,
    MB_YESNO, MESSAGEBOX_STYLE, MessageBoxW,
};

/// ユーザーの「ドキュメント」フォルダ。OneDrive などに移している場合は移した先。
pub fn documents_dir() -> Option<PathBuf> {
    let mut path = ptr::null_mut();
    // SAFETY: 成功・失敗にかかわらず、path は CoTaskMemFree で解放する。
    let hr = unsafe { SHGetKnownFolderPath(&FOLDERID_Documents, 0, ptr::null_mut(), &mut path) };
    let result = (hr >= 0 && !path.is_null()).then(|| {
        // SAFETY: 成功したので path は NUL 終端の文字列。
        let len = (0..).take_while(|&i| unsafe { *path.add(i) } != 0).count();
        PathBuf::from(String::from_utf16_lossy(unsafe {
            std::slice::from_raw_parts(path, len)
        }))
    });
    unsafe { CoTaskMemFree(path.cast()) };
    result
}

/// GUI サブシステムの exe から、起動元のコンソールに出力できるようにする。
/// 出力先のコンソールがあれば `true`（エクスプローラーから起動した場合は `false`）。
pub fn attach_parent_console() -> bool {
    // SAFETY: 引数は定数のみ。すでにコンソールを持っている（デバッグビルド）場合は失敗するが、
    // その場合も GetConsoleWindow で判定できる。
    unsafe {
        AttachConsole(ATTACH_PARENT_PROCESS);
        !GetConsoleWindow().is_null()
    }
}

pub fn show_error(title: &str, message: &str) {
    message_box(title, message, MB_OK | MB_ICONERROR);
}

pub fn show_info(title: &str, message: &str) {
    message_box(title, message, MB_OK | MB_ICONINFORMATION);
}

/// 「はい」を選んだら `true`。
pub fn ask_yes_no(title: &str, message: &str) -> bool {
    message_box(title, message, MB_YESNO | MB_ICONQUESTION) == IDYES
}

/// 「はい」を選んだら `true`。取り返しのつかない操作の確認用で、既定のボタンを「いいえ」にする。
pub fn ask_yes_no_warning(title: &str, message: &str) -> bool {
    message_box(title, message, MB_YESNO | MB_ICONWARNING | MB_DEFBUTTON2) == IDYES
}

fn message_box(title: &str, message: &str, style: MESSAGEBOX_STYLE) -> i32 {
    let title = wide(title);
    let message = wide(message);
    // SAFETY: どちらも NUL 終端済みで、呼び出し中は生存している。
    unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            message.as_ptr(),
            title.as_ptr(),
            style,
        )
    }
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}
