//! エクスプローラーとの連携（HKCU のみ。管理者権限は不要）。
//!
//! - 「プログラムから開く」の候補: 種類ごとの ProgID（`CloudEdit.Spreadsheet` など）と
//!   `.<ext>\OpenWithProgids`。ProgID ごとにアイコンと種類の名前を持つので、CloudEdit を
//!   既定のアプリにしても、エクスプローラーで文書・表計算などを見分けられる。
//!   普段はここから開く（Windows 11 では「プログラムから開く」が右クリックメニューの最上段にある）。
//! - 複数のサービスを使える場合は、サービスを選んで開くサブメニュー「クラウドを選んで編集」:
//!   `SystemFileAssociations\.<ext>\shell\CloudEdit.EditWith\shell\<サービス>`
//!   （既定のアプリが Excel のままでも表示される。Windows 11 では「その他のオプションを確認」の中）
//! - 「アプリと機能」のアンインストール項目

use std::{path::Path, ptr};

use anyhow::{Result, bail};
use cloudedit_core::APP_NAME;
use cloudedit_i18n::{err, t};
use windows_sys::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS, WIN32_ERROR};
use windows_sys::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, KEY_WRITE, REG_DWORD, REG_NONE, REG_OPTION_NON_VOLATILE, REG_SZ,
    REG_VALUE_TYPE, RegCloseKey, RegCreateKeyExW, RegDeleteKeyValueW, RegDeleteTreeW,
    RegSetValueExW,
};
use windows_sys::Win32::UI::Shell::{SHCNE_ASSOCCHANGED, SHCNF_IDLIST, SHChangeNotify};

const CLASSES: &str = r"Software\Classes";
/// 以前の版が登録していた、既定のサービスで開く右クリックメニューの項目。
/// 「プログラムから開く」と同じことができるのでやめた。更新・アンインストールのときに消す。
const LEGACY_VERB: &str = "CloudEdit.Edit";
/// 種類別の ProgID より前に「プログラムから開く」に出していた ProgID。
/// これを既定のアプリに選んだ人の関連付けが外れないよう、ProgID 自体は残す
/// （Windows が記録した既定のアプリは、アプリからは書き換えられない）。
const LEGACY_PROG_ID: &str = "CloudEdit.Edit";
const EXE_NAME: &str = "cloudedit.exe";
const UNINSTALL_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\CloudEdit";
/// CloudEdit を既定のアプリにしたときの、右クリックメニューの既定の項目の名前（`menu-edit`）は、
/// アプリ名よりクラウドで編集することを前に出し、サブメニュー（`menu-edit-with`）と対になる名前にする。
/// どちらも登録したときの表示言語で書き込む。
const SUBMENU_VERB: &str = "CloudEdit.EditWith";

/// 「プログラムから開く」に出す、ファイルの種類。
pub struct FileType<'a> {
    pub prog_id: &'a str,
    /// エクスプローラーの「種類」に表示される名前。
    pub name: String,
    /// exe に埋め込んだアイコンのリソース ID。
    pub icon_id: u16,
    /// ドットなし。
    pub extensions: Vec<&'a str>,
}

/// 右クリックのサブメニューの項目。
pub struct MenuChoice<'a> {
    /// レジストリのキー名。
    pub key: &'a str,
    pub label: &'a str,
    /// ファイルの前に付ける引数。
    pub args: &'a str,
}

/// `exe` を、`types` の拡張子の「プログラムから開く」に登録する。
/// `choices` が 2 つ以上あれば、サービスを選ぶ右クリックのサブメニューも追加する（なければ消す）。
pub fn register(exe: &Path, types: &[FileType], choices: &[MenuChoice]) -> Result<()> {
    let exe = exe.display().to_string();
    let command = format!("\"{exe}\" \"%1\"");
    let icon = format!("\"{exe}\",0");

    for file_type in types {
        // 負の数はインデックスではなくリソース ID を表す。
        let type_icon = format!("\"{exe}\",-{}", file_type.icon_id);
        register_prog_id(file_type.prog_id, &file_type.name, &type_icon, &command)?;
    }
    register_prog_id(LEGACY_PROG_ID, &t!("file-type-legacy"), &icon, &command)?;

    let app = format!(r"{CLASSES}\Applications\{EXE_NAME}");
    set_string(&app, Some("FriendlyAppName"), APP_NAME)?;
    set_string(&format!(r"{app}\DefaultIcon"), None, &icon)?;
    set_string(&format!(r"{app}\shell\open\command"), None, &command)?;
    // 「プログラムから開く」で exe として選ばれると、種類別の ProgID ではなく
    // `Applications\cloudedit.exe` が既定のアプリとして記録され、アイコンが 1 つになる。
    // 拡張子ごとの候補は OpenWithProgids だけで出す。
    delete_tree(&format!(r"{app}\SupportedTypes"))?;

    for file_type in types {
        for ext in &file_type.extensions {
            register_extension(ext, file_type.prog_id, &exe, &icon, choices)?;
        }
    }
    notify_associations_changed();
    Ok(())
}

fn register_prog_id(prog_id: &str, name: &str, icon: &str, command: &str) -> Result<()> {
    let prog = format!(r"{CLASSES}\{prog_id}");
    set_string(&prog, None, name)?;
    set_string(&format!(r"{prog}\DefaultIcon"), None, icon)?;
    set_string(&format!(r"{prog}\shell\open"), None, &t!("menu-edit"))?;
    set_string(&format!(r"{prog}\shell\open\command"), None, command)?;
    Ok(())
}

fn register_extension(
    ext: &str,
    prog_id: &str,
    exe: &str,
    icon: &str,
    choices: &[MenuChoice],
) -> Result<()> {
    let open_with = format!(r"{CLASSES}\.{ext}\OpenWithProgids");
    // 以前の版が登録した候補と二重に出ないよう、古い ProgID は候補から外す。
    delete_value(&open_with, LEGACY_PROG_ID)?;
    set_none(&open_with, prog_id)?;
    // 以前の版の項目を消す（更新したときに残らないように）。
    delete_tree(&format!(
        r"{CLASSES}\SystemFileAssociations\.{ext}\shell\{LEGACY_VERB}"
    ))?;

    let submenu = format!(r"{CLASSES}\SystemFileAssociations\.{ext}\shell\{SUBMENU_VERB}");
    // 項目が変わったときに古いものを残さないよう、毎回作り直す。
    delete_tree(&submenu)?;
    if choices.len() >= 2 {
        set_string(&submenu, Some("MUIVerb"), &t!("menu-edit-with"))?;
        set_string(&submenu, Some("Icon"), icon)?;
        // 空の SubCommands と、その下の shell キーでサブメニューになる。
        set_string(&submenu, Some("SubCommands"), "")?;
        for choice in choices {
            let item = format!(r"{submenu}\shell\{}", choice.key);
            set_string(&item, None, choice.label)?;
            set_string(&item, Some("MUIVerb"), choice.label)?;
            set_string(
                &format!(r"{item}\command"),
                None,
                &format!("\"{exe}\" {} \"%1\"", choice.args),
            )?;
        }
    }
    Ok(())
}

/// [`register`] で追加したものを消す。`.<ext>` キー自体や他のアプリの登録には触れない。
pub fn unregister(types: &[FileType]) -> Result<()> {
    delete_tree(&format!(r"{CLASSES}\{LEGACY_PROG_ID}"))?;
    delete_tree(&format!(r"{CLASSES}\Applications\{EXE_NAME}"))?;
    for file_type in types {
        delete_tree(&format!(r"{CLASSES}\{}", file_type.prog_id))?;
    }
    for ext in types.iter().flat_map(|t| &t.extensions) {
        let open_with = format!(r"{CLASSES}\.{ext}\OpenWithProgids");
        delete_value(&open_with, LEGACY_PROG_ID)?;
        for file_type in types {
            delete_value(&open_with, file_type.prog_id)?;
        }
        delete_tree(&format!(
            r"{CLASSES}\SystemFileAssociations\.{ext}\shell\{LEGACY_VERB}"
        ))?;
        delete_tree(&format!(
            r"{CLASSES}\SystemFileAssociations\.{ext}\shell\{SUBMENU_VERB}"
        ))?;
    }
    notify_associations_changed();
    Ok(())
}

/// 「アプリと機能」に表示するアンインストール項目。
pub struct UninstallEntry<'a> {
    pub exe: &'a Path,
    pub install_dir: &'a Path,
    pub version: &'a str,
    pub size_kb: u32,
}

pub fn add_uninstall_entry(entry: &UninstallEntry) -> Result<()> {
    let exe = entry.exe.display().to_string();
    set_string(UNINSTALL_KEY, Some("DisplayName"), APP_NAME)?;
    set_string(UNINSTALL_KEY, Some("DisplayVersion"), entry.version)?;
    set_string(UNINSTALL_KEY, Some("DisplayIcon"), &format!("\"{exe}\",0"))?;
    set_string(
        UNINSTALL_KEY,
        Some("InstallLocation"),
        &entry.install_dir.display().to_string(),
    )?;
    set_string(
        UNINSTALL_KEY,
        Some("UninstallString"),
        &format!("\"{exe}\" --uninstall"),
    )?;
    set_dword(UNINSTALL_KEY, "EstimatedSize", entry.size_kb)?;
    set_dword(UNINSTALL_KEY, "NoModify", 1)?;
    set_dword(UNINSTALL_KEY, "NoRepair", 1)?;
    Ok(())
}

pub fn remove_uninstall_entry() -> Result<()> {
    delete_tree(UNINSTALL_KEY)
}

fn notify_associations_changed() {
    // SAFETY: SHCNE_ASSOCCHANGED では項目の引数を使わない。
    unsafe {
        SHChangeNotify(
            SHCNE_ASSOCCHANGED as i32,
            SHCNF_IDLIST,
            ptr::null(),
            ptr::null(),
        )
    }
}

fn set_string(key: &str, name: Option<&str>, value: &str) -> Result<()> {
    let data: Vec<u8> = wide(value).iter().flat_map(|c| c.to_le_bytes()).collect();
    set_value(key, name, REG_SZ, &data)
}

fn set_dword(key: &str, name: &str, value: u32) -> Result<()> {
    set_value(key, Some(name), REG_DWORD, &value.to_le_bytes())
}

/// 値のない名前だけのエントリ（OpenWithProgids 用）。
fn set_none(key: &str, name: &str) -> Result<()> {
    set_value(key, Some(name), REG_NONE, &[])
}

fn set_value(key: &str, name: Option<&str>, kind: REG_VALUE_TYPE, data: &[u8]) -> Result<()> {
    let key_w = wide(key);
    let name_w = name.map(wide);
    let mut hkey: HKEY = ptr::null_mut();
    // SAFETY: 文字列はすべて NUL 終端済みで、呼び出し中は生存している。
    let err = unsafe {
        RegCreateKeyExW(
            HKEY_CURRENT_USER,
            key_w.as_ptr(),
            0,
            ptr::null(),
            REG_OPTION_NON_VOLATILE,
            KEY_WRITE,
            ptr::null(),
            &mut hkey,
            ptr::null_mut(),
        )
    };
    check(err, key)?;
    // SAFETY: hkey は直前に開いたキー。data は呼び出し中生存している。
    let err = unsafe {
        let err = RegSetValueExW(
            hkey,
            name_w.as_ref().map_or(ptr::null(), |n| n.as_ptr()),
            0,
            kind,
            data.as_ptr(),
            data.len() as u32,
        );
        RegCloseKey(hkey);
        err
    };
    check(err, key)
}

fn delete_tree(key: &str) -> Result<()> {
    let key_w = wide(key);
    // SAFETY: key_w は NUL 終端済み。
    let err = unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, key_w.as_ptr()) };
    if err == ERROR_FILE_NOT_FOUND {
        return Ok(());
    }
    check(err, key)
}

fn delete_value(key: &str, name: &str) -> Result<()> {
    let key_w = wide(key);
    let name_w = wide(name);
    // SAFETY: どちらも NUL 終端済み。
    let err = unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, key_w.as_ptr(), name_w.as_ptr()) };
    if err == ERROR_FILE_NOT_FOUND {
        return Ok(());
    }
    check(err, key)
}

fn check(err: WIN32_ERROR, key: &str) -> Result<()> {
    if err != ERROR_SUCCESS {
        bail!(err!(
            "registry-failed",
            key = format!(r"HKCU\{key}"),
            error = err
        ));
    }
    Ok(())
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}
