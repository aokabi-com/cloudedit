//! 見た目と表示言語に関わるシステムの設定。

use windows_sys::Win32::Graphics::Dwm::DwmGetColorizationColor;

/// Windows のアクセントカラー（RGB）。取得できなければ `None`。
pub fn accent_color() -> Option<[u8; 3]> {
    let mut argb = 0u32;
    let mut opaque = 0;
    // SAFETY: 2 つの出力先は有効な変数を指している。
    let hr = unsafe { DwmGetColorizationColor(&mut argb, &mut opaque) };
    (hr >= 0).then_some([(argb >> 16) as u8, (argb >> 8) as u8, argb as u8])
}

/// ユーザーの表示言語の優先順（`ja-JP`、`en-US` など）。取得できなければ空。
pub fn preferred_languages() -> Vec<String> {
    use windows_sys::Win32::Globalization::{GetUserPreferredUILanguages, MUI_LANGUAGE_NAME};

    let mut count = 0u32;
    let mut len = 0u32;
    // SAFETY: 1 回目はバッファなしで必要な長さを受け取る。
    if unsafe {
        GetUserPreferredUILanguages(
            MUI_LANGUAGE_NAME,
            &mut count,
            std::ptr::null_mut(),
            &mut len,
        )
    } == 0
    {
        return Vec::new();
    }
    let mut buf = vec![0u16; len as usize];
    // SAFETY: buf は len 文字分ある。
    if unsafe {
        GetUserPreferredUILanguages(MUI_LANGUAGE_NAME, &mut count, buf.as_mut_ptr(), &mut len)
    } == 0
    {
        return Vec::new();
    }
    // NUL 区切りで、最後は NUL が 2 つ続く。
    buf.split(|&c| c == 0)
        .filter(|s| !s.is_empty())
        .map(String::from_utf16_lossy)
        .collect()
}
