use anyhow::{Result, bail};
use cloudedit_i18n::{err, t, tr};

use super::{Family, FormatMeta, FormatProfile, Kind, Prepared, macro_enabled};
use crate::{file::LocalFile, provider::ProviderId};

/// Office Open XML（docx など）の ZIP の先頭。
const ZIP_MAGIC: &[u8] = b"PK\x03\x04";
/// 旧形式（doc / xls / ppt）の複合ファイルの先頭。
const OLE_MAGIC: &[u8] = b"\xD0\xCF\x11\xE0\xA1\xB1\x1A\xE1";
const KEY_CONTAINER: &str = "container";
const KEY_MACROS: &str = "macros";

/// Office ファイルを変換せずに上げ、そのまま編集する（Google の Office 編集モード、
/// Office for the web）。
///
/// 書き戻す前に、ダウンロードした内容が元と同じ種類のファイルか（クラウドが別の形式で
/// 保存していないか）と、マクロが消えていないかを確かめる。
///
/// 旧形式（doc / xls / ppt）は、Google は編集後に新形式で保存し、Office for the web は新形式の
/// コピーに変換してから編集するので、どちらも新形式の拡張子で別名保存する。
pub struct OfficePassthrough {
    /// 名前の文言のキー。
    name: &'static str,
    extensions: &'static [&'static str],
    mime_type: &'static str,
    kind: Kind,
    /// マクロ（VBA）を格納する ZIP 内のパス。マクロ有効形式だけ指定する。
    macro_part: Option<&'static str>,
    /// 旧形式の場合、クラウドが保存する新形式の拡張子。
    saved_as: Option<&'static str>,
}

impl FormatProfile for OfficePassthrough {
    fn name(&self) -> String {
        tr(self.name, &[])
    }
    fn extensions(&self) -> &[&str] {
        self.extensions
    }
    fn mime_type(&self) -> &'static str {
        self.mime_type
    }
    fn family(&self) -> Family {
        if self.saved_as.is_some() {
            Family::LegacyOffice
        } else {
            Family::Office
        }
    }
    fn kind(&self) -> Kind {
        self.kind
    }
    fn save_extension(&self) -> Option<&str> {
        self.saved_as
    }

    fn pre_upload(&self, file: &LocalFile, provider: ProviderId) -> Result<Prepared> {
        let mut meta = FormatMeta::new();
        if let Some(container) = container(&file.bytes) {
            meta.insert(KEY_CONTAINER.into(), container.into());
        }
        let mut warnings = Vec::new();
        if let Some(ext) = self.saved_as {
            warnings.push(match provider {
                ProviderId::Google => {
                    t!("office-saved-as-new", format = self.name(), ext = ext)
                }
                // マクロがあれば、マクロ有効形式に変換される。ppt はマクロが圧縮されていて
                // 分からないが、保存するときは変換後の拡張子を使う（converted_extension）。
                ProviderId::Microsoft if contains(&file.bytes, &ole_name("_VBA_PROJECT")) => {
                    t!("office-convert-to-edit", ext = macro_enabled(ext))
                }
                ProviderId::Microsoft => t!("office-convert-to-edit", ext = ext),
            });
        }
        if let Some(part) = self.macro_part
            && contains(&file.bytes, part.as_bytes())
        {
            meta.insert(KEY_MACROS.into(), "true".into());
            warnings.push(t!("office-macros-warning"));
        }
        Ok(Prepared {
            bytes: file.bytes.clone(),
            meta,
            warnings,
        })
    }

    /// 記録がない項目（以前のバージョンで始めたセッション）は確認しない。
    fn post_fetch(&self, bytes: Vec<u8>, meta: &FormatMeta) -> Result<Vec<u8>> {
        if self.saved_as.is_some() {
            if container(&bytes) != Some("zip") {
                bail!(err!("office-not-new-format"));
            }
        } else if let Some(expected) = meta.get(KEY_CONTAINER)
            && container(&bytes) != Some(expected.as_str())
        {
            bail!(err!("office-format-mismatch", format = self.name()));
        }
        if let Some(part) = self.macro_part
            && meta.get(KEY_MACROS).is_some_and(|v| v == "true")
            && !contains(&bytes, part.as_bytes())
        {
            bail!(err!("office-macros-lost"));
        }
        Ok(bytes)
    }
}

fn container(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(ZIP_MAGIC) {
        Some("zip")
    } else if bytes.starts_with(OLE_MAGIC) {
        Some("ole")
    } else {
        None
    }
}

/// 複合ファイルの中の名前は UTF-16LE で格納される。
fn ole_name(name: &str) -> Vec<u8> {
    name.encode_utf16().flat_map(u16::to_le_bytes).collect()
}

/// ZIP のファイル名は圧縮されずに格納されるので、バイト列の検索で中身の有無が分かる。
fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    haystack.windows(needle.len()).any(|w| w == needle)
}

pub const XLSX: OfficePassthrough = OfficePassthrough {
    name: "format-xlsx",
    extensions: &["xlsx"],
    mime_type: "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
    kind: Kind::Spreadsheet,
    macro_part: None,
    saved_as: None,
};

pub const XLSM: OfficePassthrough = OfficePassthrough {
    name: "format-xlsm",
    extensions: &["xlsm"],
    mime_type: "application/vnd.ms-excel.sheet.macroEnabled.12",
    kind: Kind::Spreadsheet,
    macro_part: Some("xl/vbaProject.bin"),
    saved_as: None,
};

pub const XLS: OfficePassthrough = OfficePassthrough {
    name: "format-xls",
    extensions: &["xls"],
    mime_type: "application/vnd.ms-excel",
    kind: Kind::Spreadsheet,
    macro_part: None,
    saved_as: Some("xlsx"),
};

pub const DOCX: OfficePassthrough = OfficePassthrough {
    name: "format-docx",
    extensions: &["docx"],
    mime_type: "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
    kind: Kind::Document,
    macro_part: None,
    saved_as: None,
};

pub const DOC: OfficePassthrough = OfficePassthrough {
    name: "format-doc",
    extensions: &["doc"],
    mime_type: "application/msword",
    kind: Kind::Document,
    macro_part: None,
    saved_as: Some("docx"),
};

pub const PPTX: OfficePassthrough = OfficePassthrough {
    name: "format-pptx",
    extensions: &["pptx"],
    mime_type: "application/vnd.openxmlformats-officedocument.presentationml.presentation",
    kind: Kind::Presentation,
    macro_part: None,
    saved_as: None,
};

pub const PPT: OfficePassthrough = OfficePassthrough {
    name: "format-ppt",
    extensions: &["ppt"],
    mime_type: "application/vnd.ms-powerpoint",
    kind: Kind::Presentation,
    macro_part: None,
    saved_as: Some("pptx"),
};

#[cfg(test)]
mod tests {
    use cloudedit_i18n::key_of;

    use super::*;

    fn local(bytes: &[u8]) -> LocalFile {
        LocalFile {
            path: "test".into(),
            bytes: bytes.to_vec(),
            sha256: String::new(),
        }
    }

    #[test]
    fn rejects_changed_container() {
        let prepared = DOCX
            .pre_upload(&local(ZIP_MAGIC), ProviderId::Google)
            .unwrap();
        assert!(DOCX.post_fetch(ZIP_MAGIC.to_vec(), &prepared.meta).is_ok());
        let err = DOCX
            .post_fetch(OLE_MAGIC.to_vec(), &prepared.meta)
            .unwrap_err();
        assert_eq!(key_of(&err), Some("office-format-mismatch"), "{err}");
    }

    #[test]
    fn legacy_formats_are_saved_as_new_format() {
        assert_eq!(XLS.save_extension(), Some("xlsx"));
        assert_eq!(XLSX.save_extension(), None);
        let prepared = XLS
            .pre_upload(&local(OLE_MAGIC), ProviderId::Google)
            .unwrap();
        assert!(
            prepared.warnings[0].contains(".xlsx"),
            "{:?}",
            prepared.warnings
        );
        assert!(XLS.post_fetch(ZIP_MAGIC.to_vec(), &prepared.meta).is_ok());
        assert!(XLS.post_fetch(OLE_MAGIC.to_vec(), &prepared.meta).is_err());
    }

    #[test]
    fn microsoft_converts_macros_to_macro_enabled_format() {
        let warning = |bytes: &[u8]| {
            XLS.pre_upload(&local(bytes), ProviderId::Microsoft)
                .unwrap()
                .warnings
                .remove(0)
        };
        assert!(warning(OLE_MAGIC).contains(".xlsx"));
        let with_macros = [OLE_MAGIC, &ole_name("_VBA_PROJECT")].concat();
        assert!(warning(&with_macros).contains(".xlsm"));
    }

    #[test]
    fn rejects_lost_macros() {
        let original = [ZIP_MAGIC, b"..xl/vbaProject.bin.."].concat();
        let prepared = XLSM
            .pre_upload(&local(&original), ProviderId::Google)
            .unwrap();
        assert_eq!(prepared.warnings.len(), 1);
        assert!(XLSM.post_fetch(original.clone(), &prepared.meta).is_ok());
        let err = XLSM
            .post_fetch(ZIP_MAGIC.to_vec(), &prepared.meta)
            .unwrap_err();
        assert_eq!(key_of(&err), Some("office-macros-lost"), "{err}");
    }

    #[test]
    fn xlsm_without_macros_is_not_checked() {
        let prepared = XLSM
            .pre_upload(&local(ZIP_MAGIC), ProviderId::Google)
            .unwrap();
        assert!(prepared.warnings.is_empty());
        assert!(XLSM.post_fetch(ZIP_MAGIC.to_vec(), &prepared.meta).is_ok());
    }

    #[test]
    fn old_sessions_without_meta_are_accepted() {
        assert!(XLSX.post_fetch(b"x".to_vec(), &FormatMeta::new()).is_ok());
    }
}
