//! 自己インストール: `%LOCALAPPDATA%\Programs\CloudEdit` に exe を置き、エクスプローラーに登録する。

use std::{
    env, fs,
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::Command,
    time::Duration,
};

use anyhow::{Context, Result, bail};
use cloudedit_core::{
    APP_NAME,
    file::file_name,
    format::{self, Family, Kind},
    provider::ProviderId,
    session::{Session, SessionStore},
    writeback::Backups,
};
use cloudedit_i18n::{describe, err, t, tr};
use cloudedit_platform_windows::{
    ask_yes_no, ask_yes_no_warning, package,
    registry::{self, FileType, MenuChoice, UninstallEntry},
    single_instance,
};

use crate::{
    cloud::{self, Clouds},
    gui, job,
};

const EXE_NAME: &str = "cloudedit.exe";
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
/// アンインストール時に、削除しそこねた一時ファイルを消すのに待つ長さ。
const PENDING_DELETE_TIMEOUT: Duration = Duration::from_secs(20);

pub fn install_dir() -> Result<PathBuf> {
    let dir = env::var_os("LOCALAPPDATA").context(err!("env-missing", name = "LOCALAPPDATA"))?;
    Ok(PathBuf::from(dir).join("Programs").join(APP_NAME))
}

/// Store 版から見て、以前の自己インストール版が残っていたら、アンインストールを勧める（断ったら
/// 二度と聞かない）。
///
/// パッケージの中からはレジストリの登録を消せない（書き込みがパッケージ専用の場所に移される）が、
/// パッケージの外の exe を起動すれば、その exe は普通に動く。そこで以前の版の `--uninstall` を
/// 起動し、確認も後片付けも以前の版に任せる。CloudEdit の起動中は（以前の版が起動中とみなして
/// 止まるので）聞かない。
pub fn offer_legacy_removal() {
    if !package::is_packaged() || single_instance::is_running() {
        return;
    }
    let Ok(exe) = install_dir().map(|dir| dir.join(EXE_NAME)) else {
        return;
    };
    let mut settings = cloud::Settings::load();
    if !exe.exists() || settings.legacy_install_declined {
        return;
    }
    if ask_yes_no(APP_NAME, &t!("legacy-uninstall-ask")) {
        // 以前の版のダイアログが閉じるまで待ってから、こちらのウィンドウを開く。
        let _ = Command::new(&exe).arg("--uninstall").status();
    } else {
        settings.legacy_install_declined = true;
        let _ = settings.save();
    }
}

/// 実行中の exe がインストール先のものか。
pub fn is_installed_copy() -> bool {
    match (env::current_exe(), install_dir()) {
        (Ok(exe), Ok(dir)) => same_path(&exe, &dir.join(EXE_NAME)),
        _ => false,
    }
}

/// 「プログラムから開く」に出す種類（アイコンを分ける単位、ProgID、名前の文言のキー、アイコンの ID）。
/// アイコンの ID は build.rs で埋め込むものと合わせる。
const FILE_TYPES: [(Group, &str, &str, u16); 5] = [
    (
        Group::Document,
        "CloudEdit.Document",
        "file-type-document",
        101,
    ),
    (
        Group::Spreadsheet,
        "CloudEdit.Spreadsheet",
        "file-type-spreadsheet",
        102,
    ),
    (
        Group::Presentation,
        "CloudEdit.Presentation",
        "file-type-presentation",
        103,
    ),
    (
        Group::Delimited("csv"),
        "CloudEdit.Csv",
        "file-type-csv",
        104,
    ),
    (
        Group::Delimited("tsv"),
        "CloudEdit.Tsv",
        "file-type-tsv",
        105,
    ),
];

/// アイコンを分ける単位。区切りテキストは表計算とは別にし、拡張子ごとに札の文字を変える。
#[derive(Debug, PartialEq)]
enum Group {
    Document,
    Spreadsheet,
    Presentation,
    Delimited(&'static str),
}

fn group_of(profile: &dyn format::FormatProfile, ext: &'static str) -> Group {
    match (profile.family(), profile.kind()) {
        (Family::DelimitedText, _) => Group::Delimited(ext),
        (_, Kind::Document) => Group::Document,
        (_, Kind::Spreadsheet) => Group::Spreadsheet,
        (_, Kind::Presentation) => Group::Presentation,
    }
}

/// 対応している拡張子を、アイコンの種類ごとに分ける。
fn file_types() -> Vec<FileType<'static>> {
    let mut types: Vec<(Group, FileType)> = FILE_TYPES
        .into_iter()
        .map(|(group, prog_id, name, icon_id)| {
            let file_type = FileType {
                prog_id,
                name: tr(name, &[]),
                icon_id,
                extensions: Vec::new(),
            };
            (group, file_type)
        })
        .collect();
    for profile in format::profiles() {
        for ext in profile.extensions() {
            let group = group_of(*profile, ext);
            let (_, file_type) = types
                .iter_mut()
                .find(|(g, _)| *g == group)
                .unwrap_or_else(|| panic!(".{ext} のアイコンの種類がありません"));
            file_type.extensions.push(ext);
        }
    }
    types.into_iter().map(|(_, t)| t).collect()
}

/// 右クリックの「クラウドを選んで編集」のサブメニュー。
/// Microsoft 365 の設定がなければ出さない（「プログラムから開く」だけで足りる）。
fn menu_choices() -> Vec<MenuChoice<'static>> {
    if !crate::cloud::microsoft_configured() {
        return Vec::new();
    }
    vec![
        MenuChoice {
            key: "google",
            label: "Google",
            args: "--provider=google",
        },
        MenuChoice {
            key: "microsoft",
            label: "Microsoft 365",
            args: "--provider=microsoft",
        },
    ]
}

fn extension_list() -> String {
    format::supported_extensions()
}

/// 表示言語を変えたときに、右クリックメニューとファイルの種類の名前を、その言語で登録し直す
/// （自己インストール版だけ。Store 版は Windows が manifest からその人の言語で出す）。
pub fn refresh_registration() -> Result<()> {
    if package::is_packaged() || !is_installed_copy() {
        return Ok(());
    }
    registry::register(
        &install_dir()?.join(EXE_NAME),
        &file_types(),
        &menu_choices(),
    )
}

/// インストール（すでにあれば更新）して、結果のメッセージを返す。
pub fn install() -> Result<String> {
    let dir = install_dir()?;
    fs::create_dir_all(&dir)
        .with_context(|| err!("install-dir-failed", path = dir.display().to_string()))?;
    let target = dir.join(EXE_NAME);
    let current = env::current_exe().context(err!("exe-path-unknown"))?;
    if !same_path(&current, &target) {
        replace_exe(&current, &target)?;
    }
    registry::register(&target, &file_types(), &menu_choices())?;
    let size_kb = fs::metadata(&target)
        .map(|m| (m.len() / 1024) as u32)
        .unwrap_or(0);
    registry::add_uninstall_entry(&UninstallEntry {
        exe: &target,
        install_dir: &dir,
        version: env!("CARGO_PKG_VERSION"),
        size_kb,
    })?;
    Ok(t!(
        "install-done",
        path = target.display().to_string(),
        extensions = extension_list()
    ))
}

/// アンインストールする。ユーザーが中止したら `None`。
///
/// 開発者以外が後片付けの手順を知らなくても済むように、ログイン情報と設定は必ず消す。
/// バックアップは元のファイルのコピーなので、尋ねてから消す。書き戻していない編集の記録は
/// 残す（もう一度インストールすれば、続きから保存・破棄できる）。
pub fn uninstall() -> Result<Option<String>> {
    if single_instance::is_running() {
        bail!(err!("uninstall-running"));
    }
    let data = gui::data_dir()?;
    let unsaved: Vec<Session> = SessionStore::new(data.join(gui::SESSIONS_DIR))
        .list()
        .into_iter()
        .filter(|s| s.remote.is_some())
        .collect();
    if !unsaved.is_empty() && !ask_yes_no_warning(APP_NAME, &unsaved_message(&unsaved)) {
        // 中止したら、保存か破棄をしてもらうために、編集中のファイルを表示する。
        if let Ok(exe) = env::current_exe() {
            let _ = Command::new(exe).spawn();
        }
        return Ok(None);
    }
    // 保存先はユーザーが選べるので、ほかのファイルがあっても CloudEdit が作ったフォルダだけを
    // 数え、消す。設定はこのあと消すので、先に読んでおく。
    let backups = cloud::Settings::load()
        .backup_dir()
        .ok()
        .map(|dir| Backups {
            dir,
            keep: gui::BACKUP_GENERATIONS,
        });
    let backup_count = backups.as_ref().map_or(0, |b| b.folders().len());
    let remove_backups = backups
        .as_ref()
        .filter(|_| backup_count > 0)
        .is_some_and(|b| {
            ask_yes_no_warning(
                APP_NAME,
                &t!(
                    "uninstall-backups-ask",
                    count = backup_count,
                    path = b.dir.display().to_string()
                ),
            )
        });

    registry::unregister(&file_types())?;
    registry::remove_uninstall_entry()?;

    let mut lines = vec![t!("uninstall-done")];
    // ここから先は失敗してもアンインストールは終わっているので、止めずに知らせる。
    if let Err(e) = sign_out(&data) {
        lines.push(t!("uninstall-signout-failed", error = describe(&e)));
    }
    if let Ok(dir) = cloud::config_dir() {
        let _ = fs::remove_file(dir.join(cloud::SETTINGS_FILE));
        // 開発者が置いた OAuth クライアントの設定などがあれば、フォルダーは残る。
        let _ = fs::remove_dir(&dir);
    }
    if let Some(b) = backups.as_ref().filter(|_| backup_count > 0) {
        if !remove_backups {
            lines.push(t!(
                "uninstall-backups-kept",
                path = b.dir.display().to_string()
            ));
        } else if let Err(e) = b.remove_all() {
            lines.push(t!("uninstall-backups-failed", error = describe(&e)));
        }
    }
    if !unsaved.is_empty() {
        lines.push(t!("uninstall-unsaved-kept"));
    }
    for name in [gui::SESSIONS_DIR, gui::PENDING_DELETES_DIR] {
        let _ = fs::remove_dir(data.join(name));
    }
    let _ = fs::remove_file(data.join(gui::NOTICES_FILE));
    let _ = fs::remove_dir(&data);

    let dir = install_dir()?;
    if dir.exists() {
        schedule_removal(&dir)?;
    }
    Ok(Some(lines.join("\n\n")))
}

fn unsaved_message(unsaved: &[Session]) -> String {
    const SHOWN: usize = 10;
    let mut names: Vec<String> = unsaved
        .iter()
        .take(SHOWN)
        .map(|s| t!("list-item", text = file_name(&s.local_path)))
        .collect();
    if unsaved.len() > SHOWN {
        names.push(t!("and-n-more", count = unsaved.len() - SHOWN));
    }
    t!(
        "uninstall-unsaved-ask",
        count = unsaved.len(),
        files = names.join("\n")
    )
}

/// 削除しそこねた一時ファイルを消してから、すべてのサービスからログアウトする。
fn sign_out(data: &Path) -> Result<()> {
    let rt = tokio::runtime::Runtime::new().context(err!("runtime-failed"))?;
    let clouds = Clouds::load();
    rt.block_on(async {
        // ログアウトすると消せなくなるので先に消す。オフラインでも止まらないように時間を区切る。
        let pending = SessionStore::new(data.join(gui::PENDING_DELETES_DIR));
        let _ = tokio::time::timeout(
            PENDING_DELETE_TIMEOUT,
            job::delete_pending(&pending, &clouds),
        )
        .await;
        for id in ProviderId::ALL {
            if clouds.logged_in(id) {
                clouds.logout(id).await?;
            }
        }
        Ok(())
    })
}

/// インストールせず、今の exe の場所のまま登録する（開発用）。
pub fn register_here() -> Result<String> {
    let exe = env::current_exe().context(err!("exe-path-unknown"))?;
    registry::register(&exe, &file_types(), &menu_choices())?;
    Ok(t!("register-done", path = exe.display().to_string()))
}

pub fn unregister() -> Result<String> {
    registry::unregister(&file_types())?;
    Ok(t!("unregister-done"))
}

/// 実行中の exe は削除できないが名前は変えられるので、古いものを退けてからコピーする。
fn replace_exe(source: &Path, target: &Path) -> Result<()> {
    let old = target.with_extension("exe.old");
    let _ = fs::remove_file(&old);
    if target.exists() && fs::remove_file(target).is_err() {
        fs::rename(target, &old).with_context(|| {
            err!(
                "install-replace-failed",
                path = target.display().to_string()
            )
        })?;
    }
    fs::copy(source, target)
        .with_context(|| err!("install-copy-failed", path = target.display().to_string()))?;
    Ok(())
}

/// このプロセスの終了後にインストール先フォルダを消す（実行中の exe は自分では消せない）。
fn schedule_removal(dir: &Path) -> Result<()> {
    let dir = dir.display().to_string();
    if dir.contains('"') || !dir.to_lowercase().ends_with(r"\programs\cloudedit") {
        bail!(err!("uninstall-unexpected-dir", path = dir));
    }
    Command::new("cmd.exe")
        .raw_arg(format!(
            "/d /c ping -n 4 127.0.0.1 >nul & rmdir /s /q \"{dir}\""
        ))
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .context(err!("uninstall-remove-failed"))?;
    Ok(())
}

fn same_path(a: &Path, b: &Path) -> bool {
    match (fs::canonicalize(a), fs::canonicalize(b)) {
        (Ok(a), Ok(b)) => a == b,
        _ => a.as_os_str().eq_ignore_ascii_case(b.as_os_str()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn prog_id_of(ext: &str) -> &'static str {
        file_types()
            .into_iter()
            .find(|t| t.extensions.contains(&ext))
            .map(|t| t.prog_id)
            .unwrap()
    }

    #[test]
    fn every_extension_has_one_file_type() {
        let types = file_types();
        let registered: Vec<&str> = types.iter().flat_map(|t| t.extensions.clone()).collect();
        let supported: Vec<&str> = format::profiles()
            .iter()
            .flat_map(|p| p.extensions())
            .copied()
            .collect();
        assert_eq!(registered.len(), supported.len());
        for ext in supported {
            assert!(registered.contains(&ext), ".{ext}");
        }
        assert!(types.iter().all(|t| !t.extensions.is_empty()));
    }

    /// Store 版の manifest の関連付けが、自己インストール版と同じ種類・拡張子になっているか。
    #[test]
    fn msix_manifest_matches_file_types() {
        let manifest = include_str!("../../../packaging/AppxManifest.xml");
        let associations: Vec<(&str, Vec<&str>)> = manifest
            .split("<uap3:FileTypeAssociation Name=\"")
            .skip(1)
            .map(|block| {
                let name = &block[..block.find('"').unwrap()];
                let body = &block[..block.find("</uap3:FileTypeAssociation>").unwrap()];
                let exts = body
                    .split("<uap:FileType>.")
                    .skip(1)
                    .map(|e| &e[..e.find('<').unwrap()])
                    .collect();
                (name, exts)
            })
            .collect();
        let types = file_types();
        assert_eq!(associations.len(), types.len());
        for file_type in types {
            let name = file_type
                .prog_id
                .trim_start_matches("CloudEdit.")
                .to_lowercase();
            let (_, exts) = associations
                .iter()
                .find(|(n, _)| *n == name)
                .unwrap_or_else(|| panic!("manifest に {name} がありません"));
            assert_eq!(*exts, file_type.extensions, "{name}");
        }
    }

    #[test]
    fn groups_by_kind() {
        for ext in ["docx", "doc", "odt"] {
            assert_eq!(prog_id_of(ext), "CloudEdit.Document");
        }
        for ext in ["xlsx", "xlsm", "xls", "ods"] {
            assert_eq!(prog_id_of(ext), "CloudEdit.Spreadsheet");
        }
        for ext in ["pptx", "ppt", "odp"] {
            assert_eq!(prog_id_of(ext), "CloudEdit.Presentation");
        }
        assert_eq!(prog_id_of("csv"), "CloudEdit.Csv");
        assert_eq!(prog_id_of("tsv"), "CloudEdit.Tsv");
    }
}
