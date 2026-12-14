//! OAuth 2.0（loopback リダイレクト + PKCE）によるデスクトップアプリ認証。Google と Microsoft で共有する。

use std::{
    collections::HashMap,
    net::Ipv4Addr,
    sync::Arc,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use anyhow::{Context, Result, anyhow, bail};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use cloudedit_core::secret::SecretStore;
use cloudedit_i18n::{err, t};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
    sync::Mutex,
    time::timeout,
};
use url::Url;

/// 期限切れ直前のトークンを使わないための余裕。
const EXPIRY_MARGIN_SECS: u64 = 60;
const LOGIN_TIMEOUT: Duration = Duration::from_secs(300);
/// トークンの失効を待つ長さ。オフラインでもログアウトが止まらないようにする。
const REVOKE_TIMEOUT: Duration = Duration::from_secs(10);

/// 認可サーバーとクライアントの設定。
pub struct OAuthApp {
    /// エラーメッセージに使うサービス名（例: `Google`）。
    pub service: &'static str,
    pub auth_url: String,
    pub token_url: String,
    /// トークンを失効させる URL。ない場合はローカルのトークンを消すだけ。
    pub revoke_url: Option<&'static str>,
    pub scope: &'static str,
    /// 認可 URL に追加するパラメータ。
    pub extra_auth_params: &'static [(&'static str, &'static str)],
    /// リダイレクト URI のホスト名（`127.0.0.1` か `localhost`）。どちらでも 127.0.0.1 で待ち受ける。
    pub redirect_host: &'static str,
    /// 資格情報マネージャーに保存するキー。
    pub secret_key: &'static str,
    pub client_id: String,
    /// 公開クライアント（Microsoft）では送らない。
    pub client_secret: Option<String>,
}

#[derive(Serialize, Deserialize)]
struct StoredToken {
    access_token: String,
    refresh_token: String,
    /// UNIX 秒。
    expires_at: u64,
}

#[derive(Deserialize)]
struct TokenResponse {
    access_token: String,
    expires_in: u64,
    refresh_token: Option<String>,
}

pub struct Authenticator {
    app: OAuthApp,
    http: reqwest::Client,
    store: Arc<dyn SecretStore>,
    /// 保管庫への読み書きを減らすためのキャッシュ。リフレッシュの重複も防ぐ。
    cached: Mutex<Option<StoredToken>>,
}

impl Authenticator {
    pub fn new(app: OAuthApp, http: reqwest::Client, store: Arc<dyn SecretStore>) -> Self {
        Self {
            app,
            http,
            store,
            cached: Mutex::new(None),
        }
    }

    pub fn is_logged_in(&self) -> Result<bool> {
        Ok(self.store.get(self.app.secret_key)?.is_some())
    }

    /// ブラウザで認可を受け、トークンを保存する。
    /// `show_auth_url` は認可 URL をユーザーに提示する（ブラウザを開くなど）。
    pub async fn login(&self, show_auth_url: impl FnOnce(&Url)) -> Result<()> {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await?;
        let redirect_uri = format!(
            "http://{}:{}",
            self.app.redirect_host,
            listener.local_addr()?.port()
        );
        let verifier = random_token(32)?;
        let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
        let state = random_token(16)?;

        let mut auth_url = Url::parse_with_params(
            &self.app.auth_url,
            &[
                ("client_id", self.app.client_id.as_str()),
                ("redirect_uri", &redirect_uri),
                ("response_type", "code"),
                ("scope", self.app.scope),
                ("code_challenge", &challenge),
                ("code_challenge_method", "S256"),
                ("state", &state),
            ],
        )?;
        auth_url
            .query_pairs_mut()
            .extend_pairs(self.app.extra_auth_params);
        show_auth_url(&auth_url);

        let code = timeout(LOGIN_TIMEOUT, wait_for_code(&listener, &state))
            .await
            .context(err!("login-timeout"))??;

        let resp: TokenResponse = self
            .token_request(&[
                ("code", code.as_str()),
                ("redirect_uri", &redirect_uri),
                ("grant_type", "authorization_code"),
                ("code_verifier", &verifier),
            ])
            .await?;
        let token = StoredToken {
            access_token: resp.access_token,
            refresh_token: resp.refresh_token.context(err!("login-no-refresh-token"))?,
            expires_at: now() + resp.expires_in,
        };
        self.save(&token)?;
        *self.cached.lock().await = Some(token);
        Ok(())
    }

    /// 有効なアクセストークンを返す。期限が近ければリフレッシュする。
    pub async fn access_token(&self) -> Result<String> {
        let mut guard = self.cached.lock().await;
        if guard.is_none() {
            *guard = self.load()?;
        }
        let token = guard
            .as_mut()
            .with_context(|| err!("not-logged-in", service = self.app.service))?;
        if token.expires_at > now() + EXPIRY_MARGIN_SECS {
            return Ok(token.access_token.clone());
        }

        let resp: TokenResponse = self
            .token_request(&[
                ("refresh_token", &token.refresh_token),
                ("grant_type", "refresh_token"),
            ])
            .await
            .with_context(|| err!("token-refresh-failed", service = self.app.service))?;
        token.access_token = resp.access_token;
        token.expires_at = now() + resp.expires_in;
        if let Some(refresh_token) = resp.refresh_token {
            token.refresh_token = refresh_token;
        }
        self.save(token)?;
        Ok(token.access_token.clone())
    }

    /// トークンを失効させ（ベストエフォート）、保管庫から削除する。
    pub async fn logout(&self) -> Result<()> {
        let mut guard = self.cached.lock().await;
        let token = match guard.take() {
            Some(token) => Some(token),
            None => self.load()?,
        };
        if let (Some(token), Some(url)) = (token, self.app.revoke_url) {
            // 失効に失敗しても（オフラインなど）ローカルの削除は進める。
            let _ = self
                .http
                .post(url)
                .form(&[("token", token.refresh_token.as_str())])
                .timeout(REVOKE_TIMEOUT)
                .send()
                .await;
        }
        self.store.delete(self.app.secret_key)
    }

    /// トークンエンドポイントに、クライアントの情報を付けて送る。
    async fn token_request(&self, params: &[(&str, &str)]) -> Result<TokenResponse> {
        let mut form: Vec<(&str, &str)> = vec![("client_id", &self.app.client_id)];
        if let Some(secret) = &self.app.client_secret {
            form.push(("client_secret", secret));
        }
        form.extend_from_slice(params);
        let resp = self
            .http
            .post(&self.app.token_url)
            .form(&form)
            .send()
            .await?;
        let status = resp.status();
        if !status.is_success() {
            let body = resp.text().await.unwrap_or_default();
            bail!(err!(
                "auth-server-error",
                service = self.app.service,
                status = status.to_string(),
                body = body,
            ));
        }
        Ok(resp.json().await?)
    }

    fn load(&self) -> Result<Option<StoredToken>> {
        self.store
            .get(self.app.secret_key)?
            .map(|json| serde_json::from_str(&json).context(err!("token-broken")))
            .transpose()
    }

    fn save(&self, token: &StoredToken) -> Result<()> {
        self.store
            .set(self.app.secret_key, &serde_json::to_string(token)?)
    }
}

/// loopback で認可サーバーからのリダイレクトを受け、認可コードを取り出す。
async fn wait_for_code(listener: &TcpListener, state: &str) -> Result<String> {
    loop {
        let (mut stream, _) = listener.accept().await?;
        let mut buf = vec![0u8; 8192];
        let n = stream.read(&mut buf).await?;
        let request = String::from_utf8_lossy(&buf[..n]);
        let Some(target) = request
            .lines()
            .next()
            .and_then(|l| l.split_whitespace().nth(1))
        else {
            continue;
        };
        let url = Url::parse(&format!("http://127.0.0.1{target}"))?;
        let query: HashMap<String, String> = url.query_pairs().into_owned().collect();
        if query.is_empty() {
            // favicon などの無関係なリクエスト。
            respond(&mut stream, "404 Not Found", "").await;
            continue;
        }

        let result = if query.get("state").map(String::as_str) != Some(state) {
            Err(anyhow!(err!("login-state-mismatch")))
        } else if let Some(error) = query.get("error") {
            Err(anyhow!(err!("login-denied", error = error.as_str())))
        } else {
            query.get("code").cloned().context(err!("login-no-code"))
        };
        let (status, message) = match result {
            Ok(_) => ("200 OK", t!("login-page-done")),
            Err(_) => ("400 Bad Request", t!("login-page-failed")),
        };
        respond(&mut stream, status, &message).await;
        return result;
    }
}

async fn respond(stream: &mut TcpStream, status: &str, message: &str) {
    let body = format!(
        "<!doctype html><html lang=\"{}\"><meta charset=\"utf-8\"><title>CloudEdit</title>\
         <body style=\"font-family:system-ui,sans-serif;display:grid;place-items:center;height:90vh\">\
         <p>{message}</p></body>",
        cloudedit_i18n::language()
    );
    let response = format!(
        "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    // ブラウザへの表示は補助的なものなので、失敗しても認証処理は続ける。
    let _ = stream.write_all(response.as_bytes()).await;
    let _ = stream.shutdown().await;
}

fn random_token(bytes: usize) -> Result<String> {
    let mut buf = vec![0u8; bytes];
    getrandom::fill(&mut buf).map_err(|e| err!("random-failed", error = e.to_string()))?;
    Ok(URL_SAFE_NO_PAD.encode(buf))
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
