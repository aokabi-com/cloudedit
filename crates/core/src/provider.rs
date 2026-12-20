//! クラウドストレージ / エディタの抽象。

use std::{fmt, future::Future};

use anyhow::Result;
use cloudedit_i18n::t;
use serde::{Deserialize, Serialize};

use crate::format::FormatProfile;

/// どのクラウドで編集するか。セッションに保存するので、値の名前は変えない。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ProviderId {
    /// 記録のない古いセッションは Google で始めたもの。
    #[default]
    Google,
    Microsoft,
}

impl ProviderId {
    pub const ALL: [ProviderId; 2] = [ProviderId::Google, ProviderId::Microsoft];

    /// コマンドラインや設定ファイルで使う名前。
    pub fn key(self) -> &'static str {
        match self {
            Self::Google => "google",
            Self::Microsoft => "microsoft",
        }
    }

    /// 画面に出すサービス名。
    pub fn name(self) -> &'static str {
        match self {
            Self::Google => "Google",
            Self::Microsoft => "Microsoft 365",
        }
    }

    /// 「〜にログインしてください」に使うアカウントの名前。
    pub fn account(self) -> String {
        match self {
            Self::Google => t!("account-google"),
            Self::Microsoft => t!("account-microsoft"),
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|p| p.key().eq_ignore_ascii_case(s))
    }

    pub fn other(self) -> Self {
        match self {
            Self::Google => Self::Microsoft,
            Self::Microsoft => Self::Google,
        }
    }
}

impl fmt::Display for ProviderId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// エディタで開かれていてロックされているため、今は削除できない。
/// エディタ（ブラウザのタブ）を閉じれば削除できる。
#[derive(Debug)]
pub struct Locked;

impl fmt::Display for Locked {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&t!("cloud-file-locked"))
    }
}

impl std::error::Error for Locked {}

/// クラウド上に置いた編集用ファイル。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RemoteDoc {
    pub id: String,
    pub name: String,
    /// ブラウザで開くエディタの URL。
    pub editor_url: String,
    /// 内容の版を表す不透明な値。値が変われば編集されたとみなす。
    pub version: String,
    /// このファイルだけを入れるために作ったフォルダの ID。片付けるときはフォルダごと消す。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub folder: Option<String>,
}

/// 保存の前に確かめたこと。
#[derive(Debug, Default)]
pub struct SaveChecks {
    /// ユーザーに伝えるべき注意点。空でなければ、保存の前に確認を求める。
    pub warnings: Vec<String>,
    /// CSV / TSV で、シートが 2 枚以上ある。全シートを xlsx で別名保存することもできる
    /// （[`CloudProvider::fetch_workbook`]）。
    pub multiple_sheets: bool,
}

/// 形式ごとのアップロード・取得の方法は、プロバイダーが [`FormatProfile::family`] などから決める。
pub trait CloudProvider {
    /// この形式を編集できるか。
    fn supports(&self, profile: &dyn FormatProfile) -> bool;

    fn upload(
        &self,
        name: &str,
        bytes: &[u8],
        profile: &dyn FormatProfile,
    ) -> impl Future<Output = Result<RemoteDoc>> + Send;

    fn fetch(
        &self,
        doc: &RemoteDoc,
        profile: &dyn FormatProfile,
    ) -> impl Future<Output = Result<Vec<u8>>> + Send;

    /// 実際に編集されているファイル。エディタがアップロードしたファイルを直接編集せず、
    /// 変換したコピーを編集するとき（Office for the web の旧形式）は、そのコピーを返す。
    /// [`RemoteDoc::version`] は引数のファイルのままなので、コピーがあれば編集されたとみなされる。
    fn edited_doc(
        &self,
        doc: &RemoteDoc,
        _profile: &dyn FormatProfile,
    ) -> impl Future<Output = Result<RemoteDoc>> + Send {
        let doc = doc.clone();
        async { Ok(doc) }
    }

    /// 取得する前にユーザーに伝えるべき注意点
    /// （例: CSV でエクスポートすると先頭のシートしか残らない）。
    fn save_checks(
        &self,
        _doc: &RemoteDoc,
        _profile: &dyn FormatProfile,
    ) -> impl Future<Output = SaveChecks> + Send {
        async { SaveChecks::default() }
    }

    /// 表計算のファイルを、全シートを含む xlsx で取得する（シートが複数ある CSV / TSV の別名保存）。
    fn fetch_workbook(
        &self,
        _doc: &RemoteDoc,
        profile: &dyn FormatProfile,
    ) -> impl Future<Output = Result<Vec<u8>>> + Send {
        let name = profile.name();
        async move { anyhow::bail!("fetching {name} as a workbook is not supported") }
    }

    /// エディタで開かれていて、編集がまだファイルに反映されていない可能性があるか。
    /// 開いている間に取得すると古い内容になるクラウド（Office for the web）だけが実装する。
    fn is_open_in_editor(&self, _doc: &RemoteDoc) -> impl Future<Output = Result<bool>> + Send {
        async { Ok(false) }
    }

    /// 現在の版（[`RemoteDoc::version`] と比較できる値）。
    fn current_version(&self, doc: &RemoteDoc) -> impl Future<Output = Result<String>> + Send;

    /// 編集用ファイルを片付ける（ゴミ箱に移すなど）。すでにないなら成功とする。
    /// エディタで開かれていて削除できないときは [`Locked`] を返す。
    fn delete(&self, doc: &RemoteDoc) -> impl Future<Output = Result<()>> + Send;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_provider_keys() {
        assert_eq!(ProviderId::parse("google"), Some(ProviderId::Google));
        assert_eq!(ProviderId::parse("Microsoft"), Some(ProviderId::Microsoft));
        assert_eq!(ProviderId::parse("dropbox"), None);
        assert_eq!(
            serde_json::to_string(&ProviderId::Microsoft).unwrap(),
            "\"microsoft\""
        );
    }
}
