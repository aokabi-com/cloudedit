//! CloudEdit のドメイン層。OS・UI・クラウドに依存しない。

pub mod file;
pub mod format;
pub mod provider;
pub mod secret;
pub mod session;
pub mod writeback;

#[cfg(test)]
pub(crate) mod test_util;

/// アプリ名。資格情報のキー、設定ディレクトリ名、UI 表示に使う。
pub const APP_NAME: &str = "CloudEdit";
