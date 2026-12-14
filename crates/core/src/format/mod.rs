//! 形式（拡張子）ごとのアップロード・取得方法と、内容の変換。

mod csv;
mod office;
mod opendocument;
mod workbook;

use std::collections::BTreeMap;

use anyhow::Result;

pub use csv::{CSV, TSV};
pub use office::{DOC, DOCX, PPT, PPTX, XLS, XLSM, XLSX};
pub use opendocument::{ODP, ODS, ODT};
pub use workbook::sheet_names;

use crate::{file::LocalFile, provider::ProviderId};

/// 形式の系統。どの系統をどう編集できるかはクラウドごとに違うので、
/// 具体的なアップロード・取得の方法はプロバイダーが決める。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Family {
    /// Office Open XML（xlsx / xlsm / docx / pptx）。
    Office,
    /// 旧形式の Office（xls / doc / ppt）。
    LegacyOffice,
    /// OpenDocument（ods / odt / odp）。
    OpenDocument,
    /// 区切り文字のテキスト（csv / tsv）。
    DelimitedText,
}

/// 編集に使うエディタの種類。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Spreadsheet,
    Document,
    Presentation,
}

/// 書き戻しで元の形式に戻すために、アップロード時に記録しておく情報。
/// セッションの永続化（M4）でそのまま保存できるよう、文字列の対応表にしている。
pub type FormatMeta = BTreeMap<String, String>;

/// アップロードする内容。
pub struct Prepared {
    pub bytes: Vec<u8>,
    pub meta: FormatMeta,
    /// ユーザーに伝えるべき注意点（変換で値が変わる可能性など）。
    pub warnings: Vec<String>,
}

pub trait FormatProfile: Send + Sync {
    /// 画面に出す形式の名前（表示する言語で）。
    fn name(&self) -> String;
    fn extensions(&self) -> &[&str];
    /// この形式の MIME タイプ。Google にはこの形式でアップロードする。
    /// エクスポートして取得する場合も、この形式で取得する。
    fn mime_type(&self) -> &'static str;
    fn family(&self) -> Family;
    fn kind(&self) -> Kind;

    /// 元の形式では保存できず、別の拡張子で別名保存する場合のその拡張子。
    /// `Some` のときは元のファイルを変更せず、同じフォルダに新しいファイルを作る。
    fn save_extension(&self) -> Option<&str> {
        None
    }

    /// アップロード前の変換。既定ではそのまま送る。
    ///
    /// 送る内容と注意点は、どのクラウドで編集するかで変わることがある
    /// （例: CSV は、Google には CSV のまま、Microsoft 365 には xlsx にして送る）。
    fn pre_upload(&self, file: &LocalFile, _provider: ProviderId) -> Result<Prepared> {
        Ok(Prepared {
            bytes: file.bytes.clone(),
            meta: FormatMeta::new(),
            warnings: Vec::new(),
        })
    }

    /// 取得した内容を元の形式に戻す。既定ではそのまま返す。
    ///
    /// ここで失敗した場合、クラウド上の内容を直せば再試行できる
    /// （例: 元の文字コードで表せない文字を消す）。
    fn post_fetch(&self, bytes: Vec<u8>, _meta: &FormatMeta) -> Result<Vec<u8>> {
        Ok(bytes)
    }
}

/// 旧形式から変換されたファイルの名前なら、別名保存に使う拡張子を返す。
///
/// Office for the web は、マクロを含む旧形式をマクロ有効形式（xlsm など）に変換する。
pub fn converted_extension(profile: &dyn FormatProfile, file_name: &str) -> Option<String> {
    let plain = profile.save_extension()?;
    let extension = file_name.rsplit_once('.')?.1.to_ascii_lowercase();
    (extension == plain || extension == macro_enabled(plain)).then_some(extension)
}

/// Office Open XML の拡張子を、マクロ有効形式のものにする（xlsx → xlsm）。
fn macro_enabled(extension: &str) -> String {
    format!("{}m", extension.strip_suffix('x').unwrap_or(extension))
}

/// 対応している形式の一覧。
pub fn profiles() -> &'static [&'static dyn FormatProfile] {
    &[
        &XLSX, &XLSM, &XLS, &DOCX, &DOC, &PPTX, &PPT, &CSV, &TSV, &ODS, &ODT, &ODP,
    ]
}

/// 拡張子（小文字、ドットなし）に対応する形式を返す。
pub fn find_profile(extension: &str) -> Option<&'static dyn FormatProfile> {
    profiles()
        .iter()
        .copied()
        .find(|p| p.extensions().contains(&extension))
}

/// 対応している拡張子を「.a, .b」の形で返す（エラーメッセージ用）。
pub fn supported_extensions() -> String {
    profiles()
        .iter()
        .flat_map(|p| p.extensions())
        .map(|e| format!(".{e}"))
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converted_files_keep_macro_extension() {
        let ext = |name| converted_extension(&XLS, name);
        assert_eq!(ext("a.xlsx").as_deref(), Some("xlsx"));
        assert_eq!(ext("a.XLSM").as_deref(), Some("xlsm"));
        assert_eq!(ext("a.xls"), None);
        assert_eq!(ext("a.docx"), None);
        assert_eq!(ext("a"), None);
        assert_eq!(converted_extension(&DOC, "a.docm").as_deref(), Some("docm"));
        assert_eq!(converted_extension(&XLSX, "a.xlsx"), None);
    }

    #[test]
    fn finds_profiles() {
        assert_eq!(find_profile("xlsx").unwrap().name(), XLSX.name());
        assert_eq!(find_profile("csv").unwrap().name(), CSV.name());
        assert_eq!(find_profile("tsv").unwrap().name(), TSV.name());
        assert_eq!(find_profile("docx").unwrap().name(), DOCX.name());
        assert_eq!(find_profile("pptx").unwrap().name(), PPTX.name());
        assert_eq!(find_profile("xlsm").unwrap().name(), XLSM.name());
        assert_eq!(find_profile("odt").unwrap().name(), ODT.name());
        assert!(find_profile("txt").is_none());
        assert_eq!(
            supported_extensions(),
            ".xlsx, .xlsm, .xls, .docx, .doc, .pptx, .ppt, .csv, .tsv, .ods, .odt, .odp"
        );
    }
}
