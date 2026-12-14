use std::{
    fmt::Write as _,
    fs, io,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result};
use cloudedit_i18n::err;
use sha2::{Digest, Sha256};

/// 編集対象のローカルファイル。読み込んだ時点の内容とハッシュを持つ。
pub struct LocalFile {
    pub path: PathBuf,
    pub bytes: Vec<u8>,
    /// 読み込んだ時点の SHA-256（16 進）。書き戻すときの競合検知に使う。
    pub sha256: String,
}

impl LocalFile {
    pub fn read(path: &Path) -> Result<Self> {
        let path = fs::canonicalize(path)
            .with_context(|| err!("file-not-found", path = path.display().to_string()))?;
        let bytes = fs::read(&path)
            .with_context(|| err!("file-read-failed", path = path.display().to_string()))?;
        let sha256 = sha256_hex(&bytes);
        Ok(Self {
            path,
            bytes,
            sha256,
        })
    }

    /// ファイル名（拡張子付き）。
    pub fn file_name(&self) -> String {
        file_name(&self.path)
    }

    /// 小文字の拡張子（ドットなし）。
    pub fn extension(&self) -> Option<String> {
        extension(&self.path)
    }
}

pub fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string())
}

pub fn extension(path: &Path) -> Option<String> {
    path.extension().map(|e| e.to_string_lossy().to_lowercase())
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .fold(String::with_capacity(64), |mut s, b| {
            let _ = write!(s, "{b:02x}");
            s
        })
}

/// ディスク上のファイルの内容が、ハッシュ `sha256` のときから変わっていないか。
/// ファイルが消えていれば「変わった」とみなす。
pub fn unchanged_on_disk(path: &Path, sha256: &str) -> Result<bool> {
    match fs::read(path) {
        Ok(bytes) => Ok(sha256_hex(&bytes) == sha256),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(e) => {
            Err(e).with_context(|| err!("file-read-failed", path = path.display().to_string()))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_util::TempDir;

    #[test]
    fn detects_changes_on_disk() {
        let dir = TempDir::new("file");
        let path = dir.path().join("a.csv");
        fs::write(&path, b"1,2").unwrap();
        let file = LocalFile::read(&path).unwrap();
        assert!(unchanged_on_disk(&file.path, &file.sha256).unwrap());

        // 内容が同じなら、書き直されても変更なし。
        fs::write(&path, b"1,2").unwrap();
        assert!(unchanged_on_disk(&file.path, &file.sha256).unwrap());

        fs::write(&path, b"1,3").unwrap();
        assert!(!unchanged_on_disk(&file.path, &file.sha256).unwrap());

        fs::remove_file(&path).unwrap();
        assert!(!unchanged_on_disk(&file.path, &file.sha256).unwrap());
    }
}
