//! 編集セッションの永続化。異常終了しても、次の起動時に書き戻すか破棄するかを選べるようにする。

use std::{
    fs, io,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU32, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

use anyhow::{Context, Result};
use cloudedit_i18n::err;
use serde::{Deserialize, Serialize};

use crate::{
    format::FormatMeta,
    provider::{ProviderId, RemoteDoc},
    writeback::write_atomic,
};

/// 1 ファイル分の編集セッション。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    pub id: String,
    pub local_path: PathBuf,
    /// アップロードした時点のローカルファイルの SHA-256。競合検知に使う。
    pub sha256: String,
    pub meta: FormatMeta,
    /// 編集に使っているクラウド。記録のない古いセッションは Google。
    #[serde(default)]
    pub provider: ProviderId,
    /// クラウド上の編集用ファイル。アップロード中に終了した場合は `None`。
    pub remote: Option<RemoteDoc>,
    /// 作成時刻（UNIX 秒）。
    pub created_at: u64,
}

impl Session {
    pub fn new(
        local_path: PathBuf,
        sha256: String,
        meta: FormatMeta,
        provider: ProviderId,
    ) -> Self {
        static COUNTER: AtomicU32 = AtomicU32::new(0);
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default();
        let id = format!(
            "{:x}-{:x}-{:x}",
            now.as_nanos(),
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        );
        Self {
            id,
            local_path,
            sha256,
            meta,
            provider,
            remote: None,
            created_at: now.as_secs(),
        }
    }
}

/// `<dir>/<id>.json` にセッションを保存する。
pub struct SessionStore {
    dir: PathBuf,
}

impl SessionStore {
    pub fn new(dir: PathBuf) -> Self {
        Self { dir }
    }

    pub fn save(&self, session: &Session) -> Result<()> {
        fs::create_dir_all(&self.dir)
            .with_context(|| err!("session-dir-failed", path = self.dir.display().to_string()))?;
        let json = serde_json::to_vec_pretty(session)?;
        write_atomic(&self.path(&session.id), &json).context(err!("session-save-failed"))
    }

    /// 存在しなければ何もしない。
    pub fn remove(&self, id: &str) -> Result<()> {
        match fs::remove_file(self.path(id)) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => {
                Err(e).context(err!("session-remove-failed"))
            }
            _ => Ok(()),
        }
    }

    /// 保存されているセッションを古い順に返す。読めないファイルは
    /// `.broken` に名前を変えて退け、次回以降は読まない。
    pub fn list(&self) -> Vec<Session> {
        let Ok(entries) = fs::read_dir(&self.dir) else {
            return Vec::new();
        };
        let mut sessions: Vec<Session> = entries
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|e| e == "json"))
            .filter_map(|path| match read(&path) {
                Ok(session) => Some(session),
                Err(_) => {
                    let _ = fs::rename(&path, path.with_extension("json.broken"));
                    None
                }
            })
            .collect();
        sessions.sort_by(|a, b| (a.created_at, &a.id).cmp(&(b.created_at, &b.id)));
        sessions
    }

    fn path(&self, id: &str) -> PathBuf {
        self.dir.join(format!("{id}.json"))
    }
}

fn read(path: &Path) -> Result<Session> {
    Ok(serde_json::from_slice(&fs::read(path)?)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_util::TempDir;

    fn sample(path: &str) -> Session {
        let mut meta = FormatMeta::new();
        meta.insert("encoding".into(), "Shift_JIS".into());
        Session::new(path.into(), "abc".into(), meta, ProviderId::Microsoft)
    }

    #[test]
    fn save_list_remove() {
        let dir = TempDir::new("session");
        let store = SessionStore::new(dir.path().join("sessions"));
        assert!(store.list().is_empty());

        let mut a = sample(r"C:\a.csv");
        let b = sample(r"C:\b.xlsx");
        store.save(&a).unwrap();
        store.save(&b).unwrap();
        a.remote = Some(RemoteDoc {
            id: "r1".into(),
            name: "a.csv".into(),
            editor_url: "https://example.com/".into(),
            version: "v1".into(),
            folder: None,
        });
        store.save(&a).unwrap();

        let listed = store.list();
        assert_eq!(listed.len(), 2);
        let a2 = listed.iter().find(|s| s.id == a.id).unwrap();
        assert_eq!(a2.remote.as_ref().unwrap().id, "r1");
        assert_eq!(a2.meta["encoding"], "Shift_JIS");
        assert_eq!(a2.provider, ProviderId::Microsoft);

        store.remove(&a.id).unwrap();
        store.remove(&a.id).unwrap(); // 2 回目も成功
        assert_eq!(store.list().len(), 1);
    }

    #[test]
    fn broken_file_is_set_aside() {
        let dir = TempDir::new("session-broken");
        let store = SessionStore::new(dir.path().to_path_buf());
        store.save(&sample(r"C:\a.csv")).unwrap();
        fs::write(dir.path().join("broken.json"), b"{ not json").unwrap();
        assert_eq!(store.list().len(), 1);
        assert!(dir.path().join("broken.json.broken").exists());
        assert_eq!(store.list().len(), 1);
    }

    #[test]
    fn old_sessions_are_google() {
        let json = r#"{"id":"x","local_path":"C:\\a.xlsx","sha256":"abc","meta":{},"remote":null,"created_at":0}"#;
        let session: Session = serde_json::from_str(json).unwrap();
        assert_eq!(session.provider, ProviderId::Google);
    }

    /// フォルダの記録がないセッションも読める。
    #[test]
    fn old_remote_docs_have_no_folder() {
        let json = r#"{"id":"r","name":"a.xlsx","editor_url":"u","version":"v"}"#;
        let doc: RemoteDoc = serde_json::from_str(json).unwrap();
        assert_eq!(doc.folder, None);
        assert_eq!(serde_json::to_string(&doc).unwrap(), json);
    }

    #[test]
    fn ids_are_unique() {
        assert_ne!(sample("a").id, sample("a").id);
    }
}
