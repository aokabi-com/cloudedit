//! ファイル 1 つ分の編集の流れ。行ごとに 1 つの非同期タスクが、ボタン操作を待ちながら進める。

use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::{Duration, SystemTime},
};

use anyhow::{Context, Result, bail};
use cloudedit_core::{
    file::{self, LocalFile, file_name},
    format::{self, Family, FormatProfile},
    provider::{CloudProvider, Locked, ProviderId, RemoteDoc},
    session::{Session, SessionStore},
    writeback::{self, Backups},
};
use cloudedit_i18n::{describe, err, t};
use cloudedit_platform_windows::{WindowsReplacer, local_timestamp};
use tokio::{
    runtime::Handle,
    sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel},
};

use crate::{
    cloud::{Cloud, Clouds, Settings},
    ui::UiHandle,
};

/// 保存・変更なしの結果を表示しておく時間。
const DONE_DISPLAY: Duration = Duration::from_millis(1500);
/// エディタが閉じられるのを待つときに確かめる間隔。
const EDITOR_POLL: Duration = Duration::from_secs(2);
/// 編集中に、エディタ（ブラウザのタブ）が閉じられたかを確かめる間隔。
const TAB_POLL: Duration = Duration::from_secs(3);
/// 何回続けて閉じていたら、タブが閉じられたとみなすか（一時的な状態で早まらないように）。
const TAB_CLOSED_CHECKS: u32 = 2;
/// 前の確認からこれより長く時計が進んでいたら、PC がスリープから戻ったとみなす。
const TAB_RESUME_GAP: Duration = Duration::from_secs(30);
/// スリープから戻ってしばらくは、ロックが外れていてもタブが閉じられたとみなさない。
/// 戻った直後はブラウザがまだ動き出しておらず、ロックが数秒外れていることがある。
const TAB_RESUME_GRACE: Duration = Duration::from_secs(60);
/// エディタで開かれていて削除できないときに、削除をやり直す間隔と、待つ長さ。
const UNLOCK_POLL: Duration = Duration::from_secs(3);
const UNLOCK_WAIT: Duration = Duration::from_secs(600);

/// 行のボタンなどの操作。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Open,
    Save,
    Discard,
    ConfirmDiscard,
    Proceed,
    Back,
    Overwrite,
    SaveAs,
    /// シートが複数ある CSV / TSV を、全シートを含む xlsx で別名保存する。
    SaveAsWorkbook,
    Retry,
    Dismiss,
    /// もう一方のサービスで開き直す。
    SwitchProvider,
    /// 既定のサービスを選ぶ（最初に開くとき）。
    Choose(ProviderId),
}

/// 編集中のファイルの一覧。どのスレッドからでも使える。
#[derive(Clone)]
pub struct Jobs {
    inner: Arc<Inner>,
}

struct Inner {
    rt: Handle,
    ui: UiHandle,
    clouds: Arc<Clouds>,
    sessions: SessionStore,
    /// エディタで開かれていて削除できなかった一時ファイル。次の起動時に削除する。
    pending_deletes: SessionStore,
    /// ファイルごとに残すバックアップの世代数。保存先は保存のたびに設定から読む
    /// （ウィンドウを開いたまま変えても効くように）。
    backup_keep: usize,
    /// 複数のファイルが同時にログインを始めないようにする。
    login: tokio::sync::Mutex<()>,
    state: Mutex<State>,
}

#[derive(Default)]
struct State {
    next_id: i32,
    jobs: HashMap<i32, (PathBuf, UnboundedSender<Action>)>,
}

impl Jobs {
    pub fn new(
        rt: Handle,
        ui: UiHandle,
        clouds: Arc<Clouds>,
        sessions: SessionStore,
        pending_deletes: SessionStore,
        backup_keep: usize,
    ) -> Self {
        Self {
            inner: Arc::new(Inner {
                rt,
                ui,
                clouds,
                sessions,
                pending_deletes,
                backup_keep,
                login: tokio::sync::Mutex::new(()),
                state: Mutex::new(State::default()),
            }),
        }
    }

    /// ファイルの編集を始める。`provider` が `None` なら既定のサービスで開く。
    /// すでに編集中なら、エディタを開き直す。
    pub fn add(&self, path: PathBuf, provider: Option<ProviderId>) {
        let key = fs::canonicalize(&path).unwrap_or(path);
        self.start(key.clone(), Source::New(key, provider));
    }

    /// 前回の終了時に残っていたセッションを再開する。
    pub fn resume(&self, session: Session) {
        self.start(
            session.local_path.clone(),
            Source::Resumed(Box::new(session)),
        );
    }

    fn start(&self, key: PathBuf, source: Source) {
        let (id, rx) = {
            let mut state = self.inner.state.lock().unwrap();
            if let Some((_, tx)) = state.jobs.values().find(|(p, _)| *p == key) {
                let _ = tx.send(Action::Open);
                return;
            }
            let id = state.next_id;
            state.next_id += 1;
            let (tx, rx) = unbounded_channel();
            state.jobs.insert(id, (key.clone(), tx));
            (id, rx)
        };
        self.inner
            .ui
            .push(id, View::busy(file_name(&key), &t!("status-preparing")));
        let job = Job {
            id,
            jobs: self.clone(),
            rx,
            name: file_name(&key),
            path: key,
            cloud: None,
            doc: None,
        };
        self.inner.rt.spawn(job.run(source));
    }

    /// 前回削除できなかった一時ファイルを、裏で削除する。ログインしていないサービスの分は残す
    /// （ここでログインを求めない）。
    pub fn delete_pending(&self) {
        let inner = self.inner.clone();
        self.inner.rt.spawn(async move {
            delete_pending(&inner.pending_deletes, &inner.clouds).await;
        });
    }

    /// UI のボタン操作を該当するファイルの処理に渡す。
    pub fn send(&self, id: i32, action: Action) {
        if let Some((_, tx)) = self.inner.state.lock().unwrap().jobs.get(&id) {
            let _ = tx.send(action);
        }
    }

    fn update(&self, id: i32, view: View) {
        self.inner.ui.set(id, view);
    }

    /// 行を消す。最後の 1 行だったらアプリを終了する。
    fn finish(&self, id: i32) {
        self.inner.state.lock().unwrap().jobs.remove(&id);
        self.inner.ui.remove(id);
    }
}

/// 削除できなかった一時ファイルを削除する。ログインしていないサービスの分は残す。
pub async fn delete_pending(store: &SessionStore, clouds: &Clouds) {
    for session in store.list() {
        let Some(doc) = &session.remote else {
            let _ = store.remove(&session.id);
            continue;
        };
        let Ok(cloud) = clouds.get(session.provider) else {
            continue;
        };
        if !cloud.auth().is_logged_in().unwrap_or(false) {
            continue;
        }
        if cloud.delete(doc).await.is_ok() {
            let _ = store.remove(&session.id);
        }
    }
}

/// 1 行分の表示内容。UI スレッドの外で組み立てて渡す。
#[derive(Clone, Default)]
pub struct View {
    pub name: String,
    pub status: String,
    pub detail: String,
    pub detail_kind: DetailKind,
    pub busy: bool,
    /// 編集に使っているサービス名（使い分けている人にだけ表示する）。
    pub service: &'static str,
    /// ファイル名をクリックするとエディタを開き直せる。
    pub openable: bool,
    /// クラウド上に編集中のファイルがある（閉じると失われる）。
    pub active: bool,
    /// （ラベル、操作、強調するか）
    pub buttons: Vec<(String, Action, bool)>,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum DetailKind {
    #[default]
    None,
    Warning,
    Error,
}

impl View {
    fn busy(name: String, status: &str) -> Self {
        Self {
            name,
            status: status.into(),
            busy: true,
            ..Default::default()
        }
    }
}

/// 編集画面に添える注意・エラー。
#[derive(Clone, Default)]
struct Notice {
    text: String,
    kind: DetailKind,
}

impl Notice {
    fn warnings(warnings: &[String]) -> Self {
        Self {
            text: warnings.join("\n"),
            kind: if warnings.is_empty() {
                DetailKind::None
            } else {
                DetailKind::Warning
            },
        }
    }

    fn error(e: &anyhow::Error) -> Self {
        Self {
            text: describe(e),
            kind: DetailKind::Error,
        }
    }
}

enum Source {
    New(PathBuf, Option<ProviderId>),
    Resumed(Box<Session>),
}

enum Outcome {
    Saved { target: PathBuf, cleanup: Cleanup },
    Unchanged { cleanup: Cleanup },
    Discarded { cleanup: Cleanup },
}

impl Outcome {
    /// 結果の表示。`path` は元のファイル。
    fn status(kind: &OutcomeKind, path: &Path) -> String {
        match kind {
            OutcomeKind::Saved(target) if *target == path => t!("status-saved"),
            OutcomeKind::Saved(target) => t!("status-saved-as", name = file_name(target)),
            OutcomeKind::Unchanged => t!("status-unchanged"),
            OutcomeKind::Discarded => t!("status-discarded"),
        }
    }
}

/// 片付ける前に、結果の表示を決めるための種類。
enum OutcomeKind<'a> {
    Saved(&'a Path),
    Unchanged,
    Discarded,
}

/// クラウド上の一時ファイルの片付けの結果。
enum Cleanup {
    Done,
    /// エディタで開かれていたので、次の起動時に削除する。
    Deferred,
    Failed(String),
}

struct Job {
    id: i32,
    jobs: Jobs,
    rx: UnboundedReceiver<Action>,
    name: String,
    path: PathBuf,
    /// 編集に使うクラウド。決まるまでは `None`。
    cloud: Option<Arc<Cloud>>,
    doc: Option<RemoteDoc>,
}

impl Job {
    fn cloud(&self) -> &Cloud {
        self.cloud.as_deref().expect("クラウドは最初に決める")
    }

    async fn run(mut self, source: Source) {
        let path = match &source {
            Source::New(path, _) => path.clone(),
            Source::Resumed(session) => session.local_path.clone(),
        };
        let result = match source {
            Source::New(path, provider) => self.start_new(&path, provider).await,
            Source::Resumed(session) => self.resume(*session).await,
        };
        match result {
            Ok(Outcome::Discarded {
                cleanup: Cleanup::Done,
            }) => {}
            Ok(outcome) => {
                let (kind, cleanup) = match &outcome {
                    Outcome::Saved { target, cleanup } => (OutcomeKind::Saved(target), cleanup),
                    Outcome::Unchanged { cleanup } => (OutcomeKind::Unchanged, cleanup),
                    Outcome::Discarded { cleanup } => (OutcomeKind::Discarded, cleanup),
                };
                let status = Outcome::status(&kind, &path);
                match cleanup {
                    Cleanup::Done => {
                        self.show(View {
                            status,
                            ..self.view()
                        });
                        tokio::time::sleep(DONE_DISPLAY).await;
                    }
                    Cleanup::Deferred => {
                        self.show(View {
                            status,
                            detail: t!("cleanup-deferred"),
                            detail_kind: DetailKind::Warning,
                            ..self.view()
                        });
                        tokio::time::sleep(DONE_DISPLAY * 2).await;
                    }
                    // 読む前に消えないよう、閉じるまで表示する。
                    Cleanup::Failed(e) => {
                        let detail = t!("cleanup-failed", error = e.as_str());
                        self.show(View {
                            status,
                            detail,
                            detail_kind: DetailKind::Warning,
                            buttons: vec![(t!("button-close"), Action::Dismiss, false)],
                            ..self.view()
                        });
                        self.wait(&[Action::Dismiss]).await;
                    }
                }
            }
            Err(e) => {
                self.show(View {
                    status: t!("status-open-failed"),
                    detail: describe(&e),
                    detail_kind: DetailKind::Error,
                    buttons: vec![(t!("button-close"), Action::Dismiss, false)],
                    ..self.view()
                });
                self.wait(&[Action::Dismiss]).await;
            }
        }
        self.jobs.finish(self.id);
    }

    async fn start_new(&mut self, path: &Path, requested: Option<ProviderId>) -> Result<Outcome> {
        let file = LocalFile::read(path)?;
        let profile = profile_for(path)?;
        let provider = match self.jobs.inner.clouds.choose(requested) {
            Some(provider) => provider,
            None => self.ask_default().await,
        };
        let Some(provider) = self.choose_supported(provider, profile).await? else {
            return Ok(Outcome::Discarded {
                cleanup: Cleanup::Done,
            });
        };
        self.ensure_login().await?;
        let prepared = profile.pre_upload(&file, provider)?;

        // アップロード中に終了しても後から分かるように、先にセッションを保存する。
        let mut session = Session::new(
            file.path.clone(),
            file.sha256.clone(),
            prepared.meta,
            provider,
        );
        let sessions = &self.jobs.inner.sessions;
        sessions.save(&session)?;
        self.busy(&t!("status-uploading"));
        let uploaded = self
            .cloud()
            .upload(&file.file_name(), &prepared.bytes, profile)
            .await;
        let doc = match uploaded {
            Ok(doc) => doc,
            Err(e) => {
                let _ = sessions.remove(&session.id);
                return Err(e);
            }
        };
        session.remote = Some(doc.clone());
        if let Err(e) = sessions.save(&session) {
            let _ = self.cloud().delete(&doc).await;
            let _ = sessions.remove(&session.id);
            return Err(e);
        }
        open_browser(&doc.editor_url);
        self.doc = Some(doc);

        let notice = Notice::warnings(&prepared.warnings);
        self.edit_loop(&session, profile, notice).await
    }

    /// 既定のサービスがまだ選ばれていないので尋ねる。同時に開いた別のファイルの行や
    /// 「設定」欄で選ばれたら、それを使う。
    async fn ask_default(&mut self) -> ProviderId {
        let clouds = self.jobs.inner.clouds.clone();
        let mut chosen = clouds.watch_default();
        if let Some(p) = *chosen.borrow_and_update() {
            return p;
        }
        let choices: Vec<_> = ProviderId::ALL
            .into_iter()
            .filter(|p| clouds.available(*p))
            .collect();
        self.show(View {
            status: t!("status-choose-service"),
            detail: t!("detail-choose-service"),
            buttons: choices
                .iter()
                .map(|p| (p.name().to_owned(), Action::Choose(*p), false))
                .collect(),
            ..self.view()
        });
        let allowed: Vec<_> = choices.iter().map(|p| Action::Choose(*p)).collect();
        tokio::select! {
            action = self.wait(&allowed) => {
                let Action::Choose(p) = action else { unreachable!() };
                clouds.set_default(p);
                p
            }
            p = async {
                loop {
                    // 送信側は Clouds が持ち続けるので、受信が終わることはない。
                    if chosen.changed().await.is_err() {
                        std::future::pending::<()>().await;
                    }
                    if let Some(p) = *chosen.borrow_and_update() {
                        break p;
                    }
                }
            } => p,
        }
    }

    /// この形式を編集できるクラウドを決め、`self.cloud` に入れる。指定のクラウドで編集できず、
    /// もう一方なら編集できるときは、切り替えるか尋ねる。やめたら `None`。
    async fn choose_supported(
        &mut self,
        provider: ProviderId,
        profile: &dyn FormatProfile,
    ) -> Result<Option<ProviderId>> {
        let clouds = &self.jobs.inner.clouds;
        let cloud = clouds.get(provider)?;
        if cloud.supports(profile) {
            self.cloud = Some(cloud);
            return Ok(Some(provider));
        }
        let message = err!(
            "cloud-unsupported-format",
            service = provider.name(),
            format = profile.name()
        );
        let other = provider.other();
        let Some(alternative) = clouds.get(other).ok().filter(|c| c.supports(profile)) else {
            bail!(message);
        };
        self.show(View {
            status: message.to_string(),
            buttons: vec![
                (t!("button-close"), Action::Dismiss, false),
                (open_with_label(other), Action::SwitchProvider, true),
            ],
            ..self.view()
        });
        Ok(
            match self.wait(&[Action::SwitchProvider, Action::Dismiss]).await {
                Action::SwitchProvider => {
                    self.cloud = Some(alternative);
                    Some(other)
                }
                _ => None,
            },
        )
    }

    async fn resume(&mut self, session: Session) -> Result<Outcome> {
        let profile = profile_for(&session.local_path)?;
        self.cloud = Some(self.jobs.inner.clouds.get(session.provider)?);
        let doc = session.remote.clone().context(err!("session-no-remote"))?;
        self.ensure_login().await?;
        self.doc = Some(doc);
        let notice = Notice {
            text: t!("notice-resumed"),
            kind: DetailKind::Warning,
        };
        self.edit_loop(&session, profile, notice).await
    }

    /// 編集中の画面。保存・変更なし・破棄のどれかで終わり、セッションを消す。
    async fn edit_loop(
        &mut self,
        session: &Session,
        profile: &dyn FormatProfile,
        mut notice: Notice,
    ) -> Result<Outcome> {
        let doc = self.doc.clone().expect("アップロード済み");
        let outcome = loop {
            // 注意やエラーがなければ、タブを閉じると早く終わることを案内する。
            let (detail, detail_kind) = if notice.text.is_empty() && self.cloud().saves_lazily() {
                // 保存前に閉じると最後の編集を失うおそれがあるので、「保存済み」を確かめてもらう。
                (t!("hint-close-tab"), DetailKind::None)
            } else {
                (notice.text.clone(), notice.kind)
            };
            self.show(View {
                status: t!("status-editing"),
                detail,
                detail_kind,
                buttons: vec![
                    (t!("button-discard"), Action::Discard, false),
                    (t!("button-save"), Action::Save, true),
                ],
                ..self.editing_view()
            });
            // エディタを閉じるまで内容が確定しないクラウドでは、タブが閉じられたら変更を確かめる。
            let action = if self.cloud().saves_lazily() {
                let cloud = self.cloud.clone().expect("クラウドは最初に決める");
                tokio::select! {
                    action = self.wait(&[Action::Save, Action::Discard]) => Some(action),
                    () = tab_closed(&cloud, &doc, profile) => None,
                }
            } else {
                Some(self.wait(&[Action::Save, Action::Discard]).await)
            };
            let Some(action) = action else {
                match self.check_after_tab_closed(session, profile, &doc).await {
                    // 変更がなければ、そのまま終える。
                    Ok(true) => {
                        let cleanup = self.cleanup(session, &doc, OutcomeKind::Unchanged).await;
                        break Outcome::Unchanged { cleanup };
                    }
                    // 保存は利用者が選んだときだけにする。窓を前に出して知らせる。
                    Ok(false) => {
                        notice = Notice {
                            text: t!("notice-tab-closed"),
                            kind: DetailKind::Warning,
                        };
                        self.jobs.inner.ui.bring_to_front();
                    }
                    Err(e) => notice = Notice::error(&e),
                }
                continue;
            };
            if action == Action::Discard {
                self.show(View {
                    status: t!("status-confirm-discard"),
                    buttons: vec![
                        (t!("button-back"), Action::Back, false),
                        (t!("button-confirm-discard"), Action::ConfirmDiscard, true),
                    ],
                    ..self.editing_view()
                });
                if self.wait(&[Action::ConfirmDiscard, Action::Back]).await == Action::Back {
                    continue;
                }
                self.busy(&t!("status-discarding"));
                let cleanup = self.cleanup(session, &doc, OutcomeKind::Discarded).await;
                break Outcome::Discarded { cleanup };
            }

            match self.try_save(session, profile, &doc).await {
                Ok(Some(outcome)) => break outcome,
                // ユーザーがエディタに戻ることを選んだ。
                Ok(None) => {}
                // エディタは開いたままなので、直してもらって再試行できる。
                Err(e) => notice = Notice::error(&e),
            }
        };
        // 書き戻しは済んでいるので、セッションを消せなくても結果は変わらない。
        let _ = self.jobs.inner.sessions.remove(&session.id);
        Ok(outcome)
    }

    /// 保存を試みる。ユーザーが途中でやめたら `None`。
    async fn try_save(
        &mut self,
        session: &Session,
        profile: &dyn FormatProfile,
        doc: &RemoteDoc,
    ) -> Result<Option<Outcome>> {
        let path = &session.local_path;
        self.busy(&t!("status-checking"));
        let doc = &self.cloud().edited_doc(doc, profile).await?;
        let Some(changed) = self.changed(session, profile, doc).await? else {
            return Ok(None);
        };
        if !changed {
            let cleanup = self.cleanup(session, doc, OutcomeKind::Unchanged).await;
            return Ok(Some(Outcome::Unchanged { cleanup }));
        }

        let checks = self.cloud().save_checks(doc, profile).await;
        let mut as_workbook = false;
        if !checks.warnings.is_empty() {
            let mut buttons = vec![(t!("button-back-to-editor"), Action::Back, false)];
            if checks.multiple_sheets {
                buttons.push((t!("button-save-as-xlsx"), Action::SaveAsWorkbook, false));
                buttons.push((
                    t!("button-save-first-sheet", format = profile.name()),
                    Action::Proceed,
                    true,
                ));
            } else {
                buttons.push((t!("button-save-anyway"), Action::Proceed, true));
            }
            self.show(View {
                status: t!("status-check-before-save"),
                detail: checks.warnings.join("\n"),
                detail_kind: DetailKind::Warning,
                buttons,
                ..self.editing_view()
            });
            match self
                .wait(&[Action::Proceed, Action::SaveAsWorkbook, Action::Back])
                .await
            {
                Action::Back => return Ok(None),
                Action::SaveAsWorkbook => as_workbook = true,
                _ => {}
            }
        }

        self.busy(&t!("status-downloading"));
        let bytes = if as_workbook {
            let fetched = self.cloud().fetch_workbook(doc, profile).await?;
            // 全シートを含む xlsx として読めなければ書き出さない。
            format::sheet_names(&fetched)?;
            fetched
        } else {
            let fetched = self.cloud().fetch(doc, profile).await?;
            profile.post_fetch(fetched, &session.meta)?
        };

        // 別の形式で保存する場合は元のファイルに触れないので、保存先が既にあるかだけを見る。
        let save_extension = if as_workbook {
            Some("xlsx")
        } else {
            profile.save_extension()
        };
        let (target, conflict, status) = match save_extension {
            Some(ext) => {
                // マクロのあるファイルは、クラウドがマクロ有効形式に変換することがある。
                let converted = (!as_workbook)
                    .then(|| format::converted_extension(profile, &doc.name))
                    .flatten();
                let target = path.with_extension(converted.as_deref().unwrap_or(ext));
                let status = t!("status-target-exists", name = file_name(&target));
                (target.clone(), target.exists(), status)
            }
            None => (
                path.clone(),
                !file::unchanged_on_disk(path, &session.sha256)?,
                t!("status-original-changed"),
            ),
        };
        let target = if !conflict {
            target
        } else {
            let alternate = writeback::alternate_path(&target);
            self.show(View {
                status,
                detail: t!("detail-save-as", name = file_name(&alternate)),
                detail_kind: DetailKind::Warning,
                buttons: vec![
                    (t!("button-cancel"), Action::Back, false),
                    (t!("button-save-as"), Action::SaveAs, false),
                    (t!("button-overwrite"), Action::Overwrite, true),
                ],
                ..self.editing_view()
            });
            match self
                .wait(&[Action::Overwrite, Action::SaveAs, Action::Back])
                .await
            {
                Action::Overwrite => target,
                Action::SaveAs => alternate,
                _ => return Ok(None),
            }
        };

        loop {
            self.busy(&t!("status-saving"));
            let written = Settings::load().backup_dir().and_then(|dir| {
                let backups = Backups {
                    dir,
                    keep: self.jobs.inner.backup_keep,
                };
                writeback::write_back(
                    &target,
                    &bytes,
                    &WindowsReplacer,
                    Some(&backups),
                    &local_timestamp(),
                )
            });
            match written {
                Ok(_) => break,
                Err(e) => {
                    self.show(View {
                        status: t!("status-save-failed"),
                        detail: describe(&e),
                        detail_kind: DetailKind::Error,
                        buttons: vec![
                            (t!("button-cancel"), Action::Back, false),
                            (t!("button-retry"), Action::Retry, true),
                        ],
                        ..self.editing_view()
                    });
                    if self.wait(&[Action::Retry, Action::Back]).await == Action::Back {
                        return Ok(None);
                    }
                }
            }
        }
        // 書き戻しに成功してから片付ける。
        let cleanup = self
            .cleanup(session, doc, OutcomeKind::Saved(&target))
            .await;
        Ok(Some(Outcome::Saved { target, cleanup }))
    }

    async fn ensure_login(&mut self) -> Result<()> {
        let jobs = self.jobs.clone();
        let _guard = jobs.inner.login.lock().await;
        let cloud = self.cloud();
        if cloud.auth().is_logged_in()? {
            return Ok(());
        }
        self.busy(&t!("status-login", account = cloud.id().account()));
        self.cloud()
            .auth()
            .login(|url| open_browser(url.as_str()))
            .await
    }

    /// クラウド上で編集されたか。エディタを閉じるまで内容が確定しないクラウドでは、
    /// 閉じられるのを待ってから調べる（開いたまま取得すると、最後の編集が抜けた古い内容になる）。
    /// エディタに戻ることを選んだら `None`。
    async fn changed(
        &mut self,
        session: &Session,
        profile: &dyn FormatProfile,
        doc: &RemoteDoc,
    ) -> Result<Option<bool>> {
        if self.cloud().saves_lazily() && !self.wait_editor_closed(doc).await? {
            return Ok(None);
        }
        Ok(Some(self.differs(session, profile, doc).await?))
    }

    /// タブが閉じられたあと、変更がないか確かめる。
    async fn check_after_tab_closed(
        &mut self,
        session: &Session,
        profile: &dyn FormatProfile,
        doc: &RemoteDoc,
    ) -> Result<bool> {
        self.busy(&t!("status-checking"));
        let doc = &self.cloud().edited_doc(doc, profile).await?;
        Ok(!self.differs(session, profile, doc).await?)
    }

    /// クラウド上の内容が、アップロードしたときと違うか。
    ///
    /// Office for the web は、見ただけでもファイルを保存し直すことがある（デスクトップの Office で
    /// 保存したファイルや、CSV から作った xlsx）。CSV / TSV は元の形式に戻せば比べられるので、
    /// 版が変わっていても、戻した内容が元のファイルと同じなら変更なしとする。
    /// 戻せないとき（元の文字コードで表せない文字があるなど）は変更ありとし、保存の処理で知らせる。
    async fn differs(
        &self,
        session: &Session,
        profile: &dyn FormatProfile,
        doc: &RemoteDoc,
    ) -> Result<bool> {
        if self.cloud().current_version(doc).await? == doc.version {
            return Ok(false);
        }
        if profile.family() != Family::DelimitedText {
            return Ok(true);
        }
        let fetched = self.cloud().fetch(doc, profile).await?;
        let same = profile
            .post_fetch(fetched, &session.meta)
            .is_ok_and(|bytes| file::sha256_hex(&bytes) == session.sha256);
        Ok(!same)
    }

    /// エディタ（ブラウザのタブ）が閉じられるのを待つ。エディタに戻ることを選んだら `false`。
    async fn wait_editor_closed(&mut self, doc: &RemoteDoc) -> Result<bool> {
        let mut shown = false;
        loop {
            if !self.cloud().is_open_in_editor(doc).await? {
                return Ok(true);
            }
            if !shown {
                shown = true;
                self.show(View {
                    status: t!("status-close-tab"),
                    detail: t!("detail-close-tab", service = self.cloud().id().name()),
                    busy: true,
                    buttons: vec![(t!("button-back-to-editor"), Action::Back, false)],
                    ..self.editing_view()
                });
            }
            tokio::select! {
                _ = self.wait(&[Action::Back]) => return Ok(false),
                _ = tokio::time::sleep(EDITOR_POLL) => {}
            }
        }
    }

    /// クラウド上の編集用ファイルを片付ける。失敗しても書き戻しの結果には影響しない。
    ///
    /// エディタで開かれていて削除できないときは（Office for the web）、ブラウザのタブが
    /// 閉じられるのを待ちながら削除をやり直す。待つのをやめたら、次の起動時に削除する。
    async fn cleanup(
        &mut self,
        session: &Session,
        doc: &RemoteDoc,
        kind: OutcomeKind<'_>,
    ) -> Cleanup {
        let error = match self.cloud().delete(doc).await {
            Ok(()) => return Cleanup::Done,
            Err(e) => e,
        };
        if !error.is::<Locked>() {
            return Cleanup::Failed(describe(&error));
        }
        self.show(View {
            status: Outcome::status(&kind, &session.local_path),
            detail: t!("detail-locked"),
            detail_kind: DetailKind::Warning,
            busy: true,
            buttons: vec![(t!("button-delete-next-time"), Action::Dismiss, false)],
            ..self.view()
        });
        let deadline = tokio::time::Instant::now() + UNLOCK_WAIT;
        while tokio::time::Instant::now() < deadline {
            tokio::select! {
                _ = self.wait(&[Action::Dismiss]) => break,
                _ = tokio::time::sleep(UNLOCK_POLL) => {}
            }
            match self.cloud().delete(doc).await {
                Ok(()) => return Cleanup::Done,
                Err(e) if e.is::<Locked>() => {}
                Err(e) => return Cleanup::Failed(describe(&e)),
            }
        }
        match self.jobs.inner.pending_deletes.save(session) {
            Ok(()) => Cleanup::Deferred,
            Err(e) => Cleanup::Failed(t!(
                "cleanup-defer-failed",
                error = describe(&error),
                reason = describe(&e)
            )),
        }
    }

    /// 指定した操作のどれかが来るまで待つ。「開く」はいつでも受け付ける。
    async fn wait(&mut self, allowed: &[Action]) -> Action {
        loop {
            // 送信側は Jobs が持ち続けるので、受信が終わることはない。
            let Some(action) = self.rx.recv().await else {
                return std::future::pending().await;
            };
            if action == Action::Open {
                self.reopen_editor();
            } else if allowed.contains(&action) {
                return action;
            }
        }
    }

    /// エディタを開き直す。エディタが変換したコピーがあれば、そちらを開く
    /// （元のファイルを開くと、もう一度変換して別のコピーを作ってしまう）。
    /// 待っている処理が途中でやめられても開けるように、別のタスクで調べる。
    fn reopen_editor(&self) {
        let (Some(cloud), Some(doc)) = (self.cloud.clone(), self.doc.clone()) else {
            return;
        };
        let profile = profile_for(&self.path);
        self.jobs.inner.rt.spawn(async move {
            let edited = match profile {
                Ok(profile) => cloud.edited_doc(&doc, profile).await.ok(),
                Err(_) => None,
            };
            open_browser(&edited.unwrap_or(doc).editor_url);
        });
    }

    fn view(&self) -> View {
        View {
            name: self.name.clone(),
            service: self.service(),
            ..Default::default()
        }
    }

    fn service(&self) -> &'static str {
        match &self.cloud {
            Some(cloud) if self.jobs.inner.clouds.multiple() => cloud.id().name(),
            _ => "",
        }
    }

    fn editing_view(&self) -> View {
        View {
            openable: true,
            active: true,
            ..self.view()
        }
    }

    fn busy(&self, status: &str) {
        self.show(View {
            busy: true,
            active: self.doc.is_some(),
            service: self.service(),
            ..View::busy(self.name.clone(), status)
        });
    }

    fn show(&self, view: View) {
        self.jobs.update(self.id, view);
    }
}

/// エディタ（ブラウザのタブ）が開かれ、そのあと閉じられるまで待つ。
/// 開かれたのを確かめられなければ終わらない（ブラウザが開かなかったときや、読み込みの途中で
/// 終えないように）。確かめられなかったとき（ネットワークの一時的な不調など）は数えない。
async fn tab_closed(cloud: &Cloud, doc: &RemoteDoc, profile: &dyn FormatProfile) {
    let mut opened = false;
    let mut closed = 0;
    // スリープ中は止まる時計もあるので、壁時計で測る。
    let mut last = SystemTime::now();
    let mut quiet_until = last;
    loop {
        tokio::time::sleep(TAB_POLL).await;
        let before = SystemTime::now();
        if resumed(last, before) {
            quiet_until = before + TAB_RESUME_GRACE;
        }
        // エディタが変換したコピーを編集するときは、コピーができてからそちらを見る。
        let open = match cloud.edited_doc(doc, profile).await {
            Ok(edited) => cloud.is_open_in_editor(&edited).await,
            Err(e) => Err(e),
        };
        // 確かめている間に眠ることもある。
        last = SystemTime::now();
        if resumed(before, last) {
            quiet_until = last + TAB_RESUME_GRACE;
        }
        match open {
            Ok(true) => {
                opened = true;
                closed = 0;
            }
            Ok(false) if opened && last >= quiet_until => {
                closed += 1;
                if closed >= TAB_CLOSED_CHECKS {
                    return;
                }
            }
            _ => closed = 0,
        }
    }
}

/// `from` から `to` までに時計が大きく進んでいたか（PC がスリープから戻ったか）。
fn resumed(from: SystemTime, to: SystemTime) -> bool {
    to.duration_since(from).unwrap_or_default() > TAB_POLL + TAB_RESUME_GAP
}

fn profile_for(path: &Path) -> Result<&'static dyn FormatProfile> {
    let ext = file::extension(path).unwrap_or_default();
    format::find_profile(&ext).with_context(|| {
        err!(
            "unsupported-format",
            ext = ext.as_str(),
            supported = format::supported_extensions()
        )
    })
}

/// 「〜で開く」ボタンの文字。
fn open_with_label(provider: ProviderId) -> String {
    t!("button-open-with", service = provider.name())
}

fn open_browser(url: &str) {
    let _ = open::that_detached(url);
}
