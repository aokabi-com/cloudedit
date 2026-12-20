//! Google と Microsoft 365 の振り分けと、既定のサービスの設定。

use std::{
    env, fs,
    path::{Path, PathBuf},
    sync::Arc,
};

use anyhow::{Context, Result, anyhow};
use cloudedit_core::secret::SecretStore;
use cloudedit_core::{
    APP_NAME,
    format::FormatProfile,
    provider::{CloudProvider, ProviderId, RemoteDoc, SaveChecks},
};
use cloudedit_i18n::{err, t, tr_all};
use cloudedit_oauth::Authenticator;
use cloudedit_platform_windows::{
    CredentialStore, ProtectedFileStore, documents_dir, package::is_packaged,
};
use cloudedit_provider_google::{GoogleDrive, auth::ClientConfig as GoogleClient};
use cloudedit_provider_microsoft::{ClientConfig as MicrosoftClient, OneDrive};
use serde::{Deserialize, Serialize};
use tokio::sync::watch;

/// `CloudProvider` は `dyn` にできないので、列挙型で振り分ける。
pub enum Cloud {
    Google(GoogleDrive),
    Microsoft(OneDrive),
}

impl Cloud {
    pub fn id(&self) -> ProviderId {
        match self {
            Self::Google(_) => ProviderId::Google,
            Self::Microsoft(_) => ProviderId::Microsoft,
        }
    }

    pub fn auth(&self) -> &Authenticator {
        match self {
            Self::Google(c) => c.auth(),
            Self::Microsoft(c) => c.auth(),
        }
    }

    /// エディタでの編集が少し遅れてファイルに反映され、エディタを閉じるまで内容が確定しない
    /// （Office for the web）。
    pub fn saves_lazily(&self) -> bool {
        matches!(self, Self::Microsoft(_))
    }

    pub async fn current_user(&self) -> Result<String> {
        Ok(match self {
            Self::Google(c) => c.current_user().await?.to_string(),
            Self::Microsoft(c) => c.current_user().await?.to_string(),
        })
    }
}

impl CloudProvider for Cloud {
    fn supports(&self, profile: &dyn FormatProfile) -> bool {
        match self {
            Self::Google(c) => c.supports(profile),
            Self::Microsoft(c) => c.supports(profile),
        }
    }

    async fn upload(
        &self,
        name: &str,
        bytes: &[u8],
        profile: &dyn FormatProfile,
    ) -> Result<RemoteDoc> {
        match self {
            Self::Google(c) => c.upload(name, bytes, profile).await,
            Self::Microsoft(c) => c.upload(name, bytes, profile).await,
        }
    }

    async fn fetch(&self, doc: &RemoteDoc, profile: &dyn FormatProfile) -> Result<Vec<u8>> {
        match self {
            Self::Google(c) => c.fetch(doc, profile).await,
            Self::Microsoft(c) => c.fetch(doc, profile).await,
        }
    }

    async fn edited_doc(&self, doc: &RemoteDoc, profile: &dyn FormatProfile) -> Result<RemoteDoc> {
        match self {
            Self::Google(c) => c.edited_doc(doc, profile).await,
            Self::Microsoft(c) => c.edited_doc(doc, profile).await,
        }
    }

    async fn save_checks(&self, doc: &RemoteDoc, profile: &dyn FormatProfile) -> SaveChecks {
        match self {
            Self::Google(c) => c.save_checks(doc, profile).await,
            Self::Microsoft(c) => c.save_checks(doc, profile).await,
        }
    }

    async fn fetch_workbook(
        &self,
        doc: &RemoteDoc,
        profile: &dyn FormatProfile,
    ) -> Result<Vec<u8>> {
        match self {
            Self::Google(c) => c.fetch_workbook(doc, profile).await,
            Self::Microsoft(c) => c.fetch_workbook(doc, profile).await,
        }
    }

    async fn is_open_in_editor(&self, doc: &RemoteDoc) -> Result<bool> {
        match self {
            Self::Google(c) => c.is_open_in_editor(doc).await,
            Self::Microsoft(c) => c.is_open_in_editor(doc).await,
        }
    }

    async fn current_version(&self, doc: &RemoteDoc) -> Result<String> {
        match self {
            Self::Google(c) => c.current_version(doc).await,
            Self::Microsoft(c) => c.current_version(doc).await,
        }
    }

    async fn delete(&self, doc: &RemoteDoc) -> Result<()> {
        match self {
            Self::Google(c) => c.delete(doc).await,
            Self::Microsoft(c) => c.delete(doc).await,
        }
    }
}

/// 使えるクラウドの一覧。設定がなくて使えないものは、使おうとしたときにエラーを返す。
pub struct Clouds {
    google: Result<Arc<Cloud>, String>,
    microsoft: Result<Arc<Cloud>, String>,
    /// 既定のサービス。設定ファイルと同じ値を持ち、変わったら知らせる。
    default: watch::Sender<Option<ProviderId>>,
}

impl Clouds {
    pub fn load() -> Self {
        let store = secret_store;
        let google = google_client()
            .map(|c| Arc::new(Cloud::Google(GoogleDrive::new(c, store()))))
            .map_err(|e| format!("{e:#}"));
        let microsoft = match microsoft_client() {
            Ok(Some(c)) => Ok(Arc::new(Cloud::Microsoft(OneDrive::new(c, store())))),
            Ok(None) => Err(
                "Microsoft 365 を使うための設定（Entra ID のアプリのクライアント ID）がありません。\
                 %APPDATA%\\CloudEdit\\microsoft_client.json を置くか、設定を埋め込んだ exe を使ってください"
                    .into(),
            ),
            Err(e) => Err(format!("{e:#}")),
        };
        let mut clouds = Self {
            google,
            microsoft,
            default: watch::Sender::new(None),
        };
        let saved = Settings::load()
            .default_provider
            .filter(|p| clouds.available(*p));
        clouds.default = watch::Sender::new(saved);
        clouds
    }

    pub fn get(&self, id: ProviderId) -> Result<Arc<Cloud>> {
        let entry = match id {
            ProviderId::Google => &self.google,
            ProviderId::Microsoft => &self.microsoft,
        };
        entry.clone().map_err(|e| anyhow!(e))
    }

    pub fn available(&self, id: ProviderId) -> bool {
        self.get(id).is_ok()
    }

    /// 2 つ以上のサービスを使い分けられる（行にサービス名を表示する）。
    pub fn multiple(&self) -> bool {
        ProviderId::ALL
            .iter()
            .filter(|p| self.available(**p))
            .count()
            > 1
    }

    /// 使うサービスを決める。指定があればそれ（既定は変えない）、なければ既定のサービス。
    /// 使えるサービスが 1 つだけならそれ。既定がまだ選ばれていなければ `None`（ユーザーに尋ねる）。
    pub fn choose(&self, requested: Option<ProviderId>) -> Option<ProviderId> {
        if requested.is_some() {
            return requested;
        }
        let usable: Vec<_> = ProviderId::ALL
            .into_iter()
            .filter(|p| self.available(*p))
            .collect();
        if let [only] = usable.as_slice() {
            return Some(*only);
        }
        self.default_provider()
    }

    /// 既定のサービス（使えないものは除く）。
    pub fn default_provider(&self) -> Option<ProviderId> {
        *self.default.borrow()
    }

    /// 既定のサービスを変え、選ばれるのを待っている行にも知らせる。
    pub fn set_default(&self, provider: ProviderId) {
        Settings::set_default(provider);
        self.default.send_replace(Some(provider));
    }

    /// 既定のサービスが選ばれるのを待つための受け口。
    pub fn watch_default(&self) -> watch::Receiver<Option<ProviderId>> {
        self.default.subscribe()
    }

    pub fn logged_in(&self, id: ProviderId) -> bool {
        self.get(id)
            .is_ok_and(|c| c.auth().is_logged_in().unwrap_or(false))
    }

    /// ログアウトする。
    pub async fn logout(&self, id: ProviderId) -> Result<()> {
        // 既定のサービスは残す（次に開くときにログインを求める）。
        self.get(id)?.auth().logout().await
    }
}

/// 設定ファイルの名前（`config_dir()` の中。Store 版では `gui::data_dir()` の中）。
pub const SETTINGS_FILE: &str = "settings.json";

/// ログイン情報の保管場所。
///
/// 資格情報マネージャーに書いたものは MSIX パッケージをアンインストールしても残るので、
/// Store 版ではパッケージ専用のフォルダに暗号化して置く。
fn secret_store() -> Arc<dyn SecretStore> {
    if is_packaged()
        && let Ok(dir) = crate::gui::data_dir()
    {
        // data_dir はパッケージ専用のフォルダ（アンインストールで消える）。
        return Arc::new(ProtectedFileStore::new(dir.join("secrets")));
    }
    Arc::new(CredentialStore)
}

/// `%APPDATA%\CloudEdit\settings.json`。
#[derive(Default, Serialize, Deserialize)]
pub struct Settings {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_provider: Option<ProviderId>,
    /// バックアップの保存先。`None` なら既定（[`default_backup_dir`]）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub backup_dir: Option<PathBuf>,
    /// Store 版で、以前の自己インストール版のアンインストールを断った。
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub legacy_install_declined: bool,
    /// 設定欄で選んだ表示言語（`en`、`ja` など）。`None` なら Windows の設定に合わせる。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
}

impl Settings {
    fn path() -> Result<PathBuf> {
        // Store 版は、アンインストールで消えるパッケージ専用のフォルダに置く。
        let dir = if is_packaged() {
            crate::gui::data_dir()?
        } else {
            config_dir()?
        };
        Ok(dir.join(SETTINGS_FILE))
    }

    /// 読めなければ既定値（設定がない人と同じ動作）。
    pub fn load() -> Self {
        Self::path()
            .ok()
            .and_then(|p| fs::read(p).ok())
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }

    /// 既定のサービスを変える。保存できなくても編集は続けられるので、失敗は無視する。
    fn set_default(provider: ProviderId) {
        let mut settings = Self::load();
        if settings.default_provider != Some(provider) {
            settings.default_provider = Some(provider);
            let _ = settings.save();
        }
    }

    /// 表示言語を変える。`None` なら Windows の設定に合わせる。
    pub fn set_language(language: Option<String>) -> Result<()> {
        let mut settings = Self::load();
        settings.language = language;
        settings.save()
    }

    /// バックアップの保存先。
    pub fn backup_dir(&self) -> Result<PathBuf> {
        match &self.backup_dir {
            Some(dir) => Ok(dir.clone()),
            None => default_backup_dir(),
        }
    }

    /// バックアップの保存先を変える。既定と同じ場所なら既定に戻す（ドキュメントを
    /// 移したときに付いていくように）。
    pub fn set_backup_dir(dir: PathBuf) -> Result<()> {
        let mut settings = Self::load();
        settings.backup_dir = match default_backup_dir() {
            Ok(default) if default == dir => None,
            _ => Some(dir),
        };
        settings.save()
    }

    pub fn save(&self) -> Result<()> {
        let path = Self::path()?;
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)
                .with_context(|| err!("folder-create-failed", path = dir.display().to_string()))?;
        }
        fs::write(&path, serde_json::to_vec_pretty(self)?)
            .with_context(|| err!("settings-save-failed", path = path.display().to_string()))
    }
}

/// 既定のバックアップの保存先（ドキュメントの中）。見つけやすい場所に置き、
/// アンインストールしても残るようにする。
///
/// フォルダ名は表示する言語で付ける。表示言語を変えても前のフォルダを使い続けるように、
/// ほかの言語の名前のフォルダがすでにあれば、そちらを使う。
pub fn default_backup_dir() -> Result<PathBuf> {
    let docs = documents_dir().context(err!("documents-unknown"))?;
    let current = docs.join(t!("backup-folder"));
    if current.exists() {
        return Ok(current);
    }
    Ok(tr_all("backup-folder")
        .into_iter()
        .map(|name| docs.join(name))
        .find(|dir| dir.exists())
        .unwrap_or(current))
}

/// 画面に出すパス。ドキュメントの中なら「ドキュメント\…」と短く書く。
pub fn display_path(path: &Path) -> String {
    match documents_dir().and_then(|docs| path.strip_prefix(docs).ok().map(Path::to_path_buf)) {
        Some(rest) if rest.as_os_str().is_empty() => t!("documents-folder"),
        Some(rest) => format!("{}\\{}", t!("documents-folder"), rest.display()),
        None => path.display().to_string(),
    }
}

/// `%APPDATA%\CloudEdit`。client_secret.json などの設定を置く。
pub fn config_dir() -> Result<PathBuf> {
    let appdata = env::var_os("APPDATA").context(err!("env-missing", name = "APPDATA"))?;
    Ok(PathBuf::from(appdata).join(APP_NAME))
}

/// ビルド時に埋め込んだ OAuth クライアント（build.rs 参照）。
fn embedded_google() -> Option<GoogleClient> {
    Some(GoogleClient {
        client_id: option_env!("CLOUDEDIT_EMBEDDED_CLIENT_ID")?.to_owned(),
        client_secret: option_env!("CLOUDEDIT_EMBEDDED_CLIENT_SECRET")?.to_owned(),
    })
}

fn embedded_microsoft() -> Option<MicrosoftClient> {
    Some(MicrosoftClient {
        client_id: option_env!("CLOUDEDIT_EMBEDDED_MICROSOFT_CLIENT_ID")?.to_owned(),
        tenant: option_env!("CLOUDEDIT_EMBEDDED_MICROSOFT_TENANT")
            .unwrap_or("common")
            .to_owned(),
    })
}

fn google_client() -> Result<GoogleClient> {
    GoogleClient::load(&config_dir()?, embedded_google())
}

fn microsoft_client() -> Result<Option<MicrosoftClient>> {
    MicrosoftClient::load(&config_dir()?, embedded_microsoft())
}

/// Microsoft 365 の設定があるか（右クリックメニューにサービスの選択を出すか）。
pub fn microsoft_configured() -> bool {
    matches!(microsoft_client(), Ok(Some(_)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backup_dir_defaults_to_documents() {
        let settings: Settings = serde_json::from_str("{}").unwrap();
        let dir = settings.backup_dir().unwrap();
        assert_eq!(dir.parent(), documents_dir().as_deref());
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        assert!(tr_all("backup-folder").contains(&name), "{name}");
        assert_eq!(
            display_path(&dir),
            format!("{}\\{name}", t!("documents-folder"))
        );
        // 既定のままなら保存しない（ドキュメントを移したときに付いていくように）。
        assert_eq!(serde_json::to_string(&settings).unwrap(), "{}");
    }

    #[test]
    fn chosen_backup_dir() {
        let settings: Settings = serde_json::from_str(r#"{"backup_dir":"E:\\backup"}"#).unwrap();
        let dir = settings.backup_dir().unwrap();
        assert_eq!(dir, PathBuf::from(r"E:\backup"));
        assert_eq!(display_path(&dir), r"E:\backup");
    }
}
