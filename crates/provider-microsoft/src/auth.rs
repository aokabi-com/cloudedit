//! Microsoft Entra ID のアプリ（公開クライアント）の設定。認証の処理は `cloudedit-oauth` にある。

use std::{env, fs, io, path::Path};

use anyhow::{Context, Result};
use cloudedit_i18n::err;
use cloudedit_oauth::OAuthApp;
use serde::Deserialize;

/// アプリ専用フォルダの読み書きと、ログイン中のユーザーの表示に必要な権限。
/// `offline_access` で refresh_token を受け取る。
const SCOPE: &str = "Files.ReadWrite.AppFolder User.Read offline_access";
const SECRET_KEY: &str = "microsoft-token";
const FILE_NAME: &str = "microsoft_client.json";

/// Entra ID に登録したアプリ。公開クライアントなのでシークレットはない。
#[derive(Clone, Deserialize)]
pub struct ClientConfig {
    pub client_id: String,
    /// `common`（個人と組織のアカウント）、`organizations`、`consumers`、またはテナント ID。
    #[serde(default = "default_tenant")]
    pub tenant: String,
}

fn default_tenant() -> String {
    "common".into()
}

impl ClientConfig {
    /// 優先順: 環境変数 `CLOUDEDIT_MICROSOFT_CLIENT_ID`（と `CLOUDEDIT_MICROSOFT_TENANT`）
    /// → `<config_dir>/microsoft_client.json` → `embedded`（ビルド時に exe に埋め込んだもの）。
    /// どれもなければ `None`（Microsoft 365 は使えない）。
    pub fn load(config_dir: &Path, embedded: Option<ClientConfig>) -> Result<Option<Self>> {
        if let Ok(client_id) = env::var("CLOUDEDIT_MICROSOFT_CLIENT_ID") {
            return Ok(Some(Self {
                client_id,
                tenant: env::var("CLOUDEDIT_MICROSOFT_TENANT").unwrap_or_else(|_| default_tenant()),
            }));
        }
        let path = config_dir.join(FILE_NAME);
        match fs::read_to_string(&path) {
            Ok(text) => serde_json::from_str(&text)
                .map(Some)
                .with_context(|| err!("file-read-failed", path = path.display().to_string())),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(embedded),
            Err(e) => {
                Err(e).with_context(|| err!("file-read-failed", path = path.display().to_string()))
            }
        }
    }

    pub(crate) fn oauth_app(self) -> OAuthApp {
        let base = format!(
            "https://login.microsoftonline.com/{}/oauth2/v2.0",
            self.tenant
        );
        OAuthApp {
            service: "Microsoft",
            auth_url: format!("{base}/authorize"),
            token_url: format!("{base}/token"),
            // 公開クライアントからトークンを失効させる API はない。
            revoke_url: None,
            scope: SCOPE,
            // 複数のアカウント（個人と仕事など）を使い分けられるように、毎回選ばせる。
            extra_auth_params: &[("prompt", "select_account")],
            // Entra ID のリダイレクト URI は `http://localhost`（ポート番号は無視される）。
            redirect_host: "localhost",
            secret_key: SECRET_KEY,
            client_id: self.client_id,
            client_secret: None,
        }
    }
}
