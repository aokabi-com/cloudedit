//! 編集結果をローカルファイルへ安全に書き戻す。
//!
//! 1. 同じディレクトリの一時ファイルに書き出して flush する
//! 2. 元のファイルをバックアップ用ディレクトリにコピーする
//! 3. OS の置換 API（[`FileReplacer`]）で元のファイルと入れ替える
//!
//! どの段階で失敗しても、元のファイルは書き込み前の内容のまま残る。

use std::{
    fs, io,
    io::Write,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result};
use cloudedit_i18n::err;

use crate::file::{file_name, sha256_hex};

/// 既存のファイルを別のファイルで置き換える OS 固有の処理。
pub trait FileReplacer: Send + Sync {
    /// `target`（存在する）の内容を `replacement` で置き換え、`replacement` を消す。
    /// 失敗したら `target` は元のまま残すこと。
    fn replace(&self, target: &Path, replacement: &Path) -> io::Result<()>;
}

/// `rename` による置き換え。属性や ACL は引き継がない。
pub struct RenameReplacer;

impl FileReplacer for RenameReplacer {
    fn replace(&self, target: &Path, replacement: &Path) -> io::Result<()> {
        fs::rename(replacement, target)
    }
}

/// 元のファイルの退避先。ファイルごとにフォルダを分け、新しいものから `keep` 世代残す。
pub struct Backups {
    pub dir: PathBuf,
    pub keep: usize,
}

impl Backups {
    /// `target` を退避し、退避先のパスを返す。`stamp` はファイル名の先頭に付ける時刻
    /// （例: `20261129-153012`）。辞書順で古い順に並ぶ形式にすること。
    pub fn save(&self, target: &Path, stamp: &str) -> Result<PathBuf> {
        let folder = self.folder_for(target);
        fs::create_dir_all(&folder)
            .with_context(|| err!("backup-dir-failed", path = folder.display().to_string()))?;
        let name = file_name(target);
        let path = (1..)
            .map(|n| {
                let suffix = if n == 1 {
                    String::new()
                } else {
                    format!("-{n}")
                };
                folder.join(format!("{stamp}{suffix}_{name}"))
            })
            .find(|p| !p.exists())
            .expect("無限イテレータ");
        fs::copy(target, &path).with_context(|| {
            err!(
                "backup-copy-failed",
                path = target.display().to_string(),
                backup = path.display().to_string(),
            )
        })?;
        self.rotate(&folder);
        Ok(path)
    }

    /// `dir` の中の、CloudEdit が作ったファイルごとのフォルダ（`<ファイル名>-<8 桁の 16 進数>`）。
    ///
    /// 保存先はユーザーが選べるので、`dir` にはほかのファイルもあるかもしれない。数えたり
    /// 消したりするのは、この形のフォルダだけにする。
    pub fn folders(&self) -> Vec<PathBuf> {
        let Ok(entries) = fs::read_dir(&self.dir) else {
            return Vec::new();
        };
        entries
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .filter(|p| p.is_dir() && is_backup_folder_name(&file_name(p)))
            .collect()
    }

    /// CloudEdit が作ったフォルダだけを消し、`dir` が空になったら `dir` も消す。
    pub fn remove_all(&self) -> Result<()> {
        for folder in self.folders() {
            fs::remove_dir_all(&folder).with_context(|| {
                err!("backup-remove-failed", path = folder.display().to_string())
            })?;
        }
        let _ = fs::remove_dir(&self.dir);
        Ok(())
    }

    /// 同じファイル名でも置き場所が違えば別のフォルダにする。
    fn folder_for(&self, target: &Path) -> PathBuf {
        let key = target.to_string_lossy().to_lowercase();
        let hash = &sha256_hex(key.as_bytes())[..8];
        self.dir.join(format!("{}-{hash}", file_name(target)))
    }

    /// 古い世代を消す（失敗しても書き戻しは成功扱い）。
    fn rotate(&self, folder: &Path) {
        let Ok(entries) = fs::read_dir(folder) else {
            return;
        };
        let mut files: Vec<PathBuf> = entries
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .filter(|p| p.is_file())
            .collect();
        files.sort();
        let excess = files.len().saturating_sub(self.keep);
        for old in &files[..excess] {
            let _ = fs::remove_file(old);
        }
    }
}

fn is_backup_folder_name(name: &str) -> bool {
    name.rsplit_once('-').is_some_and(|(stem, hash)| {
        !stem.is_empty()
            && hash.len() == 8
            && hash
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    })
}

/// 書き戻しの結果。
#[derive(Debug)]
pub struct Written {
    /// 元のファイルの退避先。新規作成（別名で保存など）なら `None`。
    pub backup: Option<PathBuf>,
}

/// `target` を `bytes` で置き換える。`target` がなければ新しく作る。
pub fn write_back(
    target: &Path,
    bytes: &[u8],
    replacer: &dyn FileReplacer,
    backups: Option<&Backups>,
    stamp: &str,
) -> Result<Written> {
    let tmp = temp_path(target);
    let result = (|| -> Result<Written> {
        write_synced(&tmp, bytes)
            .with_context(|| err!("writeback-temp-failed", path = tmp.display().to_string()))?;
        if !target.exists() {
            fs::rename(&tmp, target).with_context(|| {
                err!("writeback-save-failed", path = target.display().to_string())
            })?;
            return Ok(Written { backup: None });
        }
        let backup = backups.map(|b| b.save(target, stamp)).transpose()?;
        replacer.replace(target, &tmp).with_context(|| {
            err!(
                "writeback-replace-failed",
                path = target.display().to_string()
            )
        })?;
        Ok(Written { backup })
    })();
    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    result
}

/// 小さなファイル（セッション情報など）をバックアップなしで置き換える。
pub fn write_atomic(target: &Path, bytes: &[u8]) -> Result<()> {
    write_back(target, bytes, &RenameReplacer, None, "").map(|_| ())
}

/// `dir/name.ext` に対して、存在しない `dir/name (CloudEdit n).ext` を返す。
pub fn alternate_path(path: &Path) -> PathBuf {
    let stem = path
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let ext = path
        .extension()
        .map(|e| format!(".{}", e.to_string_lossy()))
        .unwrap_or_default();
    (1..)
        .map(|n| path.with_file_name(format!("{stem} (CloudEdit {n}){ext}")))
        .find(|p| !p.exists())
        .expect("無限イテレータ")
}

fn write_synced(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut f = fs::File::create(path)?;
    f.write_all(bytes)?;
    f.sync_all()
}

fn temp_path(path: &Path) -> PathBuf {
    path.with_file_name(format!(".{}.cloudedit-tmp", file_name(path)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_util::TempDir;

    /// 常に失敗する置き換え（ロックされたファイルを模す）。
    struct FailingReplacer;
    impl FileReplacer for FailingReplacer {
        fn replace(&self, _: &Path, _: &Path) -> io::Result<()> {
            Err(io::Error::from(io::ErrorKind::PermissionDenied))
        }
    }

    fn backups(dir: &TempDir, keep: usize) -> Backups {
        Backups {
            dir: dir.path().join("backups"),
            keep,
        }
    }

    #[test]
    fn replaces_and_backs_up() {
        let dir = TempDir::new("wb-replace");
        let path = dir.path().join("a.xlsx");
        fs::write(&path, b"old").unwrap();
        let written = write_back(
            &path,
            b"new",
            &RenameReplacer,
            Some(&backups(&dir, 5)),
            "20261129-120000",
        )
        .unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"new");
        let backup = written.backup.unwrap();
        assert_eq!(fs::read(&backup).unwrap(), b"old");
        assert_eq!(file_name(&backup), "20261129-120000_a.xlsx");
        assert!(!temp_path(&path).exists());
    }

    #[test]
    fn failed_replace_keeps_original() {
        let dir = TempDir::new("wb-fail");
        let path = dir.path().join("a.xlsx");
        fs::write(&path, b"old").unwrap();
        let err = write_back(&path, b"new", &FailingReplacer, None, "x").unwrap_err();
        assert!(format!("{err:#}").contains("Excel"), "{err:#}");
        assert_eq!(fs::read(&path).unwrap(), b"old");
        assert!(!temp_path(&path).exists());
    }

    #[test]
    fn failed_backup_aborts_before_replacing() {
        let dir = TempDir::new("wb-backup-fail");
        let path = dir.path().join("a.xlsx");
        fs::write(&path, b"old").unwrap();
        // バックアップ先にファイルを置いて、フォルダを作れなくする。
        let blocker = dir.path().join("backups");
        fs::write(&blocker, b"").unwrap();
        let backups = Backups {
            dir: blocker,
            keep: 5,
        };
        assert!(write_back(&path, b"new", &RenameReplacer, Some(&backups), "x").is_err());
        assert_eq!(fs::read(&path).unwrap(), b"old");
        assert!(!temp_path(&path).exists());
    }

    #[test]
    fn creates_missing_target_without_backup() {
        let dir = TempDir::new("wb-missing");
        let path = dir.path().join("gone.csv");
        let written = write_back(
            &path,
            b"new",
            &FailingReplacer,
            Some(&backups(&dir, 5)),
            "x",
        )
        .unwrap();
        assert!(written.backup.is_none());
        assert_eq!(fs::read(&path).unwrap(), b"new");
    }

    #[test]
    fn rotates_old_backups() {
        let dir = TempDir::new("wb-rotate");
        let path = dir.path().join("a.csv");
        let b = backups(&dir, 2);
        for (i, stamp) in ["20260101-000000", "20260102-000000", "20260103-000000"]
            .iter()
            .enumerate()
        {
            fs::write(&path, format!("v{i}")).unwrap();
            b.save(&path, stamp).unwrap();
        }
        // 同じ時刻でも上書きしない。
        b.save(&path, "20260103-000000").unwrap();
        let mut names: Vec<String> = fs::read_dir(b.folder_for(&path))
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        assert_eq!(names, ["20260103-000000-2_a.csv", "20260103-000000_a.csv"]);
    }

    #[test]
    fn removes_only_backup_folders() {
        let dir = TempDir::new("wb-remove");
        let b = backups(&dir, 5);
        let path = dir.path().join("a.csv");
        fs::write(&path, b"v").unwrap();
        b.save(&path, "20260101-000000").unwrap();
        // ユーザーが選んだフォルダに、もともとあったもの。
        fs::write(b.dir.join("memo.txt"), b"keep").unwrap();
        fs::create_dir(b.dir.join("photos")).unwrap();
        fs::create_dir(b.dir.join("trip-2026")).unwrap();

        assert_eq!(b.folders(), [b.folder_for(&path)]);
        b.remove_all().unwrap();
        assert!(b.folders().is_empty());
        assert!(b.dir.join("memo.txt").exists());
        assert!(b.dir.join("photos").exists());
        assert!(b.dir.join("trip-2026").exists());

        // ほかに何もなければ、フォルダごと消える。
        let only_dir = TempDir::new("wb-remove-only");
        let only = backups(&only_dir, 5);
        let other = TempDir::new("wb-remove-src");
        let src = other.path().join("b.xlsx");
        fs::write(&src, b"v").unwrap();
        only.save(&src, "20260101-000000").unwrap();
        only.remove_all().unwrap();
        assert!(!only.dir.exists());
    }

    #[test]
    fn separates_same_name_in_different_folders() {
        let dir = TempDir::new("wb-folders");
        let b = backups(&dir, 5);
        assert_ne!(
            b.folder_for(&dir.path().join("x").join("a.csv")),
            b.folder_for(&dir.path().join("y").join("a.csv"))
        );
    }

    #[test]
    fn alternate_path_skips_existing() {
        let dir = TempDir::new("wb-alt");
        let path = dir.path().join("a.xlsx");
        assert_eq!(
            alternate_path(&path),
            dir.path().join("a (CloudEdit 1).xlsx")
        );
        fs::write(dir.path().join("a (CloudEdit 1).xlsx"), b"").unwrap();
        assert_eq!(
            alternate_path(&path),
            dir.path().join("a (CloudEdit 2).xlsx")
        );
    }
}
