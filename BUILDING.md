# ソースからビルドする

Windows の Rust（`stable-x86_64-pc-windows-msvc`）と Visual Studio Build Tools が必要です。

```powershell
cargo build --release
cargo test
.\target\release\cloudedit.exe --install
```

## OAuth クライアント

リポジトリには Google の OAuth クライアント、Microsoft のクライアント ID が含まれていません。それぞれ [Google Cloud Console](https://console.cloud.google.com/)、[Entra 管理センター](https://entra.microsoft.com/)で作成してください（Microsoft 365 を使わない場合、Microsoft のクライアント ID は不要です）。CloudEdit に必要な設定は次のとおりです。

| | Google（Google Cloud） | Microsoft 365（Microsoft Entra ID、任意） |
|---|---|---|
| クライアントの種類 | デスクトップアプリ | パブリック クライアント（モバイルとデスクトップ） |
| リダイレクト URI | 設定不要 | `http://localhost` |
| 有効にする API | Google Drive API、Google Sheets API | なし |
| スコープ（アクセス許可） | `drive.file` | Microsoft Graph の委任: `Files.ReadWrite.AppFolder`、`User.Read`、`offline_access` |
| 設定ファイル | `client_secret.json`（ダウンロードした JSON） | `microsoft_client.json`（`{ "client_id": "..." }`） |

設定ファイルは `%APPDATA%\CloudEdit\` に置くと実行時に読み込みます。ビルド時にそこかリポジトリのルートにあれば、exe に埋め込みます。ビルドしたあとに置いたファイルを埋め込むには、`cargo clean -p cloudedit` を実行してからビルドし直してください。
