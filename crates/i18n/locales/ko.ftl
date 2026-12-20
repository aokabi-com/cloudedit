# CloudEdit의 한국어 문구. 키와 변수는 en.ftl과 같게 한다(오류 코드는 en.ftl에만 쓴다).

## Common

error-code = 오류 코드: { $code }
quoted = ‘{ $text }’
list-separator = { ", " }
list-and-more = { $list } 등

## Files

file-not-found = 파일을 찾을 수 없습니다: { $path }
file-read-failed = 읽을 수 없습니다: { $path }

## Edit records (sessions)

session-dir-failed = 편집 기록을 저장할 폴더를 만들 수 없습니다: { $path }
session-save-failed = 편집 기록을 저장할 수 없습니다
session-remove-failed = 편집 기록을 삭제할 수 없습니다

## Saving and backups

backup-dir-failed = 백업 폴더를 만들 수 없습니다: { $path }
backup-copy-failed = 백업할 수 없습니다: { $path } → { $backup }
backup-remove-failed = 삭제할 수 없습니다: { $path }
writeback-temp-failed = 임시 파일을 쓸 수 없습니다: { $path }
writeback-save-failed = 저장할 수 없습니다: { $path }
writeback-replace-failed = 파일을 바꿀 수 없습니다: { $path } (Excel 등 다른 앱에서 열려 있지 않은지 확인하세요)

## Formats

format-xlsx = Excel 통합 문서
format-xlsm = Excel 매크로 사용 통합 문서
format-xls = Excel 97-2003 통합 문서
format-docx = Word 문서
format-doc = Word 97-2003 문서
format-pptx = PowerPoint 프레젠테이션
format-ppt = PowerPoint 97-2003 프레젠테이션
format-odt = OpenDocument 텍스트
format-ods = OpenDocument 스프레드시트
format-odp = OpenDocument 프레젠테이션

opendocument-converted = { $format } 파일은 Google 형식으로 변환하여 편집하므로 저장하면 서식과 레이아웃이 바뀔 수 있습니다.
opendocument-limited = Microsoft 365에서는 { $format } 파일의 일부 기능을 편집할 수 없으며, 저장하면 서식과 레이아웃이 바뀔 수 있습니다.
opendocument-format-mismatch = 다운로드한 파일이 더 이상 { $format } 형식이 아니어서 원본 파일에 저장하지 않았습니다(원본 파일은 변경되지 않았습니다).
office-saved-as-new = Google은 { $format } 형식으로 저장하지 않으므로 편집 내용을 같은 폴더에 새 .{ $ext } 파일로 저장합니다(원본 파일은 그대로 남습니다).
office-convert-to-edit = Microsoft 365에서는 이 이전 형식을 직접 편집할 수 없습니다. 브라우저에서 편집으로 전환하고 확인 메시지가 나타나면 변환을 선택하세요. 편집 내용은 같은 폴더에 새 .{ $ext } 파일로 저장됩니다(원본 파일은 그대로 남습니다).
office-macros-warning = 브라우저에서는 매크로를 실행할 수 없습니다. 저장할 때 매크로가 사라져 있으면 원본 파일에 저장하지 않습니다.
office-not-new-format = 다운로드한 파일이 예상한 새 형식이 아니어서 저장을 중단했습니다(원본 파일은 변경되지 않았습니다).
office-format-mismatch = 다운로드한 파일의 형식이 원본({ $format })과 달라 원본 파일에 저장하지 않았습니다(원본 파일은 변경되지 않았습니다).
office-macros-lost = 다운로드한 파일에서 매크로가 사라져 원본 파일에 저장하지 않았습니다(원본 파일은 변경되지 않았습니다).

## CSV and TSV

csv-meta-missing = 형식 정보 ‘{ $key }’이(가) 없습니다
csv-meta-encoding = 기록된 인코딩을 알 수 없습니다
csv-export-not-utf8 = 내보낸 { $format } 파일이 UTF-8이 아닙니다
csv-contains-nul = 인코딩을 확인할 수 없습니다(BOM이 없는 UTF-16일 수 있습니다). 파일을 BOM이 있는 UTF-16 또는 UTF-8로 저장한 후 다시 시도하세요.
csv-bom-mismatch = 파일이 { $encoding } BOM으로 시작하지만 내용을 { $encoding } 인코딩으로 읽을 수 없습니다
csv-detect-failed = 인코딩을 확인할 수 없습니다(파일을 { $encoding } 인코딩으로 읽을 수 없습니다)
csv-unencodable = 다음 문자는 원래 인코딩({ $encoding })으로 저장할 수 없습니다: { $chars }. 편집기에서 다른 문자로 바꾸세요.
csv-to-workbook-failed = Excel 형식으로 변환할 수 없습니다(파일이 너무 크거나 Excel에서 처리할 수 없는 값이 있을 수 있습니다)
csv-from-workbook-failed = 편집한 Excel 파일을 읽을 수 없습니다(원본 파일은 변경되지 않았습니다)
csv-warning-examples = { $message } (예: { $examples })
csv-warning-leading-zero = 일부 값에서 앞자리 0이 사라질 수 있습니다
csv-warning-long-number = 16자리 이상의 숫자는 마지막 자릿수가 손실될 수 있습니다
csv-warning-date = 일부 값이 날짜나 시간으로 변환되어 표기가 바뀔 수 있습니다
csv-warning-currency = 일부 통화 금액의 표기가 바뀔 수 있습니다
csv-warning-written-back = 저장하면 이렇게 변환된 값이 파일에 그대로 기록됩니다.

## Clouds

account-google = Google 계정
account-microsoft = Microsoft 계정
cloud-file-locked = 편집기에서 열려 있어 삭제할 수 없습니다
cloud-unsupported-format = { $service }에서는 { $format } 파일을 편집할 수 없습니다
upload-failed = 업로드하지 못했습니다
download-failed = 다운로드하지 못했습니다

## Sign-in

login-timeout = 로그인 시간이 초과되었습니다
login-no-refresh-token = 로그인 응답에 새로 고침 토큰이 없습니다
not-logged-in = { $service }에 로그인되어 있지 않습니다
token-refresh-failed = { $service } 로그인을 갱신하지 못했습니다. 다시 로그인하세요.
auth-server-error = { $service } 로그인 서버 오류({ $status }): { $body }
token-broken = 저장된 로그인 정보가 손상되었습니다
login-state-mismatch = 로그인 상태 값이 일치하지 않습니다(잘못된 리디렉션일 수 있습니다)
login-denied = 액세스가 허용되지 않았습니다: { $error }
login-no-code = 로그인 응답에 인증 코드가 없습니다
random-failed = 난수를 생성하지 못했습니다: { $error }
login-page-done = 로그인되었습니다. 이 탭을 닫고 CloudEdit으로 돌아가세요.
login-page-failed = 로그인하지 못했습니다. CloudEdit 창을 확인하세요.

## Google

google-api-error = Google API 오류({ $status }): { $body }
upload-no-url = 업로드 URL이 반환되지 않았습니다
google-client-missing = OAuth 클라이언트 설정을 찾을 수 없습니다. Google Cloud에서 만든 ‘데스크톱 앱’ 클라이언트의 JSON 파일을 다음 위치에 두세요: { $path } (BUILDING.md 참조)
google-client-not-desktop = ‘데스크톱 앱’용 클라이언트 설정이 아닙니다: { $path }
multiple-sheets = 시트가 { $count }개 있습니다. { $format }에는 첫 번째 시트 ‘{ $first }’만 저장할 수 있습니다. 모든 시트를 남기려면 같은 폴더에 새 .xlsx 파일로 저장하세요(원래 파일은 그대로 남습니다).
google-sheets-check-failed = 시트 수를 확인하지 못했습니다(Google Cloud에서 Sheets API가 사용 설정되어 있는지 확인하세요): { $error }

## Microsoft 365

microsoft-lock-check-failed = 파일이 편집기에서 열려 있는지 확인하지 못했습니다
microsoft-not-converted = 파일이 아직 변환되지 않아 저장할 내용이 없습니다. 브라우저에서 편집으로 전환하고 확인 메시지가 나타나면 변환을 선택하세요. 편집하지 않으려면 ‘버리기’를 클릭하세요.
microsoft-multiple-copies = 파일이 { $count }번 변환되었습니다. 마지막으로 변경된 ‘{ $name }’만 저장됩니다.
microsoft-graph-error = Microsoft Graph 오류({ $status }): { $body }

## Windows

credential-read-failed = 자격 증명을 읽지 못했습니다(Win32 오류 { $error })
credential-too-large = 자격 증명이 너무 큽니다({ $size }바이트)
credential-save-failed = 자격 증명을 저장하지 못했습니다(Win32 오류 { $error })
credential-delete-failed = 자격 증명을 삭제하지 못했습니다(Win32 오류 { $error })
credential-read-failed-file = 저장된 로그인 정보를 읽을 수 없습니다
folder-create-failed = 폴더를 만들 수 없습니다: { $path }
credential-save-failed-file = 로그인 정보를 저장할 수 없습니다
credential-delete-failed-file = 로그인 정보를 삭제할 수 없습니다
credential-encrypt-failed = 로그인 정보를 암호화할 수 없습니다(Win32 오류 { $error })
credential-decrypt-failed = 저장된 로그인 정보의 암호를 해독할 수 없습니다(Win32 오류 { $error }). 다시 로그인하세요.
instance-pipe-failed = 파이프를 만들 수 없습니다
instance-connect-failed = 실행 중인 CloudEdit에 연결할 수 없습니다
instance-forward-failed = 실행 중인 CloudEdit과 통신하지 못했습니다
instance-receive-timeout = 인수를 받는 시간이 초과되었습니다
registry-failed = 레지스트리 키를 변경할 수 없습니다: { $key } (Win32 오류 { $error })
menu-edit = 클라우드에서 편집
menu-edit-with = 클라우드를 선택하여 편집
file-type-legacy = CloudEdit으로 편집할 파일
file-type-document = CloudEdit 문서
file-type-spreadsheet = CloudEdit 스프레드시트
file-type-presentation = CloudEdit 프레젠테이션
file-type-csv = CloudEdit CSV 파일
file-type-tsv = CloudEdit TSV 파일
list-item = • { $text }
and-n-more = 외 { $count }개

## Command line

usage =
    사용법:
      cloudedit <파일>...  브라우저 편집기에서 파일을 편집하고 원본 파일에 저장
      cloudedit --provider google|microsoft <파일>...
                           지정한 서비스로 편집(기본 서비스는 바뀌지 않음)
      cloudedit            CloudEdit을 마지막으로 닫을 때 편집 중이던 파일을 다시 열기
      cloudedit login [google|microsoft]   로그인(생략하면 Google)
      cloudedit logout [google|microsoft]  로그아웃(생략하면 Google)
      cloudedit whoami     로그인된 계정 표시
      cloudedit default [google|microsoft] 기본 서비스 표시 또는 변경
      cloudedit --accounts 설정 열기(기본 서비스, 로그인, 백업, 언어)
      cloudedit --install    설치하고 마우스 오른쪽 단추 메뉴에 추가(업데이트도 동일)
      cloudedit --uninstall  제거
      cloudedit --register   이 exe를 현재 위치 그대로 마우스 오른쪽 단추 메뉴에 추가(개발용)
      cloudedit --unregister 마우스 오른쪽 단추 메뉴에서 CloudEdit 제거
cli-error = 오류: { $error }
cli-bad-service = 서비스는 google 또는 microsoft로 지정하세요: { $name }
cli-too-many-args =
    인수가 너무 많습니다

    { $usage }
cli-whoami-no-args = whoami에는 인수를 지정할 수 없습니다
cli-provider-missing = --provider 뒤에 서비스 이름이 없습니다
cli-unknown-option = 알 수 없는 옵션: { $option }
cli-login-allow = 브라우저에서 { $account }에 대한 액세스를 허용하세요.
cli-browser-failed =
    브라우저를 열지 못했습니다. 다음 URL을 여세요:
    { $url }
cli-logged-in = { $service }에 로그인했습니다: { $user }
cli-logged-out = { $service }에서 로그아웃했습니다.
cli-not-logged-in = 로그인되어 있지 않습니다(`{ $command }`)
cli-default-service = 기본 서비스: { $service }
cli-default-not-chosen = 기본 서비스를 아직 선택하지 않았습니다(파일을 처음 열 때 선택합니다)
cli-default-set = 기본 서비스를 변경했습니다: { $service }
store-no-install =
    Microsoft Store 버전에서는 사용할 수 없습니다(설치나 등록이 필요하지 않습니다).
    제거하려면 설정 → 앱 → 설치된 앱으로 이동하세요.
runtime-failed = 비동기 런타임을 시작할 수 없습니다
env-missing = 환경 변수 { $name }이(가) 설정되어 있지 않습니다

## Install and uninstall

install-ask =
    CloudEdit을 설치하시겠습니까?

    현재 사용자용으로만 설치되며 관리자 권한이 필요하지 않습니다.
    마우스 오른쪽 단추 메뉴의 ‘연결 프로그램’에 CloudEdit이 추가됩니다.
install-done =
    CloudEdit을 설치했습니다: { $path }

    파일({ $extensions })을 마우스 오른쪽 단추로 클릭하고 ‘연결 프로그램’에서 ‘CloudEdit’을 선택하세요.

    두 번 클릭하여 파일을 열려면 ‘연결 프로그램’에서 ‘다른 앱 선택’을 선택한 다음 CloudEdit을 고르고 항상 이 앱을 사용하도록 설정하세요.
legacy-uninstall-ask =
    이전 버전의 CloudEdit(Microsoft Store 버전이 아닌 것)이 설치되어 있습니다.

    둘 다 설치되어 있으면 ‘연결 프로그램’과 ‘설치된 앱’에 CloudEdit이 두 번 표시됩니다. 이전 버전을 제거하시겠습니까?
install-dir-failed = 설치 폴더를 만들 수 없습니다: { $path }
exe-path-unknown = 실행 중인 exe의 위치를 확인할 수 없습니다
install-replace-failed = 파일을 바꿀 수 없습니다: { $path }. CloudEdit을 닫고 다시 시도하세요.
install-copy-failed = 복사할 수 없습니다: { $path }
register-done = 마우스 오른쪽 단추 메뉴에 추가했습니다: { $path }
unregister-done = 마우스 오른쪽 단추 메뉴에서 제거했습니다.
uninstall-running =
    CloudEdit이 실행 중입니다.
    CloudEdit 창을 닫은 후 다시 제거하세요.
uninstall-unsaved-ask =
    원본 파일에 저장하지 않은 편집이 { $count }개 있습니다:
    { $files }

    제거하면 이 편집 내용을 원본 파일에 저장할 수 없게 됩니다.

    그래도 제거하시겠습니까?
    취소하면 편집 중인 파일이 표시됩니다. 저장하거나 버린 후 다시 제거하세요.
uninstall-backups-ask =
    원본 파일의 백업(파일 { $count }개)이 남아 있습니다:
    { $path }

    백업도 삭제하시겠습니까?
    남겨 두면 필요 없을 때 직접 삭제할 수 있습니다.
uninstall-done = CloudEdit을 제거했습니다.
uninstall-signout-failed =
    로그인 정보를 삭제하지 못했습니다: { $error }
    Windows 자격 증명 관리자에서 CloudEdit 항목을 삭제하세요.
uninstall-backups-kept =
    백업은 남겨 두었습니다:
    { $path }
uninstall-backups-failed = 백업을 삭제하지 못했습니다: { $error }
uninstall-unsaved-kept =
    원본 파일에 저장하지 않은 편집의 기록은 남겨 두었습니다.
    CloudEdit을 다시 설치하면 이어서 저장하거나 버릴 수 있습니다.
uninstall-unexpected-dir = 설치 폴더가 예상한 위치에 없어 삭제하지 않습니다: { $path }
uninstall-remove-failed = 설치 폴더 삭제를 시작할 수 없습니다

## Window

icon-failed = 아이콘을 불러올 수 없습니다
window-failed = 창을 표시하지 못했습니다: { $error }
settings = 설정
always-on-top = 항상 위에 표시
hint-open-file = 편집할 파일을 마우스 오른쪽 단추로 클릭하고 ‘연결 프로그램’에서 ‘CloudEdit’을 선택하세요.
default-service = 기본 서비스
default-service-hint = 서비스를 선택하지 않고 파일을 열 때 사용하는 서비스입니다
accounts = 계정
button-login = 로그인
button-logout = 로그아웃
status-login-browser = 브라우저에서 로그인하세요…
logged-in = 로그인됨
logged-out = 로그인되어 있지 않음
account-fetch-failed = 계정을 가져올 수 없습니다: { $error }
backups = 백업
backups-hint = 저장할 때 원본 파일을 여기에 보관합니다(파일마다 최근 { $count }개)
button-change = 변경
button-open = 열기
backup-folder = CloudEdit 백업
documents-folder = 문서
documents-unknown = 문서 폴더를 찾을 수 없습니다
settings-save-failed = 저장할 수 없습니다: { $path }
backup-pick-title = 백업을 저장할 위치 선택
backup-left-behind = 이전 백업은 기존 위치({ $path })에 남아 있습니다
backup-change-failed = 백업 위치를 변경할 수 없습니다: { $error }
folder-open-failed = 폴더를 열 수 없습니다: { $error }
open-source-licenses = 오픈 소스 라이선스
notices-open-failed = 라이선스를 열 수 없습니다: { $error }
notice-close-while-editing = 아직 편집 중인 파일이 있습니다. ‘완료 및 저장’ 또는 ‘버리기’를 클릭하세요. 창을 다시 닫으면 편집 내용을 클라우드에 남겨 둔 채 CloudEdit이 종료됩니다(다음에 CloudEdit을 시작할 때 이어서 할 수 있습니다).

## Editing a file

status-preparing = 준비 중…
status-uploading = 업로드 중…
status-login = 브라우저에서 { $account }에 로그인하세요…
status-choose-service = 어떤 서비스로 편집하시겠습니까?
detail-choose-service = 선택한 서비스가 기본값이 됩니다(나중에 설정에서 변경할 수 있습니다)
status-editing = 브라우저에서 편집 중(파일 이름을 클릭하면 다시 열기)
hint-close-tab = 편집이 끝나면 편집기에 ‘저장됨’이 표시되는지 확인한 후 브라우저 탭을 닫으세요. 탭을 닫으면 CloudEdit이 변경 내용을 확인합니다
status-confirm-discard = 편집 내용을 버릴까요? 원본은 변경되지 않습니다
status-discarding = 버리는 중…
status-checking = 변경 내용 확인 중…
status-check-before-save = 저장하기 전에 확인하세요
status-downloading = 다운로드 중…
status-target-exists = 이미 있는 파일입니다: { $name }
status-original-changed = 편집하는 동안 원본 파일이 변경(또는 삭제)되었습니다
detail-save-as = 새 파일로 저장할 경우: { $name }
status-saving = 저장 중…
status-save-failed = 저장하지 못했습니다
status-close-tab = 브라우저 탭을 닫으면 저장합니다
detail-close-tab = 편집기에 ‘저장됨’이 표시되는지 확인한 후 탭을 닫으세요. { $service }에서는 편집 내용이 파일에 조금 늦게 반영되므로 탭을 닫을 때까지 마지막 편집 내용을 가져올 수 없습니다.
detail-locked = 클라우드의 임시 파일이 편집기에서 열려 있어 아직 삭제할 수 없습니다. 브라우저 탭을 닫으면 삭제됩니다.
status-saved = 저장했습니다(원본 파일은 백업됨)
status-saved-as = 새 파일로 저장했습니다: { $name }
status-unchanged = 변경 내용이 없습니다
status-discarded = 편집 내용을 버렸습니다
status-open-failed = 열지 못했습니다
notice-resumed = CloudEdit을 마지막으로 닫을 때 편집 중이던 파일입니다. 저장하거나 버리세요.
notice-tab-closed = 브라우저 탭이 닫혔습니다. 저장하거나 버리세요.
cleanup-deferred = 클라우드의 임시 파일은 다음에 CloudEdit을 시작할 때 삭제됩니다
cleanup-failed = 클라우드의 임시 파일을 삭제하지 못했습니다. 필요하면 직접 삭제하세요: { $error }
cleanup-defer-failed = { $error } (다음에 시작할 때 삭제하도록 예약하지도 못했습니다: { $reason })
session-no-remote = 클라우드에 있는 파일의 정보가 없습니다
unsupported-format = 지원하지 않는 형식입니다: .{ $ext } (지원하는 형식: { $supported })
button-close = 닫기
button-discard = 버리기
button-save = 완료 및 저장
button-back = 뒤로
button-confirm-discard = 버리기
button-back-to-editor = 편집기로 돌아가기
button-save-anyway = 그대로 저장
button-save-as-xlsx = 모든 시트를 .xlsx로 저장
button-save-first-sheet = 첫 번째 시트를 { $format }로 저장
button-cancel = 취소
button-save-as = 새 파일로 저장
button-overwrite = 덮어쓰기
button-retry = 다시 시도
button-delete-next-time = 다음 시작 시 삭제
button-open-with = { $service }에서 열기

## Microsoft Store package (AppxManifest.xml). Keep these on one line.

msix-description = 로컬 파일을 Google 또는 Microsoft 365 편집기에서 편집하고 원본 파일에 저장합니다
msix-short-description = 로컬 파일을 클라우드 편집기에서 편집합니다
msix-verb-google = Google에서 편집
msix-verb-microsoft = Microsoft 365에서 편집

## Display language (Settings)

language = 언어(Language)
language-system = Windows 설정({ $language })
language-change-failed = 언어 설정을 저장하지 못했습니다: { $error }
