//! Google Drive / Sheets / Docs / Slides 用のプロバイダ実装。

pub mod auth;
mod drive;

pub use drive::{GoogleDrive, User};

/// 失敗レスポンスを、Google が返したエラー本文付きの Error に変換する。
pub(crate) async fn check(resp: reqwest::Response) -> anyhow::Result<reqwest::Response> {
    let status = resp.status();
    if status.is_success() {
        return Ok(resp);
    }
    let body = resp.text().await.unwrap_or_default();
    anyhow::bail!(cloudedit_i18n::err!(
        "google-api-error",
        status = status.to_string(),
        body = body
    ))
}
