//! 名前付きパイプによる単一インスタンス化。
//!
//! 最初に起動したプロセスがパイプのサーバーになる。2 つ目以降のプロセスは
//! 引数（ファイルパス）を 1 行ずつ書き込んで、すぐに終了する。

use std::{io, time::Duration};

use anyhow::{Context, Result, bail};
use cloudedit_core::APP_NAME;
use cloudedit_i18n::err;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::windows::named_pipe::{ClientOptions, NamedPipeServer, ServerOptions},
    time::{sleep, timeout},
};
use windows_sys::Win32::Foundation::{
    ERROR_ACCESS_DENIED, ERROR_FILE_NOT_FOUND, ERROR_PIPE_BUSY, GetLastError,
};
use windows_sys::Win32::System::Pipes::WaitNamedPipeW;
use windows_sys::Win32::UI::WindowsAndMessaging::{ASFW_ANY, AllowSetForegroundWindow};

const RETRIES: usize = 20;
const RETRY_DELAY: Duration = Duration::from_millis(50);
const READ_TIMEOUT: Duration = Duration::from_secs(2);
/// 引数として受け付ける最大サイズ（不正なクライアント対策）。
const MAX_MESSAGE: u64 = 1024 * 1024;

pub enum Instance {
    /// このプロセスが最初のインスタンス。
    Primary(InstanceServer),
    /// 既存のインスタンスに引数を渡した。このプロセスは終了してよい。
    Forwarded,
}

pub struct InstanceServer {
    name: String,
    pipe: NamedPipeServer,
}

/// 最初のインスタンスになるか、既存のインスタンスに `args` を渡す。
/// tokio ランタイムの中で呼ぶこと。
pub async fn acquire(args: &[String]) -> Result<Instance> {
    let name = pipe_name();
    for _ in 0..RETRIES {
        match ServerOptions::new().first_pipe_instance(true).create(&name) {
            Ok(pipe) => return Ok(Instance::Primary(InstanceServer { name, pipe })),
            Err(e) if is(&e, ERROR_ACCESS_DENIED) => {}
            Err(e) => return Err(e).context(err!("instance-pipe-failed")),
        }
        match ClientOptions::new().open(&name) {
            Ok(mut client) => {
                // 既存のインスタンスがウィンドウを前面に出せるようにする。
                // SAFETY: 引数は定数のみ。
                unsafe {
                    AllowSetForegroundWindow(ASFW_ANY);
                }
                let mut message = args.join("\n");
                message.push('\n');
                client.write_all(message.as_bytes()).await?;
                client.shutdown().await?;
                return Ok(Instance::Forwarded);
            }
            // 既存のインスタンスが終了しかけている、または別の接続を処理中。
            Err(e) if is(&e, ERROR_FILE_NOT_FOUND) || is(&e, ERROR_PIPE_BUSY) => {
                sleep(RETRY_DELAY).await;
            }
            Err(e) => return Err(e).context(err!("instance-connect-failed")),
        }
    }
    bail!(err!("instance-forward-failed"))
}

impl InstanceServer {
    /// 次のインスタンスから渡された引数を待つ。
    pub async fn next(&mut self) -> Result<Vec<String>> {
        self.pipe.connect().await?;
        // 次の接続を受けるために新しいパイプを用意してから、届いた内容を読む。
        let next = ServerOptions::new().create(&self.name)?;
        let pipe = std::mem::replace(&mut self.pipe, next);
        let mut buf = Vec::new();
        timeout(READ_TIMEOUT, pipe.take(MAX_MESSAGE).read_to_end(&mut buf))
            .await
            .context(err!("instance-receive-timeout"))??;
        Ok(String::from_utf8_lossy(&buf)
            .lines()
            .filter(|l| !l.is_empty())
            .map(str::to_owned)
            .collect())
    }
}

/// CloudEdit のウィンドウが起動中か（このユーザーの最初のインスタンスのパイプがあるか）。
/// パイプには接続しないので、起動中のインスタンスには何も届かない。
pub fn is_running() -> bool {
    let name: Vec<u16> = pipe_name().encode_utf16().chain(Some(0)).collect();
    // SAFETY: name は NUL 終端済みで、呼び出し中は生存している。
    let available = unsafe { WaitNamedPipeW(name.as_ptr(), 1) } != 0;
    // 別の接続を処理中で待ちきれなかった場合（ERROR_SEM_TIMEOUT など）も起動中とみなす。
    available || unsafe { GetLastError() } != ERROR_FILE_NOT_FOUND
}

/// ユーザーごとに別のパイプ名にする。
fn pipe_name() -> String {
    let user = std::env::var("USERNAME").unwrap_or_default();
    format!(r"\\.\pipe\{APP_NAME}-{user}")
}

fn is(e: &io::Error, code: u32) -> bool {
    e.raw_os_error() == Some(code as i32)
}
