# CloudEdit の日本語の文言。キーと変数は en.ftl と同じにする（エラーコードは en.ftl にだけ書く）。

## 共通

error-code = エラーコード: { $code }
quoted = 「{ $text }」
list-separator = 、
list-and-more = { $list } など

## ファイル

file-not-found = ファイルが見つかりません: { $path }
file-read-failed = 読み込めません: { $path }

## 編集の記録（セッション）

session-dir-failed = セッションの保存先を作れません: { $path }
session-save-failed = セッションを保存できません
session-remove-failed = セッションを削除できません

## 保存とバックアップ

backup-dir-failed = バックアップ先を作れません: { $path }
backup-copy-failed = バックアップを作れません: { $path } → { $backup }
backup-remove-failed = { $path } を削除できません
writeback-temp-failed = 一時ファイルを書き込めません: { $path }
writeback-save-failed = 保存できません: { $path }
writeback-replace-failed = { $path } を置き換えられません（Excel などで開いていないか確認してください）

## 形式

format-xlsx = Excel ブック
format-xlsm = Excel マクロ有効ブック
format-xls = Excel 97-2003 ブック
format-docx = Word 文書
format-doc = Word 97-2003 文書
format-pptx = PowerPoint プレゼンテーション
format-ppt = PowerPoint 97-2003 プレゼンテーション
format-odt = OpenDocument テキスト
format-ods = OpenDocument スプレッドシート
format-odp = OpenDocument プレゼンテーション

opendocument-converted = { $format } は Google の形式に変換して編集するため、保存すると書式やレイアウトが変わることがあります
opendocument-limited = Microsoft 365 では { $format } の一部の機能を編集できず、保存すると書式やレイアウトが変わることがあります
opendocument-format-mismatch = 取得したファイルが { $format } ではなくなっているため、書き戻しを止めました（元のファイルは変更していません）
office-saved-as-new = Google は { $format } の形式のままでは保存しないため、編集内容は .{ $ext } として同じフォルダに別名で保存します（元のファイルはそのまま残ります）
office-convert-to-edit = Microsoft 365 ではこの形式を直接編集できません。ブラウザで編集に切り替え、確認が出たら変換を選んでください。編集内容は .{ $ext } として同じフォルダに別名で保存します（元のファイルはそのまま残ります）
office-macros-warning = マクロはブラウザ上では実行できません。保存時にマクロが消えていたら書き戻しを止めます
office-not-new-format = 取得したファイルが想定した新しい形式ではないため、保存を止めました（元のファイルは変更していません）
office-format-mismatch = 取得したファイルが元の { $format } と異なる形式になっているため、書き戻しを止めました（元のファイルは変更していません）
office-macros-lost = 取得したファイルではマクロが消えているため、書き戻しを止めました（元のファイルは変更していません）

## CSV・TSV

csv-meta-missing = 形式情報 { $key } がありません
csv-meta-encoding = 記録された文字コードが不明です
csv-export-not-utf8 = エクスポートされた { $format } が UTF-8 ではありません
csv-contains-nul = 文字コードを判定できませんでした（BOM のない UTF-16 の可能性があります）。BOM 付きの UTF-16 か UTF-8 で保存し直してください
csv-bom-mismatch = BOM は { $encoding } ですが、内容が { $encoding } として読めません
csv-detect-failed = 文字コードを判定できませんでした（{ $encoding } として読めません）
csv-unencodable = { $chars }は元の文字コード（{ $encoding }）で保存できません。エディタでこれらの文字を置き換えてください
csv-to-workbook-failed = Excel 形式に変換できませんでした（大きすぎるか、Excel で扱えない値があります）
csv-from-workbook-failed = 編集後の Excel ファイルを読み取れませんでした（元のファイルは変更していません）
csv-warning-examples = { $message }（例: { $examples }）
csv-warning-leading-zero = 先頭の 0 が消える可能性がある値があります
csv-warning-long-number = 16 桁以上の数字は末尾の桁が失われる可能性があります
csv-warning-date = 日付・時刻として変換され、表記が変わる可能性がある値があります
csv-warning-currency = 通貨の表記が変わる可能性がある値があります
csv-warning-written-back = 編集したファイルを保存すると、これらの変換結果がそのまま書き戻されます

## クラウド

account-google = Google アカウント
account-microsoft = Microsoft アカウント
cloud-file-locked = エディタで開かれているため削除できません
cloud-unsupported-format = { $service } では { $format } を編集できません
upload-failed = アップロードに失敗しました
download-failed = ダウンロードに失敗しました

## ログイン

login-timeout = ログインがタイムアウトしました
login-no-refresh-token = refresh_token が返されませんでした
not-logged-in = { $service } にログインしていません
token-refresh-failed = { $service } のログインの更新に失敗しました。もう一度ログインしてください
auth-server-error = { $service } の認証サーバーのエラー ({ $status }): { $body }
token-broken = 保存済みトークンが壊れています
login-state-mismatch = state が一致しません（不正なリダイレクトの可能性）
login-denied = 認可されませんでした: { $error }
login-no-code = 認可コードがありません
random-failed = 乱数の生成に失敗しました: { $error }
login-page-done = 認証が完了しました。このタブを閉じて CloudEdit に戻ってください。
login-page-failed = 認証に失敗しました。CloudEdit の画面を確認してください。

## Google

google-api-error = Google API エラー ({ $status }): { $body }
upload-no-url = アップロード先 URL が返されませんでした
google-client-missing = OAuth クライアント設定が見つかりません。Google Cloud で作成した「デスクトップアプリ」用クライアントの JSON を { $path } に置いてください（BUILDING.md 参照）
google-client-not-desktop = { $path } は「デスクトップアプリ」用のクライアント設定ではありません
multiple-sheets = シートが { $count } 枚あります。{ $format } に保存できるのは先頭のシート「{ $first }」だけです。全シートを残すには、同じフォルダに .xlsx の別のファイルとして保存してください（元のファイルはそのまま残ります）
google-sheets-check-failed = シートの枚数を確認できませんでした（Google Cloud で Sheets API が有効か確認してください）: { $error }

## Microsoft 365

microsoft-lock-check-failed = エディタで開かれているかを確認できませんでした
microsoft-not-converted = まだ変換されていないため、保存する内容がありません。ブラウザで編集に切り替え、確認が出たら変換を選んでください。編集しない場合は「破棄」を押してください
microsoft-multiple-copies = ファイルが { $count } 回変換されています。保存されるのは、最後に変更された「{ $name }」だけです
microsoft-graph-error = Microsoft Graph エラー ({ $status }): { $body }

## Windows

credential-read-failed = 資格情報の読み込みに失敗しました (Win32 error { $error })
credential-too-large = 資格情報が大きすぎます ({ $size } bytes)
credential-save-failed = 資格情報の保存に失敗しました (Win32 error { $error })
credential-delete-failed = 資格情報の削除に失敗しました (Win32 error { $error })
credential-read-failed-file = 保存したログイン情報を読めません
folder-create-failed = { $path } を作れません
credential-save-failed-file = ログイン情報を保存できません
credential-delete-failed-file = ログイン情報を削除できません
credential-encrypt-failed = ログイン情報を暗号化できません (Win32 error { $error })
credential-decrypt-failed = 保存したログイン情報を復号できません (Win32 error { $error })。もう一度ログインしてください
instance-pipe-failed = パイプを作成できません
instance-connect-failed = 既存の CloudEdit に接続できません
instance-forward-failed = 既存の CloudEdit と通信できませんでした
instance-receive-timeout = 引数の受信がタイムアウトしました
registry-failed = レジストリ { $key } を変更できません (Win32 error { $error })
menu-edit = クラウドで編集
menu-edit-with = クラウドを選んで編集
file-type-legacy = CloudEdit で編集するファイル
file-type-document = CloudEdit 文書
file-type-spreadsheet = CloudEdit 表計算
file-type-presentation = CloudEdit プレゼンテーション
file-type-csv = CloudEdit CSV ファイル
file-type-tsv = CloudEdit TSV ファイル
list-item = ・{ $text }
and-n-more = ほか { $count } 件

## コマンドライン

usage =
    使い方:
      cloudedit <file>...  ファイルをブラウザのエディタで編集し、元のファイルに書き戻す
      cloudedit --provider google|microsoft <file>...
                           サービスを指定して編集する（既定のサービスは変えない）
      cloudedit            前回の終了時に編集中だったファイルがあれば再開する
      cloudedit login [google|microsoft]   ログイン（省略すると Google）
      cloudedit logout [google|microsoft]  ログアウト（省略すると Google）
      cloudedit whoami     ログイン中のアカウントを表示
      cloudedit default [google|microsoft] 既定のサービスを表示・変更
      cloudedit --accounts 「設定」欄（既定のサービス・ログイン・バックアップ・表示言語）を開く
      cloudedit --install    インストールして右クリックメニューに登録（更新も同じ）
      cloudedit --uninstall  アンインストール
      cloudedit --register   この exe の場所のまま右クリックメニューに登録（開発用）
      cloudedit --unregister 右クリックメニューから登録を外す
cli-error = エラー: { $error }
cli-bad-service = サービスは google か microsoft で指定してください: { $name }
cli-too-many-args =
    引数が多すぎます

    { $usage }
cli-whoami-no-args = whoami に引数は不要です
cli-provider-missing = --provider の後にサービス名がありません
cli-unknown-option = 不明なオプションです: { $option }
cli-login-allow = ブラウザで { $account } へのアクセスを許可してください。
cli-browser-failed =
    ブラウザを開けませんでした。次の URL を開いてください:
    { $url }
cli-logged-in = { $service } にログインしました: { $user }
cli-logged-out = { $service } からログアウトしました。
cli-not-logged-in = ログインしていません（`{ $command }`）
cli-default-service = 既定のサービス: { $service }
cli-default-not-chosen = 既定のサービスはまだ選ばれていません（最初にファイルを開くときに選びます）
cli-default-set = 既定のサービスを { $service } にしました。
store-no-install =
    Microsoft Store 版では使えません（インストールや登録は不要です）。
    アンインストールは「設定 → アプリ → インストールされているアプリ」から行ってください。
runtime-failed = 非同期ランタイムを起動できません
env-missing = 環境変数 { $name } が設定されていません

## インストールとアンインストール

install-ask =
    CloudEdit をインストールしますか？

    ユーザーごとのインストールで、管理者権限は不要です。
    右クリックメニューの「プログラムから開く」に CloudEdit が追加されます。
install-done =
    CloudEdit をインストールしました: { $path }

    { $extensions } のファイルを右クリックして、「プログラムから開く」の「CloudEdit」を選んでください。

    ダブルクリックで開けるようにするには、「プログラムから開く」の「別のプログラムを選択」で CloudEdit を選び、常にこのアプリを使うようにしてください。
legacy-uninstall-ask =
    以前の版の CloudEdit（Microsoft Store 版ではないもの）がインストールされています。

    両方あると、「プログラムから開く」や「インストールされているアプリ」に CloudEdit が二つ並びます。以前の版をアンインストールしますか？
install-dir-failed = インストール先を作れません: { $path }
exe-path-unknown = 実行中の exe の場所が分かりません
install-replace-failed = { $path } を置き換えられません。CloudEdit を終了してから、もう一度お試しください
install-copy-failed = { $path } にコピーできません
register-done = 右クリックメニューに登録しました: { $path }
unregister-done = 右クリックメニューから登録を外しました。
uninstall-running =
    CloudEdit が起動中です。
    CloudEdit のウィンドウを閉じてから、もう一度アンインストールしてください。
uninstall-unsaved-ask =
    元のファイルに書き戻していない編集が { $count } 件あります:
    { $files }

    アンインストールすると、これらの編集を元のファイルに書き戻せなくなります。

    このままアンインストールしますか？
    中止すると、編集中のファイルを表示します。保存か破棄をしてから、もう一度アンインストールしてください。
uninstall-backups-ask =
    元のファイルのバックアップ（{ $count } ファイル分）が残っています:
    { $path }

    バックアップも削除しますか？
    残した場合は、不要になったときに自分で削除できます。
uninstall-done = CloudEdit をアンインストールしました。
uninstall-signout-failed =
    ログイン情報を削除できませんでした: { $error }
    Windows の「資格情報マネージャー」から CloudEdit の項目を削除してください。
uninstall-backups-kept =
    バックアップは残しています:
    { $path }
uninstall-backups-failed = バックアップを削除できませんでした: { $error }
uninstall-unsaved-kept =
    書き戻していない編集の記録は残しています。
    もう一度インストールすると、続きから保存・破棄できます。
uninstall-unexpected-dir = インストール先が想定外のため削除しません: { $path }
uninstall-remove-failed = インストール先の削除を開始できません

## ウィンドウ

icon-failed = アイコンを読み込めません
window-failed = ウィンドウの表示に失敗しました: { $error }
settings = 設定
always-on-top = 常に手前に表示
hint-open-file = 編集したいファイルを右クリックして、「プログラムから開く」の「CloudEdit」を選んでください。
default-service = 既定のサービス
default-service-hint = サービスを選ばずに開いたときに使うサービスです
accounts = アカウント
button-login = ログイン
button-logout = ログアウト
status-login-browser = ブラウザでログインしてください…
logged-in = ログイン中
logged-out = ログインしていません
account-fetch-failed = アカウントを取得できません: { $error }
backups = バックアップ
backups-hint = 保存するとき、元のファイルをここに残します（ファイルごとに新しい { $count } 個）
button-change = 変更
button-open = 開く
backup-folder = CloudEdit バックアップ
documents-folder = ドキュメント
documents-unknown = ドキュメントフォルダの場所が分かりません
settings-save-failed = { $path } に保存できません
backup-pick-title = バックアップの保存先を選ぶ
backup-left-behind = これまでのバックアップは、前の場所（{ $path }）に残っています
backup-change-failed = 保存先を変えられません: { $error }
folder-open-failed = フォルダを開けません: { $error }
open-source-licenses = オープンソースのライセンス
notices-open-failed = ライセンスを開けません: { $error }
notice-close-while-editing = 編集中のファイルがあります。「完了して保存」か「破棄」を押してください。もう一度閉じると、編集内容をクラウドに残したまま終了します（次回起動時に再開できます）。

## ファイルの編集

status-preparing = 準備中…
status-uploading = アップロード中…
status-login = ブラウザで { $account } にログインしてください…
status-choose-service = どちらのサービスで編集しますか？
detail-choose-service = 選んだサービスが既定になります（あとで「設定」で変えられます）
status-editing = ブラウザで編集中（ファイル名をクリックで開き直す）
hint-close-tab = 編集が終わったら、エディタに「保存済み」と出たのを確かめてからブラウザのタブを閉じてください。閉じると CloudEdit が変更を確かめます
status-confirm-discard = 編集内容を破棄しますか？元のファイルは変更されません
status-discarding = 破棄中…
status-checking = 変更を確認中…
status-check-before-save = 保存する前に確認してください
status-downloading = ダウンロード中…
status-target-exists = { $name } が既にあります
status-original-changed = 編集中に元のファイルが変更（または削除）されました
detail-save-as = 別名で保存する場合: { $name }
status-saving = 保存中…
status-save-failed = 保存できませんでした
status-close-tab = ブラウザのタブを閉じると保存します
detail-close-tab = エディタに「保存済み」と出たのを確かめてから、タブを閉じてください。{ $service } は編集を少し遅れてファイルに反映するため、タブを閉じるまで最後の編集を含んだ内容を取得できません
detail-locked = クラウド上の一時ファイルがエディタで開かれているため、まだ削除できません。ブラウザのタブを閉じると削除します
status-saved = 保存しました（元のファイルはバックアップ済み）
status-saved-as = 別名で保存しました: { $name }
status-unchanged = 変更はありませんでした
status-discarded = 破棄しました
status-open-failed = 開けませんでした
notice-resumed = 前回の終了時に編集中だったファイルです。保存するか破棄してください
notice-tab-closed = ブラウザのタブが閉じられました。保存するか破棄してください
cleanup-deferred = クラウド上の一時ファイルは、次に CloudEdit を起動したときに削除します
cleanup-failed = クラウド上の一時ファイルを削除できませんでした。必要なら手動で削除してください: { $error }
cleanup-defer-failed = { $error }（次回の起動時に削除する予約もできませんでした: { $reason }）
session-no-remote = クラウド上のファイルの情報がありません
unsupported-format = この形式には対応していません: .{ $ext }（対応形式: { $supported }）
button-close = 閉じる
button-discard = 破棄
button-save = 完了して保存
button-back = 戻る
button-confirm-discard = 破棄する
button-back-to-editor = エディタに戻る
button-save-anyway = このまま保存
button-save-as-xlsx = 全シートを .xlsx で保存
button-save-first-sheet = 先頭のシートを { $format } に保存
button-cancel = キャンセル
button-save-as = 別名で保存
button-overwrite = 上書き
button-retry = 再試行
button-delete-next-time = 次回の起動時に削除
button-open-with = { $service } で開く

## Microsoft Store のパッケージ（AppxManifest.xml）。1 行で書く。

msix-description = ローカルのファイルを Google や Microsoft 365 のエディタで編集し、元のファイルに書き戻します
msix-short-description = ローカルのファイルをクラウドのエディタで編集します
msix-verb-google = Google で編集
msix-verb-microsoft = Microsoft 365 で編集

## 表示言語（設定欄）

language = 表示言語（Language）
language-system = Windows の設定（{ $language }）
language-change-failed = 表示言語の設定を保存できませんでした: { $error }
