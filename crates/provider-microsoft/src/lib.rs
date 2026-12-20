//! Microsoft 365（OneDrive + Office for the web）用のプロバイダ実装。Microsoft Graph を使う。
//!
//! 編集用のファイルはアプリ専用フォルダ（OneDrive の `アプリ\CloudEdit`）に置き、
//! Office for the web で編集する。Office Open XML（xlsx / xlsm / docx / pptx）と OpenDocument は
//! そのまま、CSV / TSV は xlsx に変換されたものを扱う（変換は core の形式プロファイルが行う）。
//!
//! 旧形式（xls / doc / ppt）は直接編集できず、ユーザーがエディタで変換を選ぶと、同じフォルダに
//! 新形式のコピー（別の item ID）ができる。それを見つけられるように、旧形式のファイルは
//! 1 つずつ専用のフォルダに入れる。

mod auth;

use std::{fmt, sync::Arc};

use anyhow::{Context, Result, bail};
use cloudedit_core::{
    format::{Family, FormatProfile, converted_extension, sheet_names},
    provider::{CloudProvider, Locked, RemoteDoc, SaveChecks},
    secret::SecretStore,
};
use cloudedit_i18n::{err, t};
use cloudedit_oauth::Authenticator;
use serde::Deserialize;
use serde_json::json;

pub use auth::ClientConfig;

const GRAPH: &str = "https://graph.microsoft.com/v1.0";
/// アプリ専用フォルダ。
const APP_FOLDER: &str = "https://graph.microsoft.com/v1.0/me/drive/special/approot";
/// 1 回の PUT で送る上限。これを超えたらアップロードセッションを使う。
const SIMPLE_UPLOAD_LIMIT: usize = 4 * 1024 * 1024;
/// アップロードセッションで 1 回に送る大きさ（320 KiB の倍数にする決まり）。
const CHUNK_SIZE: usize = 320 * 1024 * 32;
/// エディタで開かれているか確かめるときに、一時的にファイル名に付ける文字。
const LOCK_CHECK_SUFFIX: &str = ".cloudedit-check";
const ITEM_FIELDS: &str = "id,name,webUrl,cTag";

pub struct OneDrive {
    http: reqwest::Client,
    auth: Authenticator,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct User {
    pub display_name: Option<String>,
    pub user_principal_name: Option<String>,
    pub mail: Option<String>,
}

impl fmt::Display for User {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let address = self
            .mail
            .as_deref()
            .or(self.user_principal_name.as_deref())
            .unwrap_or("");
        match &self.display_name {
            Some(name) => write!(f, "{name} <{address}>"),
            None => f.write_str(address),
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct DriveItem {
    id: String,
    name: String,
    web_url: String,
    c_tag: Option<String>,
}

/// フォルダの中のファイル。
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Child {
    #[serde(flatten)]
    item: DriveItem,
    /// UTC の ISO 8601 なので、文字列のまま新旧を比べられる。
    last_modified_date_time: String,
}

impl From<DriveItem> for RemoteDoc {
    fn from(item: DriveItem) -> Self {
        Self {
            id: item.id,
            name: item.name,
            editor_url: item.web_url,
            version: item.c_tag.unwrap_or_default(),
            folder: None,
        }
    }
}

impl OneDrive {
    pub fn new(client: ClientConfig, store: Arc<dyn SecretStore>) -> Self {
        let http = reqwest::Client::new();
        let auth = Authenticator::new(client.oauth_app(), http.clone(), store);
        Self { http, auth }
    }

    pub fn auth(&self) -> &Authenticator {
        &self.auth
    }

    pub async fn current_user(&self) -> Result<User> {
        let token = self.auth.access_token().await?;
        let resp = self
            .http
            .get(format!("{GRAPH}/me"))
            .query(&[("$select", "displayName,userPrincipalName,mail")])
            .bearer_auth(token)
            .send()
            .await?;
        Ok(check(resp).await?.json().await?)
    }

    /// `parent` はアップロード先のフォルダの URL。
    async fn upload_to(
        &self,
        token: &str,
        parent: &str,
        name: &str,
        bytes: &[u8],
    ) -> Result<DriveItem> {
        if bytes.len() <= SIMPLE_UPLOAD_LIMIT {
            self.upload_simple(token, parent, name, bytes).await
        } else {
            self.upload_large(token, parent, name, bytes).await
        }
    }

    async fn upload_simple(
        &self,
        token: &str,
        parent: &str,
        name: &str,
        bytes: &[u8],
    ) -> Result<DriveItem> {
        let resp = self
            .http
            .put(format!("{parent}:/{}:/content", encode_name(name)))
            // 同じ名前のファイルを同時に編集しても上書きしない。
            .query(&[
                ("@microsoft.graph.conflictBehavior", "rename"),
                ("$select", ITEM_FIELDS),
            ])
            .bearer_auth(token)
            .header(reqwest::header::CONTENT_TYPE, "application/octet-stream")
            .body(bytes.to_vec())
            .send()
            .await?;
        Ok(check(resp).await?.json().await?)
    }

    /// 大きなファイル用。セッションを作ってから、決まった大きさに分けて送る。
    async fn upload_large(
        &self,
        token: &str,
        parent: &str,
        name: &str,
        bytes: &[u8],
    ) -> Result<DriveItem> {
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct UploadSession {
            upload_url: String,
        }
        let resp = self
            .http
            .post(format!(
                "{parent}:/{}:/createUploadSession",
                encode_name(name)
            ))
            .bearer_auth(token)
            .json(&json!({ "item": { "@microsoft.graph.conflictBehavior": "rename" } }))
            .send()
            .await?;
        let session: UploadSession = check(resp).await?.json().await?;

        let total = bytes.len();
        let mut start = 0;
        loop {
            let end = (start + CHUNK_SIZE).min(total);
            // アップロード URL は認証済みなので、Authorization ヘッダーは付けない。
            let resp = self
                .http
                .put(&session.upload_url)
                .header(
                    reqwest::header::CONTENT_RANGE,
                    format!("bytes {start}-{}/{total}", end - 1),
                )
                .body(bytes[start..end].to_vec())
                .send()
                .await?;
            let resp = check(resp).await?;
            if end == total {
                let item: DriveItem = resp.json().await?;
                // 完了時の応答には cTag が含まれないことがあるので、取り直す。
                return self.item(token, &item.id).await;
            }
            start = end;
        }
    }

    async fn item(&self, token: &str, id: &str) -> Result<DriveItem> {
        let resp = self
            .http
            .get(format!("{GRAPH}/me/drive/items/{id}"))
            .query(&[("$select", ITEM_FIELDS)])
            .bearer_auth(token)
            .send()
            .await?;
        Ok(check(resp).await?.json().await?)
    }

    /// 専用のフォルダを作って、その中にアップロードする。
    async fn upload_in_folder(&self, token: &str, name: &str, bytes: &[u8]) -> Result<RemoteDoc> {
        #[derive(Deserialize)]
        struct Folder {
            id: String,
        }
        // `special/approot/children` には作れない（400 になる）ので、item ID で指定する。
        let resp = self
            .http
            .get(APP_FOLDER)
            .query(&[("$select", "id")])
            .bearer_auth(token)
            .send()
            .await?;
        let root: Folder = check(resp).await?.json().await?;
        let resp = self
            .http
            .post(format!("{GRAPH}/me/drive/items/{}/children", root.id))
            .bearer_auth(token)
            .json(&json!({
                "name": name,
                "folder": {},
                "@microsoft.graph.conflictBehavior": "rename",
            }))
            .send()
            .await?;
        let folder: Folder = check(resp).await?.json().await?;
        let parent = format!("{GRAPH}/me/drive/items/{}", folder.id);
        match self.upload_to(token, &parent, name, bytes).await {
            Ok(item) => Ok(RemoteDoc {
                folder: Some(folder.id),
                ..item.into()
            }),
            Err(e) => {
                let _ = self.delete_item(token, &folder.id).await;
                Err(e)
            }
        }
    }

    /// 専用のフォルダにある、エディタが変換したコピー。新しい順。
    async fn converted_copies(
        &self,
        folder: &str,
        profile: &dyn FormatProfile,
    ) -> Result<Vec<DriveItem>> {
        #[derive(Deserialize)]
        struct Children {
            value: Vec<Child>,
        }
        let token = self.auth.access_token().await?;
        let resp = self
            .http
            .get(format!("{GRAPH}/me/drive/items/{folder}/children"))
            .query(&[(
                "$select",
                format!("{ITEM_FIELDS},lastModifiedDateTime").as_str(),
            )])
            .bearer_auth(token)
            .send()
            .await?;
        let children: Children = check(resp).await?.json().await?;
        Ok(pick_converted(children.value, profile))
    }

    /// OneDrive のごみ箱に移る（誤操作から復元できる）。フォルダなら中身ごと移る。
    async fn delete_item(&self, token: &str, id: &str) -> Result<()> {
        let resp = self
            .http
            .delete(format!("{GRAPH}/me/drive/items/{id}"))
            .bearer_auth(token)
            .send()
            .await?;
        match resp.status() {
            // Office for the web で開いている間はロックされる（中のファイルが開いているフォルダも）。
            reqwest::StatusCode::LOCKED => Err(Locked.into()),
            // ユーザーが手動で削除した。
            reqwest::StatusCode::NOT_FOUND => Ok(()),
            _ => {
                check(resp).await?;
                Ok(())
            }
        }
    }
}

/// フォルダの中のファイルから、元の形式ではないもの（変換されたコピー）を新しい順に選ぶ。
fn pick_converted(mut children: Vec<Child>, profile: &dyn FormatProfile) -> Vec<DriveItem> {
    children.retain_mut(|child| {
        // 開いているかの確認の途中で終了すると、確認用の名前のまま残る。
        if let Some(name) = child.item.name.strip_suffix(LOCK_CHECK_SUFFIX) {
            child.item.name = name.to_owned();
        }
        converted_extension(profile, &child.item.name).is_some()
    });
    children.sort_by(|a, b| b.last_modified_date_time.cmp(&a.last_modified_date_time));
    children.into_iter().map(|c| c.item).collect()
}

impl CloudProvider for OneDrive {
    fn supports(&self, _profile: &dyn FormatProfile) -> bool {
        true
    }

    async fn upload(
        &self,
        name: &str,
        bytes: &[u8],
        profile: &dyn FormatProfile,
    ) -> Result<RemoteDoc> {
        // Excel で開くように、変換した CSV / TSV には xlsx の拡張子を付ける。
        let name = &match profile.family() {
            Family::DelimitedText => format!("{name}.xlsx"),
            _ => name.to_owned(),
        };
        let token = self.auth.access_token().await?;
        let uploaded = if profile.family() == Family::LegacyOffice {
            self.upload_in_folder(&token, name, bytes).await
        } else {
            self.upload_to(&token, APP_FOLDER, name, bytes)
                .await
                .map(RemoteDoc::from)
        };
        uploaded.context(err!("upload-failed"))
    }

    async fn edited_doc(&self, doc: &RemoteDoc, profile: &dyn FormatProfile) -> Result<RemoteDoc> {
        let Some(folder) = &doc.folder else {
            return Ok(doc.clone());
        };
        let copies = self.converted_copies(folder, profile).await?;
        let Some(copy) = copies.into_iter().next() else {
            bail!(err!("microsoft-not-converted"));
        };
        Ok(RemoteDoc {
            version: doc.version.clone(),
            folder: doc.folder.clone(),
            ..copy.into()
        })
    }

    async fn fetch(&self, doc: &RemoteDoc, _profile: &dyn FormatProfile) -> Result<Vec<u8>> {
        let token = self.auth.access_token().await?;
        // ダウンロード用の URL にリダイレクトされる（reqwest が自動でたどる）。
        let resp = self
            .http
            .get(format!("{GRAPH}/me/drive/items/{}/content", doc.id))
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

    async fn save_checks(&self, doc: &RemoteDoc, profile: &dyn FormatProfile) -> SaveChecks {
        if let Some(folder) = &doc.folder {
            // 元のファイルを開き直してもう一度変換すると、コピーが増える。
            return match self.converted_copies(folder, profile).await {
                Ok(copies) if copies.len() > 1 => SaveChecks {
                    warnings: vec![t!(
                        "microsoft-multiple-copies",
                        count = copies.len(),
                        name = doc.name.as_str()
                    )],
                    multiple_sheets: false,
                },
                _ => SaveChecks::default(),
            };
        }
        if profile.family() != Family::DelimitedText {
            return SaveChecks::default();
        }
        // 取得できない・読めないときは、このあとの取得で同じエラーになって止まる。
        match self.fetch(doc, profile).await.and_then(|b| sheet_names(&b)) {
            Ok(names) if names.len() > 1 => SaveChecks {
                warnings: vec![t!(
                    "multiple-sheets",
                    count = names.len(),
                    first = names[0].as_str(),
                    format = profile.name()
                )],
                multiple_sheets: true,
            },
            _ => SaveChecks::default(),
        }
    }

    /// CSV / TSV は xlsx に変換して置いてあるので、そのまま取得すれば全シートが入っている。
    async fn fetch_workbook(
        &self,
        doc: &RemoteDoc,
        profile: &dyn FormatProfile,
    ) -> Result<Vec<u8>> {
        self.fetch(doc, profile).await
    }

    /// Office for the web は、開いている間ファイルをロックし、編集を約 35 秒遅れてファイルに反映する
    /// （エディタの「保存済み」はファイルへの反映を意味しない）。タブを閉じると内容が確定し、
    /// ロックも外れる。ロックを直接調べる API はないので、ロック中は拒否される名前の変更を試し、
    /// 成功したらすぐ元に戻す（同じ名前への変更はロックを確かめないので使えない）。
    async fn is_open_in_editor(&self, doc: &RemoteDoc) -> Result<bool> {
        let token = self.auth.access_token().await?;
        let rename = |name: String| {
            self.http
                .patch(format!("{GRAPH}/me/drive/items/{}", doc.id))
                .query(&[("$select", "id")])
                .bearer_auth(&token)
                .json(&json!({ "name": name }))
                .send()
        };
        let resp = rename(format!("{}{LOCK_CHECK_SUFFIX}", doc.name)).await?;
        if resp.status() == reqwest::StatusCode::LOCKED {
            return Ok(true);
        }
        check(resp)
            .await
            .context(err!("microsoft-lock-check-failed"))?;
        let resp = rename(doc.name.clone()).await?;
        check(resp)
            .await
            .context(err!("microsoft-rename-back-failed"))?;
        Ok(false)
    }

    async fn current_version(&self, doc: &RemoteDoc) -> Result<String> {
        let token = self.auth.access_token().await?;
        Ok(self.item(&token, &doc.id).await?.c_tag.unwrap_or_default())
    }

    async fn delete(&self, doc: &RemoteDoc) -> Result<()> {
        let token = self.auth.access_token().await?;
        self.delete_item(&token, doc.folder.as_ref().unwrap_or(&doc.id))
            .await
    }
}

/// Graph のパス指定（`approot:/<name>:`）に入れるファイル名をエンコードする。
fn encode_name(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for b in name.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// 失敗レスポンスを、Graph が返したエラー本文付きの Error に変換する。
async fn check(resp: reqwest::Response) -> Result<reqwest::Response> {
    let status = resp.status();
    if status.is_success() {
        return Ok(resp);
    }
    let body = resp.text().await.unwrap_or_default();
    bail!(err!(
        "microsoft-graph-error",
        status = status.to_string(),
        body = body
    ))
}

#[cfg(test)]
mod tests {
    use cloudedit_core::format::XLS;

    use super::*;

    #[test]
    fn picks_converted_copies() {
        let child = |name: &str, time: &str| Child {
            item: DriveItem {
                id: name.into(),
                name: name.into(),
                web_url: String::new(),
                c_tag: None,
            },
            last_modified_date_time: time.into(),
        };
        let names = |children| -> Vec<String> {
            pick_converted(children, &XLS)
                .into_iter()
                .map(|i| i.name)
                .collect()
        };
        assert!(names(vec![child("a.xls", "2026-01-01T00:00:00Z")]).is_empty());
        assert_eq!(
            names(vec![
                child("a.xls", "2026-01-03T00:00:00Z"),
                child("a.xlsx", "2026-01-01T00:00:00Z"),
                child("a 1.XLSX.cloudedit-check", "2026-01-02T00:00:00Z"),
            ]),
            ["a 1.XLSX", "a.xlsx"]
        );
    }

    #[test]
    fn encodes_file_names() {
        assert_eq!(encode_name("book.xlsx"), "book.xlsx");
        assert_eq!(encode_name("a b#?.xlsx"), "a%20b%23%3F.xlsx");
        assert_eq!(encode_name("表.xlsx"), "%E8%A1%A8.xlsx");
    }
}
