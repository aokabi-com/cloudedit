use std::{fmt, sync::Arc};

use anyhow::{Context, Result};
use cloudedit_core::{
    format::{Family, FormatProfile, Kind, XLSX},
    provider::{CloudProvider, RemoteDoc, SaveChecks},
    secret::SecretStore,
};
use cloudedit_i18n::{err, t};
use cloudedit_oauth::Authenticator;
use serde::Deserialize;
use serde_json::json;

use crate::auth::ClientConfig;
use crate::check;

const API: &str = "https://www.googleapis.com/drive/v3";
const SHEETS_API: &str = "https://sheets.googleapis.com/v4";
const UPLOAD_API: &str = "https://www.googleapis.com/upload/drive/v3";
/// multipart アップロードの上限。これを超えたら resumable にする。
const MULTIPART_LIMIT: usize = 5 * 1024 * 1024;
const FILE_FIELDS: &str = "id,name,webViewLink,modifiedTime";

/// Google Drive クライアント。HTTP 接続はトークン取得と API 呼び出しで共有する。
pub struct GoogleDrive {
    http: reqwest::Client,
    auth: Authenticator,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct User {
    pub display_name: String,
    pub email_address: String,
}

impl fmt::Display for User {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} <{}>", self.display_name, self.email_address)
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct DriveFile {
    id: String,
    name: String,
    web_view_link: Option<String>,
    modified_time: String,
}

impl From<DriveFile> for RemoteDoc {
    fn from(f: DriveFile) -> Self {
        let editor_url = f
            .web_view_link
            .unwrap_or_else(|| format!("https://drive.google.com/file/d/{}/view", f.id));
        Self {
            id: f.id,
            name: f.name,
            editor_url,
            version: f.modified_time,
            folder: None,
        }
    }
}

impl GoogleDrive {
    pub fn new(client: ClientConfig, store: Arc<dyn SecretStore>) -> Self {
        let http = reqwest::Client::new();
        let auth = Authenticator::new(client.oauth_app(), http.clone(), store);
        Self { http, auth }
    }

    pub fn auth(&self) -> &Authenticator {
        &self.auth
    }

    pub async fn current_user(&self) -> Result<User> {
        #[derive(Deserialize)]
        struct About {
            user: User,
        }
        let token = self.auth.access_token().await?;
        let resp = self
            .http
            .get(format!("{API}/about"))
            .query(&[("fields", "user(displayName,emailAddress)")])
            .bearer_auth(token)
            .send()
            .await?;
        Ok(check(resp).await?.json::<About>().await?.user)
    }

    /// メタデータと本文を 1 往復で送る。
    async fn upload_multipart(
        &self,
        token: &str,
        metadata: &serde_json::Value,
        mime_type: &str,
        bytes: &[u8],
    ) -> Result<DriveFile> {
        let boundary = format!("cloudedit-{:016x}", rand_u64());
        let mut body = Vec::with_capacity(bytes.len() + 512);
        body.extend_from_slice(
            format!(
                "--{boundary}\r\nContent-Type: application/json; charset=UTF-8\r\n\r\n{metadata}\r\n\
                 --{boundary}\r\nContent-Type: {mime_type}\r\n\r\n"
            )
            .as_bytes(),
        );
        body.extend_from_slice(bytes);
        body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());

        let resp = self
            .http
            .post(format!("{UPLOAD_API}/files"))
            .query(&[("uploadType", "multipart"), ("fields", FILE_FIELDS)])
            .bearer_auth(token)
            .header(
                reqwest::header::CONTENT_TYPE,
                format!("multipart/related; boundary={boundary}"),
            )
            .body(body)
            .send()
            .await?;
        Ok(check(resp).await?.json().await?)
    }

    /// 大きなファイル用。セッションを作ってから本文を 1 回で送る。
    async fn upload_resumable(
        &self,
        token: &str,
        metadata: &serde_json::Value,
        mime_type: &str,
        bytes: &[u8],
    ) -> Result<DriveFile> {
        let resp = self
            .http
            .post(format!("{UPLOAD_API}/files"))
            .query(&[("uploadType", "resumable"), ("fields", FILE_FIELDS)])
            .bearer_auth(token)
            .header("X-Upload-Content-Type", mime_type)
            .json(metadata)
            .send()
            .await?;
        let session = check(resp)
            .await?
            .headers()
            .get(reqwest::header::LOCATION)
            .and_then(|v| v.to_str().ok())
            .context(err!("upload-no-url"))?
            .to_owned();
        let resp = self
            .http
            .put(session)
            .header(reqwest::header::CONTENT_TYPE, mime_type)
            .body(bytes.to_vec())
            .send()
            .await?;
        Ok(check(resp).await?.json().await?)
    }
}

/// Office 形式はそのまま（Office 編集モード）、それ以外は Google の形式に変換して編集する。
fn converts(profile: &dyn FormatProfile) -> bool {
    match profile.family() {
        Family::Office | Family::LegacyOffice => false,
        Family::OpenDocument | Family::DelimitedText => true,
    }
}

fn google_type(kind: Kind) -> &'static str {
    match kind {
        Kind::Spreadsheet => "application/vnd.google-apps.spreadsheet",
        Kind::Document => "application/vnd.google-apps.document",
        Kind::Presentation => "application/vnd.google-apps.presentation",
    }
}

impl CloudProvider for GoogleDrive {
    fn supports(&self, _profile: &dyn FormatProfile) -> bool {
        true
    }

    async fn upload(
        &self,
        name: &str,
        bytes: &[u8],
        profile: &dyn FormatProfile,
    ) -> Result<RemoteDoc> {
        let token = self.auth.access_token().await?;
        let mime_type = profile.mime_type();
        let mut metadata = json!({
            "name": name,
            // 後でセッション復旧や掃除をするときの目印。
            "appProperties": { "cloudedit": "1" },
        });
        if converts(profile) {
            metadata["mimeType"] = google_type(profile.kind()).into();
        }
        let f = if bytes.len() <= MULTIPART_LIMIT {
            self.upload_multipart(&token, &metadata, mime_type, bytes)
                .await
        } else {
            self.upload_resumable(&token, &metadata, mime_type, bytes)
                .await
        }
        .context(err!("upload-failed"))?;
        Ok(f.into())
    }

    async fn fetch(&self, doc: &RemoteDoc, profile: &dyn FormatProfile) -> Result<Vec<u8>> {
        let token = self.auth.access_token().await?;
        let req = if converts(profile) {
            self.http
                .get(format!("{API}/files/{}/export", doc.id))
                .query(&[("mimeType", profile.mime_type())])
        } else {
            self.http
                .get(format!("{API}/files/{}", doc.id))
                .query(&[("alt", "media")])
        };
        let resp = req.bearer_auth(token).send().await?;
        let bytes = check(resp)
            .await
            .context(err!("download-failed"))?
            .bytes()
            .await?;
        Ok(bytes.to_vec())
    }

    async fn save_checks(&self, doc: &RemoteDoc, profile: &dyn FormatProfile) -> SaveChecks {
        if profile.family() != Family::DelimitedText {
            return SaveChecks::default();
        }
        match self.sheet_titles(doc).await {
            Ok(titles) if titles.len() > 1 => SaveChecks {
                warnings: vec![t!(
                    "multiple-sheets",
                    count = titles.len(),
                    first = titles[0].as_str(),
                    format = profile.name()
                )],
                multiple_sheets: true,
            },
            Ok(_) => SaveChecks::default(),
            Err(e) => SaveChecks {
                warnings: vec![t!("google-sheets-check-failed", error = format!("{e:#}"))],
                multiple_sheets: false,
            },
        }
    }

    /// CSV / TSV は Google スプレッドシートに変換してあるので、xlsx でエクスポートする
    /// （エクスポートできる大きさには上限があり、超えると API のエラーになる）。
    async fn fetch_workbook(
        &self,
        doc: &RemoteDoc,
        _profile: &dyn FormatProfile,
    ) -> Result<Vec<u8>> {
        let token = self.auth.access_token().await?;
        let resp = self
            .http
            .get(format!("{API}/files/{}/export", doc.id))
            .query(&[("mimeType", XLSX.mime_type())])
            .bearer_auth(token)
            .send()
            .await?;
        let bytes = check(resp)
            .await
            .context(err!("download-failed"))?
            .bytes()
            .await?;
        Ok(bytes.to_vec())
    }

    async fn current_version(&self, doc: &RemoteDoc) -> Result<String> {
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Modified {
            modified_time: String,
        }
        let token = self.auth.access_token().await?;
        let resp = self
            .http
            .get(format!("{API}/files/{}", doc.id))
            .query(&[("fields", "modifiedTime")])
            .bearer_auth(token)
            .send()
            .await?;
        Ok(check(resp).await?.json::<Modified>().await?.modified_time)
    }

    /// 完全削除ではなくゴミ箱に移す（誤操作から復元できるように）。
    async fn delete(&self, doc: &RemoteDoc) -> Result<()> {
        let token = self.auth.access_token().await?;
        let resp = self
            .http
            .patch(format!("{API}/files/{}", doc.id))
            .query(&[("fields", "id")])
            .bearer_auth(token)
            .json(&json!({ "trashed": true }))
            .send()
            .await?;
        check(resp).await?;
        Ok(())
    }
}

impl GoogleDrive {
    /// スプレッドシートのシート名を、タブの並び順で返す。
    async fn sheet_titles(&self, doc: &RemoteDoc) -> Result<Vec<String>> {
        #[derive(Deserialize)]
        struct Spreadsheet {
            sheets: Vec<Sheet>,
        }
        #[derive(Deserialize)]
        struct Sheet {
            properties: SheetProperties,
        }
        #[derive(Deserialize)]
        struct SheetProperties {
            title: String,
        }
        let token = self.auth.access_token().await?;
        let resp = self
            .http
            .get(format!("{SHEETS_API}/spreadsheets/{}", doc.id))
            .query(&[("fields", "sheets.properties.title")])
            .bearer_auth(token)
            .send()
            .await?;
        let spreadsheet: Spreadsheet = check(resp).await?.json().await?;
        Ok(spreadsheet
            .sheets
            .into_iter()
            .map(|s| s.properties.title)
            .collect())
    }
}

fn rand_u64() -> u64 {
    let mut buf = [0u8; 8];
    // 境界文字列が本文と衝突しにくければよいので、失敗時は固定値でも問題ない。
    let _ = getrandom::fill(&mut buf);
    u64::from_le_bytes(buf)
}
