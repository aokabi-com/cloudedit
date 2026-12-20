# CloudEdit's English messages. English is also the fallback for languages without a translation.
#
# - Error messages (used with err! in the code) have an error code in the .code attribute.
#   Codes are written only in this file: E1xxx files and formats, E2xxx sign-in and clouds,
#   E3xxx Windows, E4xxx the app.
# - Keep variable names ({ $path } etc.) unchanged in translations.

## Common

error-code = Error code: { $code }
quoted = “{ $text }”
list-separator = { ", " }
list-and-more = { $list }, etc.

## Files

file-not-found = File not found: { $path }
    .code = E1001
file-read-failed = Can't read { $path }
    .code = E1002

## Edit records (sessions)

session-dir-failed = Can't create the folder for edit records: { $path }
    .code = E1101
session-save-failed = Can't save the edit record
    .code = E1102
session-remove-failed = Can't delete the edit record
    .code = E1103

## Saving and backups

backup-dir-failed = Can't create the backup folder: { $path }
    .code = E1201
backup-copy-failed = Can't back up { $path } to { $backup }
    .code = E1202
backup-remove-failed = Can't delete { $path }
    .code = E1203
writeback-temp-failed = Can't write the temporary file: { $path }
    .code = E1204
writeback-save-failed = Can't save { $path }
    .code = E1205
writeback-replace-failed = Can't replace { $path } (make sure it isn't open in Excel or another app)
    .code = E1206

## Formats

format-xlsx = Excel Workbook
format-xlsm = Excel Macro-Enabled Workbook
format-xls = Excel 97-2003 Workbook
format-docx = Word Document
format-doc = Word 97-2003 Document
format-pptx = PowerPoint Presentation
format-ppt = PowerPoint 97-2003 Presentation
format-odt = OpenDocument Text
format-ods = OpenDocument Spreadsheet
format-odp = OpenDocument Presentation

opendocument-converted = { $format } files are converted to Google's format for editing, so formatting and layout may change when you save.
opendocument-limited = Some features of { $format } files can't be edited in Microsoft 365, and formatting and layout may change when you save.
opendocument-format-mismatch = Stopped writing back because the downloaded file is no longer in the { $format } format (the original file wasn't changed).
    .code = E1404
office-saved-as-new = Google doesn't save in the { $format } format, so your edits will be saved as a new .{ $ext } file in the same folder (the original file stays as it is).
office-convert-to-edit = Microsoft 365 can't edit this older format directly. In the browser, switch to editing and choose to convert the file when asked. Your edits will be saved as a new .{ $ext } file in the same folder (the original file stays as it is).
office-macros-warning = Macros can't run in the browser. If the macros are gone when you save, CloudEdit won't write the file back.
office-not-new-format = Stopped saving because the downloaded file isn't in the expected newer format (the original file wasn't changed).
    .code = E1401
office-format-mismatch = Stopped writing back because the downloaded file is in a different format from the original { $format } (the original file wasn't changed).
    .code = E1402
office-macros-lost = Stopped writing back because the macros are gone from the downloaded file (the original file wasn't changed).
    .code = E1403

## CSV and TSV

csv-meta-missing = The format information “{ $key }” is missing
    .code = E1301
csv-meta-encoding = The recorded encoding is unknown
    .code = E1302
csv-export-not-utf8 = The exported { $format } isn't UTF-8
    .code = E1303
csv-contains-nul = Couldn't detect the encoding (the file may be UTF-16 without a BOM). Save the file as UTF-16 with a BOM or as UTF-8 and try again.
    .code = E1304
csv-bom-mismatch = The file starts with a { $encoding } BOM, but its contents can't be read as { $encoding }
    .code = E1305
csv-detect-failed = Couldn't detect the encoding (the file can't be read as { $encoding })
    .code = E1306
csv-unencodable = { $chars } can't be saved in the original encoding ({ $encoding }). Replace these characters in the editor.
    .code = E1307
csv-to-workbook-failed = Couldn't convert the file to Excel format (it may be too large or contain values Excel can't handle)
    .code = E1308
csv-from-workbook-failed = Couldn't read the edited Excel file (the original file wasn't changed)
    .code = E1309
csv-warning-examples = { $message } (e.g. { $examples })
csv-warning-leading-zero = Some values may lose their leading zeros
csv-warning-long-number = Numbers with 16 or more digits may lose their last digits
csv-warning-date = Some values may be converted to dates or times and shown differently
csv-warning-currency = The format of some currency amounts may change
csv-warning-written-back = When you save, these converted values are written back as they are.

## Clouds

account-google = Google Account
account-microsoft = Microsoft account
cloud-file-locked = Can't delete it because it's open in the editor
cloud-unsupported-format = { $service } can't edit { $format } files
    .code = E2201
upload-failed = Upload failed
    .code = E2103
download-failed = Download failed
    .code = E2104

## Sign-in

login-timeout = Sign-in timed out
    .code = E2001
login-no-refresh-token = The sign-in didn't return a refresh token
    .code = E2002
not-logged-in = You aren't signed in to { $service }
    .code = E2003
token-refresh-failed = Couldn't renew your { $service } sign-in. Please sign in again.
    .code = E2004
auth-server-error = { $service } sign-in server error ({ $status }): { $body }
    .code = E2005
token-broken = The saved sign-in information is corrupted
    .code = E2006
login-state-mismatch = The sign-in state doesn't match (possibly an invalid redirect)
    .code = E2007
login-denied = Access wasn't granted: { $error }
    .code = E2008
login-no-code = The sign-in didn't return an authorization code
    .code = E2009
random-failed = Couldn't generate a random number: { $error }
    .code = E2010
login-page-done = You're signed in. Close this tab and go back to CloudEdit.
login-page-failed = Sign-in failed. Check the CloudEdit window.

## Google

google-api-error = Google API error ({ $status }): { $body }
    .code = E2101
upload-no-url = No upload URL was returned
    .code = E2102
google-client-missing = OAuth client settings not found. Put the JSON of a “Desktop app” client created in Google Cloud at { $path } (see BUILDING.md).
    .code = E2105
google-client-not-desktop = { $path } isn't a client configuration for a “Desktop app”
    .code = E2106
multiple-sheets = There are { $count } sheets. { $format } can hold only the first sheet, “{ $first }”. To keep all sheets, save them as a new .xlsx file in the same folder (the original file stays as it is).
google-sheets-check-failed = Couldn't check the number of sheets (make sure the Sheets API is enabled in Google Cloud): { $error }

## Microsoft 365

microsoft-lock-check-failed = Couldn't check whether the file is open in the editor
    .code = E2202
microsoft-rename-back-failed = Couldn't restore the file name that was changed for the check
    .code = E2203
microsoft-not-converted = The file hasn't been converted yet, so there's nothing to save. In the browser, switch to editing and choose to convert the file when asked. If you don't need to edit it, discard it.
    .code = E2205
microsoft-multiple-copies = The file was converted { $count } times. Only the most recently changed copy, “{ $name }”, is saved.
microsoft-graph-error = Microsoft Graph error ({ $status }): { $body }
    .code = E2204

## Windows

credential-read-failed = Couldn't read the credential (Win32 error { $error })
    .code = E3001
credential-too-large = The credential is too large ({ $size } bytes)
    .code = E3002
credential-save-failed = Couldn't save the credential (Win32 error { $error })
    .code = E3003
credential-delete-failed = Couldn't delete the credential (Win32 error { $error })
    .code = E3004
credential-read-failed-file = Can't read the saved sign-in information
    .code = E3005
folder-create-failed = Can't create { $path }
    .code = E3006
credential-save-failed-file = Can't save the sign-in information
    .code = E3007
credential-delete-failed-file = Can't delete the sign-in information
    .code = E3008
credential-encrypt-failed = Can't encrypt the sign-in information (Win32 error { $error })
    .code = E3009
credential-decrypt-failed = Can't decrypt the saved sign-in information (Win32 error { $error }). Please sign in again.
    .code = E3010
instance-pipe-failed = Can't create the pipe
    .code = E3101
instance-connect-failed = Can't connect to the running CloudEdit
    .code = E3102
instance-forward-failed = Couldn't communicate with the running CloudEdit
    .code = E3103
instance-receive-timeout = Timed out receiving the arguments
    .code = E3104
registry-failed = Can't change the registry key { $key } (Win32 error { $error })
    .code = E3201
menu-edit = Edit in the cloud
menu-edit-with = Edit in the cloud with
file-type-legacy = File to edit with CloudEdit
file-type-document = CloudEdit Document
file-type-spreadsheet = CloudEdit Spreadsheet
file-type-presentation = CloudEdit Presentation
file-type-csv = CloudEdit CSV File
file-type-tsv = CloudEdit TSV File
list-item = • { $text }
and-n-more = and { $count } more

## Command line

usage =
    Usage:
      cloudedit <file>...  Edit files in a browser editor and write them back to the original files
      cloudedit --provider google|microsoft <file>...
                           Edit with the given service (doesn't change the default service)
      cloudedit            Resume files that were being edited when CloudEdit last closed
      cloudedit login [google|microsoft]   Sign in (Google if omitted)
      cloudedit logout [google|microsoft]  Sign out (Google if omitted)
      cloudedit whoami     Show the signed-in accounts
      cloudedit default [google|microsoft] Show or change the default service
      cloudedit --accounts Open Settings (default service, sign-in, backups, language)
      cloudedit --install    Install and add CloudEdit to the right-click menu (also updates)
      cloudedit --uninstall  Uninstall
      cloudedit --register   Add this exe to the right-click menu where it is (for development)
      cloudedit --unregister Remove CloudEdit from the right-click menu
cli-error = Error: { $error }
cli-bad-service = Specify the service as google or microsoft: { $name }
    .code = E4003
cli-too-many-args =
    Too many arguments

    { $usage }
    .code = E4004
cli-whoami-no-args = whoami takes no arguments
    .code = E4005
cli-provider-missing = The service name is missing after --provider
    .code = E4006
cli-unknown-option = Unknown option: { $option }
    .code = E4007
cli-login-allow = Allow access to your { $account } in the browser.
cli-browser-failed =
    Couldn't open the browser. Open this URL:
    { $url }
cli-logged-in = Signed in to { $service }: { $user }
cli-logged-out = Signed out of { $service }.
cli-not-logged-in = Not signed in (`{ $command }`)
cli-default-service = Default service: { $service }
cli-default-not-chosen = No default service has been chosen yet (you choose one the first time you open a file)
cli-default-set = The default service is now { $service }.
store-no-install =
    This isn't available in the Microsoft Store version (installing and registering aren't needed).
    To uninstall, go to Settings → Apps → Installed apps.
    .code = E4001
runtime-failed = Can't start the async runtime
    .code = E4002
env-missing = The environment variable { $name } isn't set
    .code = E4008

## Install and uninstall

install-ask =
    Install CloudEdit?

    It's installed just for you, and doesn't need administrator rights.
    CloudEdit is added to “Open with” in the right-click menu.
install-done =
    CloudEdit is installed: { $path }

    Right-click a { $extensions } file and choose “CloudEdit” under “Open with”.

    To open files with a double-click, choose “Choose another app” under “Open with”, select CloudEdit, and set it to always use this app.
legacy-uninstall-ask =
    An earlier version of CloudEdit (not the Microsoft Store version) is installed.

    With both installed, CloudEdit appears twice in “Open with” and “Installed apps”. Uninstall the earlier version?
install-dir-failed = Can't create the install folder: { $path }
    .code = E4013
exe-path-unknown = Can't find where the running exe is
    .code = E4014
install-replace-failed = Can't replace { $path }. Close CloudEdit and try again.
    .code = E4016
install-copy-failed = Can't copy to { $path }
    .code = E4017
register-done = Added to the right-click menu: { $path }
unregister-done = Removed from the right-click menu.
uninstall-running =
    CloudEdit is running.
    Close the CloudEdit window, then uninstall again.
    .code = E4015
uninstall-unsaved-ask =
    { $count ->
        [one] There's an edit
       *[other] There are { $count } edits
    } not yet written back to the original files:
    { $files }

    If you uninstall, you won't be able to write these edits back to the original files.

    Uninstall anyway?
    If you cancel, the files being edited are shown. Save or discard them, then uninstall again.
uninstall-backups-ask =
    Backups of the original files ({ $count ->
        [one] 1 file
       *[other] { $count } files
    }) remain:
    { $path }

    Delete the backups too?
    If you keep them, you can delete them yourself when you no longer need them.
uninstall-done = CloudEdit has been uninstalled.
uninstall-signout-failed =
    Couldn't delete the sign-in information: { $error }
    Delete the CloudEdit entries in Windows Credential Manager.
uninstall-backups-kept =
    The backups were kept:
    { $path }
uninstall-backups-failed = Couldn't delete the backups: { $error }
uninstall-unsaved-kept =
    The records of edits not yet written back were kept.
    If you install CloudEdit again, you can save or discard them where you left off.
uninstall-unexpected-dir = Not deleting the install folder because it isn't where expected: { $path }
    .code = E4018
uninstall-remove-failed = Can't start deleting the install folder
    .code = E4019

## Window

icon-failed = Can't load the icon
    .code = E4009
window-failed = Couldn't show the window: { $error }
    .code = E4010
settings = Settings
always-on-top = Always on top
hint-open-file = Right-click the file you want to edit and choose “CloudEdit” under “Open with”.
default-service = Default service
default-service-hint = The service used when you open a file without choosing one
accounts = Accounts
button-login = Sign in
button-logout = Sign out
status-login-browser = Sign in in your browser…
logged-in = Signed in
logged-out = Not signed in
account-fetch-failed = Can't get the account: { $error }
backups = Backups
backups-hint = When you save, the original file is kept here (the latest { $count } per file)
button-change = Change
button-open = Open
backup-folder = CloudEdit Backups
documents-folder = Documents
documents-unknown = Can't find the Documents folder
    .code = E4012
settings-save-failed = Can't save to { $path }
    .code = E4011
backup-pick-title = Choose where to save backups
backup-left-behind = Earlier backups remain in the previous location ({ $path })
backup-change-failed = Can't change the backup location: { $error }
folder-open-failed = Can't open the folder: { $error }
open-source-licenses = Open source licenses
notices-open-failed = Can't open the licenses: { $error }
notice-close-while-editing = Some files are still being edited. Click “Done and save” or “Discard”. If you close again, CloudEdit quits and leaves your edits in the cloud (you can resume them the next time you start CloudEdit).

## Editing a file

status-preparing = Preparing…
status-uploading = Uploading…
status-login = Sign in to your { $account } in the browser…
status-choose-service = Which service do you want to edit with?
detail-choose-service = The service you choose becomes the default (you can change it later in Settings)
status-editing = Editing in the browser (click the file name to reopen it)
hint-close-tab = When you're done, check that the editor shows “Saved”, close the browser tab, and click “Done and save”
status-confirm-discard = Discard your edits? The original file won't be changed
status-discarding = Discarding…
status-checking = Checking for changes…
status-check-before-save = Check before saving
status-downloading = Downloading…
status-target-exists = { $name } already exists
status-original-changed = The original file was changed (or deleted) while you were editing
detail-save-as = If you save as a new file: { $name }
status-saving = Saving…
status-save-failed = Couldn't save
status-close-tab = CloudEdit saves when you close the browser tab
detail-close-tab = Check that the editor shows “Saved”, then close the tab. { $service } writes edits to the file with a short delay, so the latest edits can't be retrieved until you close the tab.
detail-locked = The temporary file in the cloud is open in the editor, so it can't be deleted yet. It's deleted when you close the browser tab.
status-saved = Saved (the original file was backed up)
status-saved-as = Saved as a new file: { $name }
status-unchanged = There were no changes
status-discarded = Discarded
status-open-failed = Couldn't open
notice-resumed = You were editing this file when CloudEdit last closed. Save or discard it.
cleanup-deferred = The temporary file in the cloud will be deleted the next time you start CloudEdit
cleanup-failed = Couldn't delete the temporary file in the cloud. Delete it yourself if needed: { $error }
cleanup-defer-failed = { $error } (couldn't schedule it to be deleted at the next start either: { $reason })
session-no-remote = The information about the file in the cloud is missing
    .code = E4020
unsupported-format = This format isn't supported: .{ $ext } (supported formats: { $supported })
    .code = E4021
button-close = Close
button-discard = Discard
button-save = Done and save
button-back = Back
button-confirm-discard = Discard
button-back-to-editor = Back to editor
button-save-anyway = Save anyway
button-save-as-xlsx = Save all sheets as .xlsx
button-save-first-sheet = Save first sheet as { $format }
button-cancel = Cancel
button-save-as = Save as new file
button-overwrite = Overwrite
button-retry = Retry
button-delete-next-time = Delete at next start
button-open-with = Open with { $service }

## Microsoft Store package (AppxManifest.xml). Keep these on one line.

msix-description = Edit local files in the Google or Microsoft 365 editor and write them back to the original files
msix-short-description = Edit local files in a cloud editor
msix-verb-google = Edit with Google
msix-verb-microsoft = Edit with Microsoft 365

## Display language (Settings)

language = Language
language-system = Windows setting ({ $language })
language-change-failed = Couldn't save the language setting: { $error }
