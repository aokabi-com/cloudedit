# CloudEdit 的繁體中文文字。索引鍵和變數與 en.ftl 相同（錯誤碼只寫在 en.ftl）。

## Common

error-code = 錯誤碼：{ $code }
quoted = 「{ $text }」
list-separator = 、
list-and-more = { $list } 等

## Files

file-not-found = 找不到檔案：{ $path }
file-read-failed = 無法讀取：{ $path }

## Edit records (sessions)

session-dir-failed = 無法建立存放編輯記錄的資料夾：{ $path }
session-save-failed = 無法儲存編輯記錄
session-remove-failed = 無法刪除編輯記錄

## Saving and backups

backup-dir-failed = 無法建立備份資料夾：{ $path }
backup-copy-failed = 無法備份：{ $path } → { $backup }
backup-remove-failed = 無法刪除 { $path }
writeback-temp-failed = 無法寫入暫存檔：{ $path }
writeback-save-failed = 無法儲存：{ $path }
writeback-replace-failed = 無法取代 { $path }（請確認檔案未在 Excel 或其他應用程式中開啟）

## Formats

format-xlsx = Excel 活頁簿
format-xlsm = Excel 啟用巨集的活頁簿
format-xls = Excel 97-2003 活頁簿
format-docx = Word 文件
format-doc = Word 97-2003 文件
format-pptx = PowerPoint 簡報
format-ppt = PowerPoint 97-2003 簡報
format-odt = OpenDocument 文字
format-ods = OpenDocument 試算表
format-odp = OpenDocument 簡報

opendocument-converted = { $format }會轉換成 Google 的格式來編輯，因此儲存後格式和版面配置可能會改變。
opendocument-limited = Microsoft 365 無法編輯{ $format }的部分功能，儲存後格式和版面配置可能會改變。
opendocument-format-mismatch = 下載的檔案已不是{ $format }格式，因此已停止寫回（原始檔案未變更）。
office-saved-as-new = Google 不會以{ $format }格式儲存，因此編輯內容會在相同資料夾中另存為新的 .{ $ext } 檔案（原始檔案維持不變）。
office-convert-to-edit = Microsoft 365 無法直接編輯這種舊格式。請在瀏覽器中切換到編輯模式，並在出現提示時選擇轉換檔案。編輯內容會在相同資料夾中另存為新的 .{ $ext } 檔案（原始檔案維持不變）。
office-macros-warning = 巨集無法在瀏覽器中執行。如果儲存時巨集已遺失，CloudEdit 不會寫回檔案。
office-not-new-format = 下載的檔案不是預期的新格式，因此已停止儲存（原始檔案未變更）。
office-format-mismatch = 下載的檔案格式與原始的{ $format }不同，因此已停止寫回（原始檔案未變更）。
office-macros-lost = 下載的檔案中巨集已遺失，因此已停止寫回（原始檔案未變更）。

## CSV and TSV

csv-meta-missing = 缺少格式資訊「{ $key }」
csv-meta-encoding = 記錄的編碼不明
csv-export-not-utf8 = 匯出的 { $format } 不是 UTF-8
csv-contains-nul = 無法偵測編碼（檔案可能是沒有 BOM 的 UTF-16）。請將檔案儲存為有 BOM 的 UTF-16 或 UTF-8，然後再試一次。
csv-bom-mismatch = 檔案開頭是 { $encoding } 的 BOM，但內容無法以 { $encoding } 讀取
csv-detect-failed = 無法偵測編碼（檔案無法以 { $encoding } 讀取）
csv-unencodable = { $chars }無法以原始編碼（{ $encoding }）儲存。請在編輯器中取代這些字元。
csv-to-workbook-failed = 無法將檔案轉換成 Excel 格式（檔案可能太大，或包含 Excel 無法處理的值）
csv-from-workbook-failed = 無法讀取編輯後的 Excel 檔案（原始檔案未變更）
csv-warning-examples = { $message }（例如：{ $examples }）
csv-warning-leading-zero = 部分值開頭的 0 可能會消失
csv-warning-long-number = 16 位數以上的數字可能會遺失末尾的位數
csv-warning-date = 部分值可能會轉換成日期或時間，顯示方式會因此改變
csv-warning-currency = 部分貨幣金額的顯示方式可能會改變
csv-warning-written-back = 儲存時，這些轉換後的值會直接寫回檔案。

## Clouds

account-google = Google 帳戶
account-microsoft = Microsoft 帳戶
cloud-file-locked = 檔案已在編輯器中開啟，因此無法刪除
cloud-unsupported-format = { $service } 無法編輯 { $format }
upload-failed = 上傳失敗
download-failed = 下載失敗

## Sign-in

login-timeout = 登入逾時
login-no-refresh-token = 登入未傳回重新整理權杖
not-logged-in = 您尚未登入 { $service }
token-refresh-failed = 無法更新 { $service } 的登入。請重新登入。
auth-server-error = { $service } 登入伺服器錯誤（{ $status }）：{ $body }
token-broken = 已儲存的登入資訊已損毀
login-state-mismatch = 登入狀態不符（可能是無效的重新導向）
login-denied = 未獲得存取權：{ $error }
login-no-code = 登入未傳回授權碼
random-failed = 無法產生亂數：{ $error }
login-page-done = 您已登入。請關閉此分頁並返回 CloudEdit。
login-page-failed = 登入失敗。請查看 CloudEdit 視窗。

## Google

google-api-error = Google API 錯誤（{ $status }）：{ $body }
upload-no-url = 未傳回上傳網址
google-client-missing = 找不到 OAuth 用戶端設定。請將在 Google Cloud 建立的「電腦版應用程式」用戶端 JSON 放在 { $path }（請參閱 BUILDING.md）。
google-client-not-desktop = { $path } 不是「電腦版應用程式」的用戶端設定
multiple-sheets = 共有 { $count } 個工作表。{ $format } 只能保存第一個工作表「{ $first }」。若要保留所有工作表，請在同一資料夾中另存為新的 .xlsx 檔案（原始檔案會保持不變）。
google-sheets-check-failed = 無法確認工作表數量（請確認已在 Google Cloud 啟用 Sheets API）：{ $error }

## Microsoft 365

microsoft-lock-check-failed = 無法確認檔案是否已在編輯器中開啟
microsoft-not-converted = 檔案尚未轉換，因此沒有可儲存的內容。請在瀏覽器中切換到編輯模式，並在出現提示時選擇轉換檔案。如果不需要編輯，請按一下「捨棄」。
microsoft-multiple-copies = 檔案已轉換 { $count } 次。只會儲存最後變更的複本「{ $name }」。
microsoft-graph-error = Microsoft Graph 錯誤（{ $status }）：{ $body }

## Windows

credential-read-failed = 無法讀取認證（Win32 錯誤 { $error }）
credential-too-large = 認證太大（{ $size } 位元組）
credential-save-failed = 無法儲存認證（Win32 錯誤 { $error }）
credential-delete-failed = 無法刪除認證（Win32 錯誤 { $error }）
credential-read-failed-file = 無法讀取已儲存的登入資訊
folder-create-failed = 無法建立 { $path }
credential-save-failed-file = 無法儲存登入資訊
credential-delete-failed-file = 無法刪除登入資訊
credential-encrypt-failed = 無法加密登入資訊（Win32 錯誤 { $error }）
credential-decrypt-failed = 無法解密已儲存的登入資訊（Win32 錯誤 { $error }）。請重新登入。
instance-pipe-failed = 無法建立管道
instance-connect-failed = 無法連線到執行中的 CloudEdit
instance-forward-failed = 無法與執行中的 CloudEdit 通訊
instance-receive-timeout = 接收引數逾時
registry-failed = 無法變更登錄機碼 { $key }（Win32 錯誤 { $error }）
menu-edit = 在雲端編輯
menu-edit-with = 選擇雲端服務編輯
file-type-legacy = 使用 CloudEdit 編輯的檔案
file-type-document = CloudEdit 文件
file-type-spreadsheet = CloudEdit 試算表
file-type-presentation = CloudEdit 簡報
file-type-csv = CloudEdit CSV 檔案
file-type-tsv = CloudEdit TSV 檔案
list-item = • { $text }
and-n-more = 以及其他 { $count } 個

## Command line

usage =
    使用方式：
      cloudedit <檔案>...  在瀏覽器的編輯器中編輯檔案，並寫回原始檔案
      cloudedit --provider google|microsoft <檔案>...
                           使用指定的服務編輯（不變更預設服務）
      cloudedit            繼續編輯上次關閉 CloudEdit 時正在編輯的檔案
      cloudedit login [google|microsoft]   登入（省略時為 Google）
      cloudedit logout [google|microsoft]  登出（省略時為 Google）
      cloudedit whoami     顯示已登入的帳戶
      cloudedit default [google|microsoft] 顯示或變更預設服務
      cloudedit --accounts 開啟設定（預設服務、登入、備份、語言）
      cloudedit --install    安裝並將 CloudEdit 加入右鍵功能表（更新時也相同）
      cloudedit --uninstall  解除安裝
      cloudedit --register   將此 exe 以目前的位置加入右鍵功能表（開發用）
      cloudedit --unregister 從右鍵功能表移除 CloudEdit
cli-error = 錯誤：{ $error }
cli-bad-service = 請將服務指定為 google 或 microsoft：{ $name }
cli-too-many-args =
    引數太多

    { $usage }
cli-whoami-no-args = whoami 不接受引數
cli-provider-missing = --provider 後面缺少服務名稱
cli-unknown-option = 不明的選項：{ $option }
cli-login-allow = 請在瀏覽器中允許存取您的 { $account }。
cli-browser-failed =
    無法開啟瀏覽器。請開啟此網址：
    { $url }
cli-logged-in = 已登入 { $service }：{ $user }
cli-logged-out = 已登出 { $service }。
cli-not-logged-in = 尚未登入（`{ $command }`）
cli-default-service = 預設服務：{ $service }
cli-default-not-chosen = 尚未選擇預設服務（第一次開啟檔案時會選擇）
cli-default-set = 預設服務現在是 { $service }。
store-no-install =
    Microsoft Store 版本無法使用此功能（不需要安裝或登錄）。
    若要解除安裝，請前往「設定 → 應用程式 → 已安裝的應用程式」。
runtime-failed = 無法啟動非同步執行階段
env-missing = 未設定環境變數 { $name }

## Install and uninstall

install-ask =
    要安裝 CloudEdit 嗎？

    只會為您個人安裝，不需要系統管理員權限。
    CloudEdit 會加入右鍵功能表的「開啟檔案」中。
install-done =
    已安裝 CloudEdit：{ $path }

    請在檔案（{ $extensions }）上按一下滑鼠右鍵，然後在「開啟檔案」中選擇「CloudEdit」。

    若要按兩下開啟檔案，請在「開啟檔案」中選擇「選擇其他應用程式」，選取 CloudEdit，並設定為一律使用此應用程式。
legacy-uninstall-ask =
    已安裝舊版的 CloudEdit（不是 Microsoft Store 版本）。

    如果兩者都安裝，「開啟檔案」和「已安裝的應用程式」中會出現兩個 CloudEdit。要解除安裝舊版嗎？
install-dir-failed = 無法建立安裝資料夾：{ $path }
exe-path-unknown = 無法確定執行中 exe 的位置
install-replace-failed = 無法取代 { $path }。請關閉 CloudEdit，然後再試一次。
install-copy-failed = 無法複製到 { $path }
register-done = 已加入右鍵功能表：{ $path }
unregister-done = 已從右鍵功能表移除。
uninstall-running =
    CloudEdit 正在執行。
    請關閉 CloudEdit 視窗，然後重新解除安裝。
uninstall-unsaved-ask =
    有 { $count } 項編輯尚未寫回原始檔案：
    { $files }

    如果解除安裝，就無法再將這些編輯寫回原始檔案。

    仍要解除安裝嗎？
    如果取消，會顯示正在編輯的檔案。請儲存或捨棄編輯，然後重新解除安裝。
uninstall-backups-ask =
    仍有原始檔案的備份（{ $count } 個檔案）：
    { $path }

    要一併刪除備份嗎？
    如果保留，不再需要時可以自行刪除。
uninstall-done = 已解除安裝 CloudEdit。
uninstall-signout-failed =
    無法刪除登入資訊：{ $error }
    請在 Windows 的「認證管理員」中刪除 CloudEdit 的項目。
uninstall-backups-kept =
    已保留備份：
    { $path }
uninstall-backups-failed = 無法刪除備份：{ $error }
uninstall-unsaved-kept =
    已保留尚未寫回原始檔案的編輯記錄。
    重新安裝 CloudEdit 後，可以繼續儲存或捨棄這些編輯。
uninstall-unexpected-dir = 安裝資料夾不在預期的位置，因此不會刪除：{ $path }
uninstall-remove-failed = 無法開始刪除安裝資料夾

## Window

icon-failed = 無法載入圖示
window-failed = 無法顯示視窗：{ $error }
settings = 設定
always-on-top = 最上層顯示
hint-open-file = 在要編輯的檔案上按一下滑鼠右鍵，然後在「開啟檔案」中選擇「CloudEdit」。
default-service = 預設服務
default-service-hint = 開啟檔案時未選擇服務的情況下使用的服務
accounts = 帳戶
button-login = 登入
button-logout = 登出
status-login-browser = 請在瀏覽器中登入…
logged-in = 已登入
logged-out = 尚未登入
account-fetch-failed = 無法取得帳戶：{ $error }
backups = 備份
backups-hint = 儲存時，原始檔案會保留在這裡（每個檔案保留最新的 { $count } 份）
button-change = 變更
button-open = 開啟
backup-folder = CloudEdit 備份
documents-folder = 文件
documents-unknown = 找不到「文件」資料夾
settings-save-failed = 無法儲存到 { $path }
backup-pick-title = 選擇備份的儲存位置
backup-left-behind = 先前的備份仍保留在原本的位置（{ $path }）
backup-change-failed = 無法變更備份位置：{ $error }
folder-open-failed = 無法開啟資料夾：{ $error }
open-source-licenses = 開放原始碼授權
notices-open-failed = 無法開啟授權：{ $error }
notice-close-while-editing = 仍有檔案正在編輯。請按一下「完成並儲存」或「捨棄」。如果再次關閉，CloudEdit 會結束，並將編輯內容保留在雲端（下次啟動 CloudEdit 時可以繼續）。

## Editing a file

status-preparing = 正在準備…
status-uploading = 正在上傳…
status-login = 請在瀏覽器中登入您的 { $account }…
status-choose-service = 要使用哪個服務編輯？
detail-choose-service = 選擇的服務會成為預設服務（之後可以在「設定」中變更）
status-editing = 正在瀏覽器中編輯（按一下檔案名稱可重新開啟）
hint-close-tab = 編輯完成後，請確認編輯器顯示「已儲存」，然後關閉瀏覽器分頁。關閉後 CloudEdit 會檢查是否有變更
status-confirm-discard = 要捨棄編輯內容嗎？原始檔案不會變更
status-discarding = 正在捨棄…
status-checking = 正在檢查變更…
status-check-before-save = 儲存前請確認
status-downloading = 正在下載…
status-target-exists = { $name } 已經存在
status-original-changed = 編輯期間，原始檔案已變更（或刪除）
detail-save-as = 如果另存新檔：{ $name }
status-saving = 正在儲存…
status-save-failed = 無法儲存
status-close-tab = 關閉瀏覽器分頁後就會儲存
detail-close-tab = 請確認編輯器顯示「已儲存」，然後關閉分頁。{ $service } 會稍微延遲才將編輯內容寫入檔案，因此在您關閉分頁之前，無法取得最後的編輯內容。
detail-locked = 雲端上的暫存檔已在編輯器中開啟，因此還無法刪除。關閉瀏覽器分頁後就會刪除。
status-saved = 已儲存（原始檔案已備份）
status-saved-as = 已另存新檔：{ $name }
status-unchanged = 沒有變更
status-discarded = 已捨棄
status-open-failed = 無法開啟
notice-resumed = 上次關閉 CloudEdit 時正在編輯這個檔案。請儲存或捨棄編輯內容。
notice-tab-closed = 瀏覽器分頁已關閉。請儲存或捨棄編輯內容。
cleanup-deferred = 雲端上的暫存檔會在下次啟動 CloudEdit 時刪除
cleanup-failed = 無法刪除雲端上的暫存檔。如有需要，請自行刪除：{ $error }
cleanup-defer-failed = { $error }（也無法排定在下次啟動時刪除：{ $reason }）
session-no-remote = 缺少雲端檔案的資訊
unsupported-format = 不支援此格式：.{ $ext }（支援的格式：{ $supported }）
button-close = 關閉
button-discard = 捨棄
button-save = 完成並儲存
button-back = 返回
button-confirm-discard = 捨棄
button-back-to-editor = 返回編輯器
button-save-anyway = 仍要儲存
button-save-as-xlsx = 將所有工作表儲存為 .xlsx
button-save-first-sheet = 將第一個工作表儲存為 { $format }
button-cancel = 取消
button-save-as = 另存新檔
button-overwrite = 覆寫
button-retry = 重試
button-delete-next-time = 下次啟動時刪除
button-open-with = 使用 { $service } 開啟

## Microsoft Store package (AppxManifest.xml). Keep these on one line.

msix-description = 在 Google 或 Microsoft 365 的編輯器中編輯本機檔案，並寫回原始檔案
msix-short-description = 在雲端編輯器中編輯本機檔案
msix-verb-google = 使用 Google 編輯
msix-verb-microsoft = 使用 Microsoft 365 編輯

## Display language (Settings)

language = 語言（Language）
language-system = Windows 設定（{ $language }）
language-change-failed = 無法儲存語言設定：{ $error }
