//! ウィンドウの「設定」欄の状態（既定のサービス・アカウント・バックアップ）。
//! ログイン・ログアウトは裏で実行し、終わったら再描画する。

use std::{
    fs,
    num::NonZeroIsize,
    path::PathBuf,
    sync::{Arc, Mutex},
    thread,
};

use cloudedit_core::{provider::ProviderId, writeback::Backups};
use cloudedit_i18n::{describe, t};
use eframe::egui;
use raw_window_handle::{
    DisplayHandle, HandleError, HasDisplayHandle, HasWindowHandle, RawWindowHandle,
    Win32WindowHandle, WindowHandle,
};
use tokio::runtime::Handle;

use crate::{
    cloud::{self, Clouds, Settings},
    gui, install, ui,
};

/// オープンソース部品のライセンス表示（`scripts/make-notices.py` で作る）。
const NOTICES: &str = include_str!("../../../THIRD-PARTY-NOTICES.txt");

/// 1 サービス分の表示内容。
#[derive(Clone)]
pub struct AccountView {
    pub id: ProviderId,
    pub logged_in: bool,
    /// ログイン中のアカウント（取得できるまでは `None`）。
    pub user: Option<String>,
    /// ログイン・ログアウトの途中。
    pub busy: bool,
    pub error: Option<String>,
}

/// バックアップの保存先の表示内容。
#[derive(Clone, Default)]
pub struct BackupView {
    /// 保存先（ドキュメントの場所が分からないなどで決められなければ `None`）。
    pub dir: Option<PathBuf>,
    /// 保存先を変えたときの案内。
    pub note: Option<String>,
    pub error: Option<String>,
    /// フォルダを選ぶダイアログを開いている。
    pub picking: bool,
}

/// 表示言語の表示内容。
#[derive(Clone, Default)]
pub struct LanguageView {
    /// 選んでいる言語（`en`、`ja` など）。`None` なら Windows の設定に合わせる。
    pub choice: Option<String>,
    /// 言語を変えられなかったときや、その下のライセンス表示を開けなかったときのエラー。
    pub error: Option<String>,
}

/// ダイアログの親にするウィンドウ。スレッドをまたいで渡すため、HWND を数値で持つ。
#[derive(Clone, Copy)]
pub struct Owner(NonZeroIsize);

impl Owner {
    pub fn of(window: &impl HasWindowHandle) -> Option<Self> {
        match window.window_handle().ok()?.as_raw() {
            RawWindowHandle::Win32(h) => Some(Self(h.hwnd)),
            _ => None,
        }
    }
}

impl HasWindowHandle for Owner {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        let raw = RawWindowHandle::Win32(Win32WindowHandle::new(self.0));
        // SAFETY: CloudEdit のウィンドウは、ダイアログを閉じるまで（アプリの終了まで）残る。
        Ok(unsafe { WindowHandle::borrow_raw(raw) })
    }
}

impl HasDisplayHandle for Owner {
    fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
        Ok(DisplayHandle::windows())
    }
}

#[derive(Clone)]
pub struct Accounts {
    rt: Handle,
    ctx: egui::Context,
    clouds: Arc<Clouds>,
    state: Arc<Mutex<Vec<AccountView>>>,
    backup: Arc<Mutex<BackupView>>,
    language: Arc<Mutex<LanguageView>>,
}

impl Accounts {
    pub fn new(rt: Handle, ctx: egui::Context, clouds: Arc<Clouds>) -> Self {
        Self {
            rt,
            ctx,
            clouds,
            state: Arc::default(),
            backup: Arc::default(),
            language: Arc::new(Mutex::new(LanguageView {
                choice: Settings::load().language,
                error: None,
            })),
        }
    }

    pub fn backup(&self) -> BackupView {
        self.backup.lock().unwrap().clone()
    }

    /// バックアップのフォルダを開く。まだなければ作る（最初の保存の前でも場所を確かめられるように）。
    pub fn open_backups(&self) {
        let Some(dir) = self.backup().dir else { return };
        let result = fs::create_dir_all(&dir)
            .map_err(anyhow::Error::from)
            .and_then(|()| Ok(open::that_detached(&dir)?));
        self.backup.lock().unwrap().error = result
            .err()
            .map(|e| t!("folder-open-failed", error = describe(&e)));
        self.ctx.request_repaint();
    }

    /// オープンソース部品のライセンス表示を、テキストファイルに書き出して開く。
    pub fn open_notices(&self) {
        let result = gui::data_dir().and_then(|dir| {
            fs::create_dir_all(&dir)?;
            let path = dir.join(gui::NOTICES_FILE);
            fs::write(&path, NOTICES)?;
            Ok(open::that_detached(&path)?)
        });
        self.language.lock().unwrap().error = result
            .err()
            .map(|e| t!("notices-open-failed", error = describe(&e)));
        self.ctx.request_repaint();
    }

    /// フォルダを選ぶダイアログを出して、バックアップの保存先を変える。`owner` はダイアログの
    /// 親にするウィンドウ（「常に手前に表示」でも、ダイアログが後ろに隠れないように）。
    ///
    /// ダイアログは別のスレッドで出す（ウィンドウのスレッドで出すと、ダイアログを閉じるまで
    /// ウィンドウが再描画されない）。親を指定するので、ダイアログを閉じるまでウィンドウは操作できない。
    pub fn change_backups(&self, owner: Option<Owner>) {
        let old = {
            let mut view = self.backup.lock().unwrap();
            if view.picking {
                return;
            }
            view.picking = true;
            view.dir.clone()
        };
        let this = self.clone();
        thread::spawn(move || {
            let mut dialog = rfd::FileDialog::new().set_title(t!("backup-pick-title"));
            if let Some(owner) = &owner {
                dialog = dialog.set_parent(owner);
            }
            if let Some(start) = old.as_ref().filter(|d| d.exists()) {
                dialog = dialog.set_directory(start);
            }
            let picked = dialog.pick_folder();
            this.backup.lock().unwrap().picking = false;
            if let Some(new) = picked {
                this.set_backup_dir(old, new);
            }
            this.ctx.request_repaint();
        });
    }

    fn set_backup_dir(&self, old: Option<PathBuf>, new: PathBuf) {
        let mut view = self.backup.lock().unwrap();
        if old.as_ref() == Some(&new) {
            return;
        }
        match Settings::set_backup_dir(new.clone()) {
            Ok(()) => {
                // 移すと途中で失敗したときに分かりにくいので、これまでのものは移さない。
                let left = old.filter(|dir| {
                    !Backups {
                        dir: dir.clone(),
                        keep: gui::BACKUP_GENERATIONS,
                    }
                    .folders()
                    .is_empty()
                });
                view.note =
                    left.map(|dir| t!("backup-left-behind", path = cloud::display_path(&dir)));
                view.dir = Some(new);
                view.error = None;
            }
            Err(e) => view.error = Some(t!("backup-change-failed", error = describe(&e))),
        }
    }

    pub fn language(&self) -> LanguageView {
        self.language.lock().unwrap().clone()
    }

    /// 表示言語を変え、すぐに画面に反映する。編集中のファイルの行は、次に表示が変わるときに
    /// 新しい言語になる。
    pub fn set_language(&self, language: Option<String>) {
        cloudedit_i18n::set_language(language.as_deref());
        ui::update_fonts(&self.ctx);
        let result =
            Settings::set_language(language.clone()).and_then(|()| install::refresh_registration());
        *self.language.lock().unwrap() = LanguageView {
            choice: language,
            error: result
                .err()
                .map(|e| t!("language-change-failed", error = describe(&e))),
        };
        // 既定のバックアップのフォルダ名は言語ごとに違うので、読み直す。
        if let Ok(dir) = Settings::load().backup_dir() {
            self.backup.lock().unwrap().dir = Some(dir);
        }
        self.ctx.request_repaint();
    }

    /// 表示する内容。設定がなく使えないサービスは出さない。
    pub fn snapshot(&self) -> Vec<AccountView> {
        self.state.lock().unwrap().clone()
    }

    /// 2 つ以上のサービスを使えるときだけ、既定のサービスを選べる。
    pub fn can_choose_default(&self) -> bool {
        self.clouds.multiple()
    }

    pub fn default_provider(&self) -> Option<ProviderId> {
        self.clouds.default_provider()
    }

    pub fn set_default(&self, provider: ProviderId) {
        self.clouds.set_default(provider);
        self.ctx.request_repaint();
    }

    /// ログイン状態を読み直し、ログイン中のアカウントを取得する。欄を開くたびに呼ぶ
    /// （編集中にログインした場合も反映されるように）。
    pub fn refresh(&self) {
        *self.backup.lock().unwrap() = match Settings::load().backup_dir() {
            Ok(dir) => BackupView {
                dir: Some(dir),
                ..Default::default()
            },
            Err(e) => BackupView {
                error: Some(describe(&e)),
                ..Default::default()
            },
        };
        let views: Vec<AccountView> = ProviderId::ALL
            .into_iter()
            .filter(|p| self.clouds.available(*p))
            .map(|id| AccountView {
                id,
                logged_in: self.clouds.logged_in(id),
                user: None,
                busy: false,
                error: None,
            })
            .collect();
        *self.state.lock().unwrap() = views.clone();
        for view in views.into_iter().filter(|v| v.logged_in) {
            self.fetch_user(view.id);
        }
        self.ctx.request_repaint();
    }

    pub fn login(&self, id: ProviderId) {
        self.update(id, |v| {
            v.busy = true;
            v.error = None;
        });
        let this = self.clone();
        self.rt.spawn(async move {
            let result = match this.clouds.get(id) {
                Ok(cloud) => {
                    cloud
                        .auth()
                        .login(|url| {
                            let _ = open::that_detached(url.as_str());
                        })
                        .await
                }
                Err(e) => Err(e),
            };
            match result {
                Ok(()) => {
                    this.update(id, |v| {
                        v.busy = false;
                        v.logged_in = true;
                    });
                    this.fetch_user(id);
                }
                Err(e) => this.update(id, |v| {
                    v.busy = false;
                    v.error = Some(describe(&e));
                }),
            }
        });
    }

    pub fn logout(&self, id: ProviderId) {
        self.update(id, |v| {
            v.busy = true;
            v.error = None;
        });
        let this = self.clone();
        self.rt.spawn(async move {
            let result = this.clouds.logout(id).await;
            this.update(id, |v| {
                v.busy = false;
                match result {
                    Ok(()) => {
                        v.logged_in = false;
                        v.user = None;
                    }
                    Err(e) => v.error = Some(describe(&e)),
                }
            });
        });
    }

    fn fetch_user(&self, id: ProviderId) {
        let this = self.clone();
        self.rt.spawn(async move {
            let user = match this.clouds.get(id) {
                Ok(cloud) => cloud.current_user().await,
                Err(e) => Err(e),
            };
            this.update(id, |v| match user {
                Ok(user) => v.user = Some(user),
                Err(e) => v.error = Some(t!("account-fetch-failed", error = describe(&e))),
            });
        });
    }

    fn update(&self, id: ProviderId, f: impl FnOnce(&mut AccountView)) {
        if let Some(view) = self.state.lock().unwrap().iter_mut().find(|v| v.id == id) {
            f(view);
        }
        self.ctx.request_repaint();
    }
}
