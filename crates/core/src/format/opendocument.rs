//! OpenDocument（odt / ods / odp）。Google では Office 編集モードが ODF に対応していないので、
//! Google の形式に変換して編集し、同じ ODF 形式でエクスポートする。Office for the web では
//! 変換せずにそのまま編集する。

use std::io::{Cursor, Read};

use anyhow::{Result, bail};
use cloudedit_i18n::{err, t, tr};
use zip::ZipArchive;

use super::{Family, FormatMeta, FormatProfile, Kind, Prepared};
use crate::{file::LocalFile, provider::ProviderId};

pub struct OpenDocument {
    /// 名前の文言のキー。
    name: &'static str,
    extensions: &'static [&'static str],
    mime_type: &'static str,
    kind: Kind,
}

impl FormatProfile for OpenDocument {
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
        Family::OpenDocument
    }
    fn kind(&self) -> Kind {
        self.kind
    }

    fn pre_upload(&self, file: &LocalFile, provider: ProviderId) -> Result<Prepared> {
        let warning = match provider {
            ProviderId::Google => t!("opendocument-converted", format = self.name()),
            ProviderId::Microsoft => t!("opendocument-limited", format = self.name()),
        };
        Ok(Prepared {
            bytes: file.bytes.clone(),
            meta: FormatMeta::new(),
            warnings: vec![warning],
        })
    }

    /// クラウドが別の形式（docx など）で保存していたら止める。
    fn post_fetch(&self, bytes: Vec<u8>, _meta: &FormatMeta) -> Result<Vec<u8>> {
        if !is_open_document(&bytes, self.mime_type) {
            bail!(err!("opendocument-format-mismatch", format = self.name()));
        }
        Ok(bytes)
    }
}

/// ODF の ZIP には、形式の MIME タイプを書いた `mimetype` が入っている。
fn is_open_document(bytes: &[u8], mime_type: &str) -> bool {
    let Ok(mut package) = ZipArchive::new(Cursor::new(bytes)) else {
        return false;
    };
    let Ok(file) = package.by_name("mimetype") else {
        // 省略してもよいことになっているので、ODF の本文があるかで見分ける。
        return package.by_name("content.xml").is_ok();
    };
    let mut found = String::new();
    file.take(256).read_to_string(&mut found).is_ok() && found.trim() == mime_type
}

pub const ODT: OpenDocument = OpenDocument {
    name: "format-odt",
    extensions: &["odt"],
    mime_type: "application/vnd.oasis.opendocument.text",
    kind: Kind::Document,
};

pub const ODS: OpenDocument = OpenDocument {
    name: "format-ods",
    extensions: &["ods"],
    mime_type: "application/vnd.oasis.opendocument.spreadsheet",
    kind: Kind::Spreadsheet,
};

pub const ODP: OpenDocument = OpenDocument {
    name: "format-odp",
    extensions: &["odp"],
    mime_type: "application/vnd.oasis.opendocument.presentation",
    kind: Kind::Presentation,
};

#[cfg(test)]
mod tests {
    use std::io::Write;

    use cloudedit_i18n::key_of;
    use zip::{ZipWriter, write::SimpleFileOptions};

    use super::*;

    fn package(files: &[(&str, &str)]) -> Vec<u8> {
        let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
        for (name, content) in files {
            zip.start_file(*name, SimpleFileOptions::default()).unwrap();
            zip.write_all(content.as_bytes()).unwrap();
        }
        zip.finish().unwrap().into_inner()
    }

    #[test]
    fn rejects_other_formats() {
        let meta = FormatMeta::new();
        let odt = package(&[("mimetype", ODT.mime_type), ("content.xml", "<x/>")]);
        assert!(ODT.post_fetch(odt.clone(), &meta).is_ok());
        assert!(ODS.post_fetch(odt, &meta).is_err());
        assert!(
            ODT.post_fetch(package(&[("content.xml", "<x/>")]), &meta)
                .is_ok()
        );
        let docx = package(&[("word/document.xml", "<x/>")]);
        let err = ODT.post_fetch(docx, &meta).unwrap_err();
        assert_eq!(key_of(&err), Some("opendocument-format-mismatch"), "{err}");
    }
}
