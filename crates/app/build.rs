use std::{
    env, fs,
    path::{Path, PathBuf},
};

fn main() {
    // exe にアイコンとバージョン情報を埋め込む（エクスプローラーや「アプリと機能」に表示される）。
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        println!("cargo:rerun-if-changed=assets/icon.ico");
        let mut res = winresource::WindowsResource::new();
        // アプリのアイコンは最も小さい ID（1）にする。
        res.set_icon("assets/icon.ico");
        // 関連付けたファイルのアイコン（scripts/make-file-icons.py で作る）。
        // ID は src/install.rs の FILE_TYPES と合わせる。
        for (file, id) in [
            ("assets/file-document.ico", "101"),
            ("assets/file-spreadsheet.ico", "102"),
            ("assets/file-presentation.ico", "103"),
            ("assets/file-csv.ico", "104"),
            ("assets/file-tsv.ico", "105"),
        ] {
            println!("cargo:rerun-if-changed={file}");
            res.set_icon_with_id(file, id);
        }
        res.set("ProductName", "CloudEdit")
            .set("FileDescription", "CloudEdit")
            .set("LegalCopyright", "MIT License");
        res.compile()
            .expect("Windows リソースのコンパイルに失敗しました");
    }

    embed_client_secret();
    embed_microsoft_client();
}

/// OAuth クライアント（デスクトップアプリ用。秘密として扱われない）を exe に埋め込み、
/// JSON を置かなくても動く exe を配れるようにする。
///
/// 優先順: ビルド時の環境変数 `CLOUDEDIT_CLIENT_ID` / `CLOUDEDIT_CLIENT_SECRET`
/// → リポジトリのルートの `client_secret.json`（.gitignore 済み）
/// → `%APPDATA%\CloudEdit\client_secret.json`。どれもなければ埋め込まない。
///
/// 実行時のカレントディレクトリとは関係なく、ワークスペースのルートを見る。
fn embed_client_secret() {
    println!("cargo:rerun-if-env-changed=CLOUDEDIT_CLIENT_ID");
    println!("cargo:rerun-if-env-changed=CLOUDEDIT_CLIENT_SECRET");

    let client = match (
        env::var("CLOUDEDIT_CLIENT_ID"),
        env::var("CLOUDEDIT_CLIENT_SECRET"),
    ) {
        (Ok(id), Ok(secret)) => Some((id, secret)),
        _ => from_json(&workspace_root().join("client_secret.json"))
            .or_else(|| from_json(&appdata_json()?)),
    };
    match client {
        Some((id, secret)) => {
            println!("cargo:rustc-env=CLOUDEDIT_EMBEDDED_CLIENT_ID={id}");
            println!("cargo:rustc-env=CLOUDEDIT_EMBEDDED_CLIENT_SECRET={secret}");
        }
        None => println!(
            "cargo:warning=OAuth クライアントを埋め込まずにビルドしました。\
             実行時に %APPDATA%\\CloudEdit\\client_secret.json が必要です\
             （client_secret.json を置いたあとは build.rs を更新するか cargo clean -p cloudedit）"
        ),
    }
}

/// `crates/app` から 2 つ上がワークスペースのルート。
fn workspace_root() -> PathBuf {
    PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("cargo が設定する"))
        .join("..")
        .join("..")
}

fn appdata_json() -> Option<PathBuf> {
    appdata_file("client_secret.json")
}

fn appdata_file(name: &str) -> Option<PathBuf> {
    Some(
        PathBuf::from(env::var_os("APPDATA")?)
            .join("CloudEdit")
            .join(name),
    )
}

/// Microsoft 365 用の Entra ID アプリ（公開クライアントなのでシークレットはない）を埋め込む。
///
/// 優先順: ビルド時の環境変数 `CLOUDEDIT_MICROSOFT_CLIENT_ID`（と `CLOUDEDIT_MICROSOFT_TENANT`）
/// → リポジトリのルートの `microsoft_client.json`（.gitignore 済み）
/// → `%APPDATA%\CloudEdit\microsoft_client.json`。どれもなければ埋め込まない（Microsoft 365 は任意）。
fn embed_microsoft_client() {
    println!("cargo:rerun-if-env-changed=CLOUDEDIT_MICROSOFT_CLIENT_ID");
    println!("cargo:rerun-if-env-changed=CLOUDEDIT_MICROSOFT_TENANT");
    let client = match env::var("CLOUDEDIT_MICROSOFT_CLIENT_ID") {
        Ok(id) => Some((id, env::var("CLOUDEDIT_MICROSOFT_TENANT").ok())),
        Err(_) => microsoft_json(&workspace_root().join("microsoft_client.json"))
            .or_else(|| microsoft_json(&appdata_file("microsoft_client.json")?)),
    };
    if let Some((id, tenant)) = client {
        println!("cargo:rustc-env=CLOUDEDIT_EMBEDDED_MICROSOFT_CLIENT_ID={id}");
        if let Some(tenant) = tenant {
            println!("cargo:rustc-env=CLOUDEDIT_EMBEDDED_MICROSOFT_TENANT={tenant}");
        }
    }
}

fn microsoft_json(path: &Path) -> Option<(String, Option<String>)> {
    if !path.exists() {
        return None;
    }
    println!("cargo:rerun-if-changed={}", path.display());
    let text = fs::read_to_string(path).ok()?;
    let json: serde_json::Value = serde_json::from_str(&text)
        .unwrap_or_else(|e| panic!("{} を読み込めません: {e}", path.display()));
    let field = |name: &str| json.get(name).and_then(|v| v.as_str()).map(str::to_owned);
    let id = field("client_id")
        .unwrap_or_else(|| panic!("{} に client_id がありません", path.display()));
    Some((id, field("tenant")))
}

fn from_json(path: &Path) -> Option<(String, String)> {
    // 存在しないパスを監視すると毎回再実行されるので、あるときだけ監視する。
    if !path.exists() {
        return None;
    }
    println!("cargo:rerun-if-changed={}", path.display());
    let text = fs::read_to_string(path).ok()?;
    let json: serde_json::Value = serde_json::from_str(&text)
        .unwrap_or_else(|e| panic!("{} を読み込めません: {e}", path.display()));
    let installed = json.get("installed").unwrap_or_else(|| {
        panic!(
            "{} は「デスクトップアプリ」用のクライアント設定ではありません",
            path.display()
        )
    });
    let field = |name: &str| -> String {
        installed
            .get(name)
            .and_then(|v| v.as_str())
            .unwrap_or_else(|| panic!("{} に {name} がありません", path.display()))
            .to_owned()
    };
    Some((field("client_id"), field("client_secret")))
}
