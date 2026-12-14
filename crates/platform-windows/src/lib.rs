//! Windows 固有の処理（資格情報、関連付け、単一インスタンス、ファイル置換など）。

#[cfg(windows)]
mod credential;
#[cfg(windows)]
mod fs;
#[cfg(windows)]
pub mod package;
#[cfg(windows)]
mod protected_file;
#[cfg(windows)]
pub mod registry;
#[cfg(windows)]
mod shell;
#[cfg(windows)]
pub mod single_instance;
#[cfg(windows)]
mod theme;

#[cfg(windows)]
pub use credential::CredentialStore;
#[cfg(windows)]
pub use fs::{WindowsReplacer, local_timestamp};
#[cfg(windows)]
pub use protected_file::ProtectedFileStore;
#[cfg(windows)]
pub use shell::{
    ask_yes_no, ask_yes_no_warning, attach_parent_console, documents_dir, show_error, show_info,
};
#[cfg(windows)]
pub use theme::{accent_color, preferred_languages};
