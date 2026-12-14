//! ウィンドウの起動と、他のインスタンスから渡されたファイルの受け付け。

use std::{path::PathBuf, sync::Arc, time::Duration};

use anyhow::{Context, Result};
use cloudedit_core::{
    APP_NAME,
    session::{Session, SessionStore},
};
use cloudedit_i18n::err;
use cloudedit_platform_windows::single_instance::{self, Instance};
use eframe::egui;

use crate::{
    accounts::Accounts,
    args::{self, OpenRequest},
    cloud::Clouds,
    job::Jobs,
    ui::{self, App, UiHandle},
};

/// ファイルごとに残すバックアップの世代数。
pub const BACKUP_GENERATIONS: usize = 10;

/// セッションとバックアップを置く `%LOCALAPPDATA%\CloudEdit`。
/// Store 版ではパッケージ専用のフォルダ（アンインストールで消える）。
pub fn data_dir() -> Result<PathBuf> {
    if let Some(dir) = cloudedit_platform_windows::package::local_state_dir() {
        return Ok(dir);
    }
    let dir =
        std::env::var_os("LOCALAPPDATA").context(err!("env-missing", name = "LOCALAPPDATA"))?;
    Ok(PathBuf::from(dir).join(APP_NAME))
}

pub const SESSIONS_DIR: &str = "sessions";
pub const PENDING_DELETES_DIR: &str = "pending-deletes";
pub const NOTICES_FILE: &str = "THIRD-PARTY-NOTICES.txt";

fn session_store() -> Result<SessionStore> {
    Ok(SessionStore::new(data_dir()?.join(SESSIONS_DIR)))
}

/// 前回の終了時に残ったセッションがあるか（引数なしで起動したときの判定用）。
pub fn has_pending_sessions() -> bool {
    session_store().is_ok_and(|s| !s.list().is_empty())
}

/// 再開できるセッションを返す。アップロード前に終了したものは消す。
fn resumable_sessions(store: &SessionStore) -> Vec<Session> {
    store
        .list()
        .into_iter()
        .filter(|s| {
            if s.remote.is_none() {
                let _ = store.remove(&s.id);
            }
            s.remote.is_some()
        })
        .collect()
}

/// 起動中のインスタンスに「アカウント欄を開く」ことを伝える引数。
const OPEN_ACCOUNTS: &str = "--accounts";

/// `open_accounts` なら、編集するファイルがなくてもアカウント欄を開いたウィンドウを出す。
pub fn run(args: &[String], open_accounts: bool) -> Result<()> {
    let rt = tokio::runtime::Runtime::new().context(err!("runtime-failed"))?;

    let requests = args::parse(args)?;
    let mut forwarded = args::to_forward(&requests);
    if open_accounts {
        forwarded.push(OPEN_ACCOUNTS.into());
    }
    let mut server = match rt.block_on(single_instance::acquire(&forwarded))? {
        Instance::Primary(server) => server,
        Instance::Forwarded => return Ok(()),
    };

    // 単一インスタンスになってから読む（別のプロセスと同じセッションを奪い合わない）。
    let store = session_store()?;
    let resumed = resumable_sessions(&store);
    if requests.is_empty() && resumed.is_empty() && !open_accounts {
        return Ok(());
    }

    let clouds = Arc::new(Clouds::load());
    let ctx = egui::Context::default();
    ui::setup(&ctx);
    let handle = UiHandle::new(ctx.clone());
    let accounts = Accounts::new(rt.handle().clone(), ctx.clone(), clouds.clone());
    if open_accounts {
        handle.open_accounts();
    }
    let jobs = Jobs::new(
        rt.handle().clone(),
        handle.clone(),
        clouds,
        store,
        SessionStore::new(data_dir()?.join(PENDING_DELETES_DIR)),
        BACKUP_GENERATIONS,
    );
    jobs.delete_pending();

    for session in resumed {
        jobs.resume(session);
    }
    for OpenRequest { path, provider } in requests {
        jobs.add(path, provider);
    }

    rt.spawn({
        let jobs = jobs.clone();
        let handle = handle.clone();
        async move {
            loop {
                match server.next().await {
                    Ok(mut forwarded) => {
                        if forwarded.iter().any(|a| a == OPEN_ACCOUNTS) {
                            forwarded.retain(|a| a != OPEN_ACCOUNTS);
                            handle.open_accounts();
                        }
                        // 送り側が組み立てた引数なので、読めないことはない。
                        for OpenRequest { path, provider } in
                            args::parse(&forwarded).unwrap_or_default()
                        {
                            jobs.add(path, provider);
                        }
                        handle.bring_to_front();
                    }
                    // 1 回の接続の失敗で受け付けをやめない。
                    Err(_) => tokio::time::sleep(Duration::from_millis(100)).await,
                }
            }
        }
    });

    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png"))
        .context(err!("icon-failed"))?;
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(APP_NAME)
            .with_app_id(APP_NAME)
            .with_icon(icon)
            .with_inner_size([ui::WIDTH, 120.0])
            .with_min_inner_size([ui::MIN_WIDTH, 0.0]),
        // ウィンドウの位置などを保存しない。
        persist_window: false,
        ..Default::default()
    };
    eframe::run_native_ext(
        APP_NAME,
        options,
        Some(ctx),
        Box::new(move |_| Ok(Box::new(App::new(handle, jobs, accounts)))),
    )
    .map_err(|e| err!("window-failed", error = e.to_string()))?;
    rt.shutdown_background();
    Ok(())
}
