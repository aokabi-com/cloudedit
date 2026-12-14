//! Google の OAuth クライアントの設定。認証の処理は `cloudedit-oauth` にある。

use std::{env, fs, path::Path};

use anyhow::{Context, Result};
use cloudedit_i18n::err;
use cloudedit_oauth::OAuthApp;
use serde::Deserialize;

const AUTH_URL: &str = "https://accounts.google.com/o/oauth2/v2/auth";
const TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
const REVOKE_URL: &str = "https://oauth2.googleapis.com/revoke";
/// アプリが作成・開いたファイルだけにアクセスできる非機密スコープ。
const SCOPE: &str = "https://www.googleapis.com/auth/drive.file";
const SECRET_KEY: &str = "google-token";

/// Google Cloud で作成した「デスクトップアプリ」の OAuth クライアント。
/// デスクトップアプリのクライアントシークレットは秘密として扱われない。
#[derive(Clone, Deserialize)]
pub struct ClientConfig {
    pub client_id: String,
    pub client_secret: String,
}

impl ClientConfig {
    /// 優先順: 環境変数 `CLOUDEDIT_CLIENT_ID` / `CLOUDEDIT_CLIENT_SECRET`
    /// → `<config_dir>/client_secret.json`（Google Cloud からダウンロードした形式）
    /// → `embedded`（ビルド時に exe に埋め込んだもの）。
    pub fn load(config_dir: &Path, embedded: Option<ClientConfig>) -> Result<Self> {
        if let (Ok(client_id), Ok(client_secret)) = (
            env::var("CLOUDEDIT_CLIENT_ID"),
            env::var("CLOUDEDIT_CLIENT_SECRET"),
        ) {
            return Ok(Self {
                client_id,
                client_secret,
            });
        }
        #[derive(Deserialize)]
        struct DownloadedFile {
            installed: ClientConfig,
        }
        let path = config_dir.join("client_secret.json");
        let text = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                return embedded.with_context(|| {
                    err!("google-client-missing", path = path.display().to_string())
                });
            }
            Err(e) => {
                return Err(e)
                    .with_context(|| err!("file-read-failed", path = path.display().to_string()));
            }
        };
        let file: DownloadedFile = serde_json::from_str(&text).with_context(|| {
            err!(
                "google-client-not-desktop",
                path = path.display().to_string()
            )
        })?;
        Ok(file.installed)
    }
}

impl ClientConfig {
    pub(crate) fn oauth_app(self) -> OAuthApp {
        OAuthApp {
            service: "Google",
            auth_url: AUTH_URL.into(),
            token_url: TOKEN_URL.into(),
            revoke_url: Some(REVOKE_URL),
            scope: SCOPE,
            // refresh_token を毎回受け取る。
            extra_auth_params: &[("access_type", "offline"), ("prompt", "consent")],
            redirect_host: "127.0.0.1",
            secret_key: SECRET_KEY,
            client_id: self.client_id,
            client_secret: Some(self.client_secret),
        }
    }
}
