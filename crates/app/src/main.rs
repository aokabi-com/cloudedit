//! CloudEdit のエントリポイント。

// リリースビルドではコンソールを出さない（エクスプローラーから起動するため）。
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(not(windows))]
compile_error!("CloudEdit アプリは現在 Windows のみ対応です（core などは他 OS でもビルド可）");

mod accounts;
mod args;
mod cloud;
mod gui;
mod install;
mod job;
mod ui;

use std::{env, process::ExitCode};

use anyhow::{Context, Result, bail};
use cloudedit_core::{APP_NAME, provider::ProviderId};
use cloudedit_i18n::{describe, err, t};
use cloudedit_platform_windows::{
    ask_yes_no, attach_parent_console, package::is_packaged, preferred_languages, show_error,
    show_info,
};

use crate::cloud::{Clouds, Settings};

/// 使い方（`cloudedit --help`）。
fn usage() -> String {
    t!("usage")
}

fn main() -> ExitCode {
    cloudedit_i18n::init(preferred_languages(), Settings::load().language.as_deref());
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        // 前回の編集が残っていれば、引数なしでも再開用のウィンドウを開く。
        None if gui::has_pending_sessions() => run_gui(&args, false),
        None | Some("-h" | "--help" | "help") => {
            if attach_parent_console() {
                println!("{}", usage());
            } else if args.is_empty() {
                // エクスプローラーから exe をダブルクリックした。
                return double_clicked();
            } else {
                show_info(APP_NAME, &usage());
            }
            ExitCode::SUCCESS
        }
        Some(command @ ("--install" | "--uninstall" | "--register" | "--unregister")) => {
            let console = attach_parent_console();
            let result = match command {
                // 関連付けもアンインストールも Windows が manifest から行う。
                _ if is_packaged() => Err(err!("store-no-install").into()),
                "--install" => install::install(),
                "--uninstall" => match install::uninstall() {
                    // 中止した（編集中のファイルを表示している）。
                    Ok(None) => return ExitCode::SUCCESS,
                    result => result.map(Option::unwrap_or_default),
                },
                "--register" => install::register_here(),
                _ => install::unregister(),
            };
            report(console, result)
        }
        Some(command @ ("login" | "logout" | "whoami" | "default")) => {
            attach_parent_console();
            let result = tokio::runtime::Runtime::new()
                .context(err!("runtime-failed"))
                .and_then(|rt| rt.block_on(cli(command, &args[1..])));
            match result {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("{}", t!("cli-error", error = describe(&e)));
                    ExitCode::FAILURE
                }
            }
        }
        Some("--accounts") => run_gui(&[], true),
        Some(_) => run_gui(&args, false),
    }
}

/// ダウンロードした exe ならインストールを勧め、インストール済みなら使い方とアカウント欄を示す
/// （Microsoft Store 版をスタートメニューから起動したときも、インストール済みと同じ）。
fn double_clicked() -> ExitCode {
    if is_packaged() || install::is_installed_copy() {
        // 使い方の案内とアカウントの設定を、同じウィンドウに出す。
        run_gui(&[], true)
    } else if ask_yes_no(APP_NAME, &t!("install-ask")) {
        report(false, install::install())
    } else {
        ExitCode::SUCCESS
    }
}

/// コンソールがあれば標準出力に、なければダイアログで結果を伝える。
fn report(console: bool, result: Result<String>) -> ExitCode {
    match (result, console) {
        (Ok(message), true) => {
            println!("{message}");
            ExitCode::SUCCESS
        }
        (Ok(message), false) => {
            show_info(APP_NAME, &message);
            ExitCode::SUCCESS
        }
        (Err(e), true) => {
            eprintln!("{}", t!("cli-error", error = describe(&e)));
            ExitCode::FAILURE
        }
        (Err(e), false) => {
            show_error(APP_NAME, &describe(&e));
            ExitCode::FAILURE
        }
    }
}

fn run_gui(args: &[String], open_accounts: bool) -> ExitCode {
    install::offer_legacy_removal();
    match gui::run(args, open_accounts) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            show_error(APP_NAME, &describe(&e));
            ExitCode::FAILURE
        }
    }
}

async fn cli(command: &str, rest: &[String]) -> Result<()> {
    let provider = match rest {
        [] => None,
        [name] => Some(
            ProviderId::parse(name)
                .with_context(|| err!("cli-bad-service", name = name.as_str()))?,
        ),
        _ => bail!(err!("cli-too-many-args", usage = usage())),
    };
    let clouds = Clouds::load();
    match command {
        "login" => {
            let cloud = clouds.get(provider.unwrap_or_default())?;
            let id = cloud.id();
            cloud
                .auth()
                .login(|url| {
                    println!("{}", t!("cli-login-allow", account = id.account()));
                    if open::that_detached(url.as_str()).is_err() {
                        println!("{}", t!("cli-browser-failed", url = url.as_str()));
                    }
                })
                .await?;
            let user = cloud.current_user().await?;
            println!("{}", t!("cli-logged-in", service = id.name(), user = user));
        }
        "logout" => {
            let id = provider.unwrap_or_default();
            clouds.logout(id).await?;
            println!("{}", t!("cli-logged-out", service = id.name()));
        }
        "whoami" => {
            if provider.is_some() {
                bail!(err!("cli-whoami-no-args"));
            }
            for id in ProviderId::ALL {
                // 設定がなく使えないサービスは表示しない。
                let Ok(cloud) = clouds.get(id) else { continue };
                if cloud.auth().is_logged_in()? {
                    match cloud.current_user().await {
                        Ok(user) => println!("{id}: {user}"),
                        Err(e) => {
                            println!("{id}: {}", t!("account-fetch-failed", error = describe(&e)))
                        }
                    }
                } else {
                    let command = match id {
                        ProviderId::Google => "cloudedit login",
                        ProviderId::Microsoft => "cloudedit login microsoft",
                    };
                    println!("{id}: {}", t!("cli-not-logged-in", command = command));
                }
            }
        }
        "default" => match provider {
            None => match clouds.default_provider() {
                Some(id) => println!("{}", t!("cli-default-service", service = id.name())),
                None => println!("{}", t!("cli-default-not-chosen")),
            },
            Some(id) => {
                clouds.get(id)?;
                clouds.set_default(id);
                println!("{}", t!("cli-default-set", service = id.name()));
            }
        },
        _ => unreachable!(),
    }
    Ok(())
}
