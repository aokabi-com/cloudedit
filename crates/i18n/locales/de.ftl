# CloudEdits deutsche Texte. Schlüssel und Variablen wie in en.ftl (Fehlercodes stehen nur in en.ftl).

## Common

error-code = Fehlercode: { $code }
quoted = „{ $text }“
list-separator = { ", " }
list-and-more = { $list } usw.

## Files

file-not-found = Datei nicht gefunden: { $path }
file-read-failed = { $path } kann nicht gelesen werden

## Edit records (sessions)

session-dir-failed = Der Ordner für Bearbeitungsdaten kann nicht erstellt werden: { $path }
session-save-failed = Die Bearbeitungsdaten können nicht gespeichert werden
session-remove-failed = Die Bearbeitungsdaten können nicht gelöscht werden

## Saving and backups

backup-dir-failed = Der Sicherungsordner kann nicht erstellt werden: { $path }
backup-copy-failed = { $path } kann nicht unter { $backup } gesichert werden
backup-remove-failed = { $path } kann nicht gelöscht werden
writeback-temp-failed = Die temporäre Datei kann nicht geschrieben werden: { $path }
writeback-save-failed = { $path } kann nicht gespeichert werden
writeback-replace-failed = { $path } kann nicht ersetzt werden (prüfen Sie, ob die Datei in Excel oder einer anderen App geöffnet ist)

## Formats

format-xlsx = Excel-Arbeitsmappe
format-xlsm = Excel-Arbeitsmappe mit Makros
format-xls = Excel 97-2003-Arbeitsmappe
format-docx = Word-Dokument
format-doc = Word 97-2003-Dokument
format-pptx = PowerPoint-Präsentation
format-ppt = PowerPoint 97-2003-Präsentation
format-odt = OpenDocument-Text
format-ods = OpenDocument-Tabelle
format-odp = OpenDocument-Präsentation

opendocument-converted = Dateien vom Typ „{ $format }“ werden zum Bearbeiten in das Google-Format konvertiert. Beim Speichern können sich daher Formatierung und Layout ändern.
opendocument-limited = Einige Funktionen von Dateien des Typs „{ $format }“ können in Microsoft 365 nicht bearbeitet werden. Beim Speichern können sich Formatierung und Layout ändern.
opendocument-format-mismatch = Das Zurückschreiben wurde abgebrochen, weil die heruntergeladene Datei nicht mehr vom Typ „{ $format }“ ist (die Originaldatei wurde nicht geändert).
office-saved-as-new = Google speichert nicht im Format „{ $format }“. Ihre Änderungen werden daher als neue .{ $ext }-Datei im selben Ordner gespeichert (die Originaldatei bleibt unverändert).
office-convert-to-edit = Microsoft 365 kann dieses ältere Format nicht direkt bearbeiten. Wechseln Sie im Browser zur Bearbeitung, und wählen Sie bei der Nachfrage die Konvertierung. Ihre Änderungen werden als neue .{ $ext }-Datei im selben Ordner gespeichert (die Originaldatei bleibt unverändert).
office-macros-warning = Makros können im Browser nicht ausgeführt werden. Falls die Makros beim Speichern fehlen, schreibt CloudEdit die Datei nicht zurück.
office-not-new-format = Das Speichern wurde abgebrochen, weil die heruntergeladene Datei nicht das erwartete neuere Format hat (die Originaldatei wurde nicht geändert).
office-format-mismatch = Das Zurückschreiben wurde abgebrochen, weil die heruntergeladene Datei ein anderes Format hat als das Original ({ $format }). Die Originaldatei wurde nicht geändert.
office-macros-lost = Das Zurückschreiben wurde abgebrochen, weil die Makros in der heruntergeladenen Datei fehlen (die Originaldatei wurde nicht geändert).

## CSV and TSV

csv-meta-missing = Die Formatinformation „{ $key }“ fehlt
csv-meta-encoding = Die gespeicherte Zeichencodierung ist unbekannt
csv-export-not-utf8 = Die exportierte { $format }-Datei ist nicht in UTF-8 codiert
csv-contains-nul = Die Zeichencodierung konnte nicht erkannt werden (möglicherweise UTF-16 ohne BOM). Speichern Sie die Datei als UTF-16 mit BOM oder als UTF-8, und versuchen Sie es erneut.
csv-bom-mismatch = Die Datei beginnt mit einer { $encoding }-BOM, der Inhalt kann aber nicht als { $encoding } gelesen werden
csv-detect-failed = Die Zeichencodierung konnte nicht erkannt werden (die Datei kann nicht als { $encoding } gelesen werden)
csv-unencodable = { $chars } kann in der ursprünglichen Zeichencodierung ({ $encoding }) nicht gespeichert werden. Ersetzen Sie diese Zeichen im Editor.
csv-to-workbook-failed = Die Datei konnte nicht in das Excel-Format konvertiert werden (sie ist möglicherweise zu groß oder enthält Werte, die Excel nicht verarbeiten kann)
csv-from-workbook-failed = Die bearbeitete Excel-Datei konnte nicht gelesen werden (die Originaldatei wurde nicht geändert)
csv-warning-examples = { $message } (z. B. { $examples })
csv-warning-leading-zero = Bei einigen Werten können führende Nullen verloren gehen
csv-warning-long-number = Bei Zahlen mit 16 oder mehr Stellen können die letzten Stellen verloren gehen
csv-warning-date = Einige Werte werden möglicherweise in Datums- oder Uhrzeitangaben umgewandelt und anders dargestellt
csv-warning-currency = Die Schreibweise einiger Währungsbeträge kann sich ändern
csv-warning-written-back = Beim Speichern werden diese umgewandelten Werte so zurückgeschrieben.

## Clouds

account-google = Google-Konto
account-microsoft = Microsoft-Konto
cloud-file-locked = Löschen nicht möglich, weil die Datei im Editor geöffnet ist
cloud-unsupported-format = { $service } kann Dateien vom Typ „{ $format }“ nicht bearbeiten
upload-failed = Fehler beim Hochladen
download-failed = Fehler beim Herunterladen

## Sign-in

login-timeout = Zeitüberschreitung bei der Anmeldung
login-no-refresh-token = Bei der Anmeldung wurde kein Aktualisierungstoken zurückgegeben
not-logged-in = Sie sind nicht bei { $service } angemeldet
token-refresh-failed = Die Anmeldung bei { $service } konnte nicht erneuert werden. Melden Sie sich bitte erneut an.
auth-server-error = Fehler des Anmeldeservers von { $service } ({ $status }): { $body }
token-broken = Die gespeicherten Anmeldedaten sind beschädigt
login-state-mismatch = Der Anmeldestatus stimmt nicht überein (möglicherweise eine ungültige Weiterleitung)
login-denied = Der Zugriff wurde nicht gewährt: { $error }
login-no-code = Bei der Anmeldung wurde kein Autorisierungscode zurückgegeben
random-failed = Es konnte keine Zufallszahl erzeugt werden: { $error }
login-page-done = Sie sind angemeldet. Schließen Sie diesen Tab, und kehren Sie zu CloudEdit zurück.
login-page-failed = Die Anmeldung ist fehlgeschlagen. Sehen Sie im CloudEdit-Fenster nach.

## Google

google-api-error = Google-API-Fehler ({ $status }): { $body }
upload-no-url = Es wurde keine Upload-URL zurückgegeben
google-client-missing = Die OAuth-Clienteinstellungen wurden nicht gefunden. Legen Sie die JSON-Datei eines in Google Cloud erstellten Clients vom Typ „Desktop-App“ unter { $path } ab (siehe BUILDING.md).
google-client-not-desktop = { $path } ist keine Clientkonfiguration für eine „Desktop-App“
multiple-sheets = Es gibt { $count } Tabellenblätter. { $format } kann nur das erste Blatt, „{ $first }“, enthalten. Um alle Blätter zu behalten, speichern Sie sie als neue .xlsx-Datei im selben Ordner (die Originaldatei bleibt unverändert).
google-sheets-check-failed = Die Anzahl der Tabellenblätter konnte nicht geprüft werden (stellen Sie sicher, dass die Sheets API in Google Cloud aktiviert ist): { $error }

## Microsoft 365

microsoft-lock-check-failed = Es konnte nicht geprüft werden, ob die Datei im Editor geöffnet ist
microsoft-rename-back-failed = Der für die Prüfung geänderte Dateiname konnte nicht wiederhergestellt werden
microsoft-not-converted = Die Datei wurde noch nicht konvertiert, daher gibt es nichts zu speichern. Wechseln Sie im Browser zur Bearbeitung, und wählen Sie bei der Nachfrage die Konvertierung. Wenn Sie die Datei nicht bearbeiten möchten, klicken Sie auf „Verwerfen“.
microsoft-multiple-copies = Die Datei wurde { $count }-mal konvertiert. Nur die zuletzt geänderte Kopie, „{ $name }“, wird gespeichert.
microsoft-graph-error = Microsoft Graph-Fehler ({ $status }): { $body }

## Windows

credential-read-failed = Die Anmeldeinformationen konnten nicht gelesen werden (Win32-Fehler { $error })
credential-too-large = Die Anmeldeinformationen sind zu groß ({ $size } Bytes)
credential-save-failed = Die Anmeldeinformationen konnten nicht gespeichert werden (Win32-Fehler { $error })
credential-delete-failed = Die Anmeldeinformationen konnten nicht gelöscht werden (Win32-Fehler { $error })
credential-read-failed-file = Die gespeicherten Anmeldedaten können nicht gelesen werden
folder-create-failed = { $path } kann nicht erstellt werden
credential-save-failed-file = Die Anmeldedaten können nicht gespeichert werden
credential-delete-failed-file = Die Anmeldedaten können nicht gelöscht werden
credential-encrypt-failed = Die Anmeldedaten können nicht verschlüsselt werden (Win32-Fehler { $error })
credential-decrypt-failed = Die gespeicherten Anmeldedaten können nicht entschlüsselt werden (Win32-Fehler { $error }). Melden Sie sich bitte erneut an.
instance-pipe-failed = Die Pipe kann nicht erstellt werden
instance-connect-failed = Es kann keine Verbindung mit dem laufenden CloudEdit hergestellt werden
instance-forward-failed = Die Kommunikation mit dem laufenden CloudEdit ist fehlgeschlagen
instance-receive-timeout = Zeitüberschreitung beim Empfang der Argumente
registry-failed = Der Registrierungsschlüssel { $key } kann nicht geändert werden (Win32-Fehler { $error })
menu-edit = In der Cloud bearbeiten
menu-edit-with = In der Cloud bearbeiten mit
file-type-legacy = Mit CloudEdit zu bearbeitende Datei
file-type-document = CloudEdit-Dokument
file-type-spreadsheet = CloudEdit-Tabelle
file-type-presentation = CloudEdit-Präsentation
file-type-csv = CloudEdit-CSV-Datei
file-type-tsv = CloudEdit-TSV-Datei
list-item = • { $text }
and-n-more = und { $count } weitere

## Command line

usage =
    Verwendung:
      cloudedit <Datei>... Dateien in einem Browser-Editor bearbeiten und in die Originaldateien zurückschreiben
      cloudedit --provider google|microsoft <Datei>...
                           Mit dem angegebenen Dienst bearbeiten (der Standarddienst bleibt unverändert)
      cloudedit            Dateien fortsetzen, die beim letzten Schließen von CloudEdit bearbeitet wurden
      cloudedit login [google|microsoft]   Anmelden (ohne Angabe: Google)
      cloudedit logout [google|microsoft]  Abmelden (ohne Angabe: Google)
      cloudedit whoami     Angemeldete Konten anzeigen
      cloudedit default [google|microsoft] Standarddienst anzeigen oder ändern
      cloudedit --accounts Einstellungen öffnen (Standarddienst, Anmeldung, Sicherungen, Sprache)
      cloudedit --install    CloudEdit installieren und zum Kontextmenü hinzufügen (auch zum Aktualisieren)
      cloudedit --uninstall  Deinstallieren
      cloudedit --register   Diese EXE-Datei am aktuellen Ort zum Kontextmenü hinzufügen (für die Entwicklung)
      cloudedit --unregister CloudEdit aus dem Kontextmenü entfernen
cli-error = Fehler: { $error }
cli-bad-service = Geben Sie als Dienst google oder microsoft an: { $name }
cli-too-many-args =
    Zu viele Argumente

    { $usage }
cli-whoami-no-args = whoami akzeptiert keine Argumente
cli-provider-missing = Nach --provider fehlt der Name des Dienstes
cli-unknown-option = Unbekannte Option: { $option }
cli-login-allow = Erlauben Sie im Browser den Zugriff auf Ihr { $account }.
cli-browser-failed =
    Der Browser konnte nicht geöffnet werden. Öffnen Sie diese URL:
    { $url }
cli-logged-in = Bei { $service } angemeldet: { $user }
cli-logged-out = Von { $service } abgemeldet.
cli-not-logged-in = Nicht angemeldet (`{ $command }`)
cli-default-service = Standarddienst: { $service }
cli-default-not-chosen = Es wurde noch kein Standarddienst ausgewählt (Sie wählen ihn beim ersten Öffnen einer Datei aus)
cli-default-set = Der Standarddienst ist jetzt { $service }.
store-no-install =
    In der Microsoft Store-Version ist das nicht verfügbar (Installation und Registrierung sind nicht nötig).
    Deinstallieren können Sie unter „Einstellungen → Apps → Installierte Apps“.
runtime-failed = Die asynchrone Laufzeitumgebung kann nicht gestartet werden
env-missing = Die Umgebungsvariable { $name } ist nicht festgelegt

## Install and uninstall

install-ask =
    Möchten Sie CloudEdit installieren?

    CloudEdit wird nur für Sie installiert. Administratorrechte sind nicht erforderlich.
    CloudEdit wird im Kontextmenü unter „Öffnen mit“ hinzugefügt.
install-done =
    CloudEdit wurde installiert: { $path }

    Klicken Sie mit der rechten Maustaste auf eine Datei ({ $extensions }), und wählen Sie unter „Öffnen mit“ den Eintrag „CloudEdit“.

    Um Dateien per Doppelklick zu öffnen, wählen Sie unter „Öffnen mit“ den Eintrag „Andere App auswählen“, dann CloudEdit, und legen Sie fest, dass immer diese App verwendet wird.
legacy-uninstall-ask =
    Eine frühere Version von CloudEdit (nicht die Microsoft Store-Version) ist installiert.

    Wenn beide installiert sind, erscheint CloudEdit unter „Öffnen mit“ und „Installierte Apps“ doppelt. Möchten Sie die frühere Version deinstallieren?
install-dir-failed = Der Installationsordner kann nicht erstellt werden: { $path }
exe-path-unknown = Der Speicherort der laufenden EXE-Datei kann nicht ermittelt werden
install-replace-failed = { $path } kann nicht ersetzt werden. Schließen Sie CloudEdit, und versuchen Sie es erneut.
install-copy-failed = Kopieren nach { $path } nicht möglich
register-done = Zum Kontextmenü hinzugefügt: { $path }
unregister-done = Aus dem Kontextmenü entfernt.
uninstall-running =
    CloudEdit wird gerade ausgeführt.
    Schließen Sie das CloudEdit-Fenster, und starten Sie die Deinstallation erneut.
uninstall-unsaved-ask =
    { $count ->
        [one] Eine Bearbeitung wurde
       *[other] { $count } Bearbeitungen wurden
    } noch nicht in die Originaldateien zurückgeschrieben:
    { $files }

    Nach der Deinstallation können Sie diese Änderungen nicht mehr in die Originaldateien zurückschreiben.

    Trotzdem deinstallieren?
    Wenn Sie abbrechen, werden die Dateien in Bearbeitung angezeigt. Speichern oder verwerfen Sie sie, und starten Sie die Deinstallation erneut.
uninstall-backups-ask =
    Es sind noch Sicherungen der Originaldateien vorhanden ({ $count ->
        [one] 1 Datei
       *[other] { $count } Dateien
    }):
    { $path }

    Sollen die Sicherungen ebenfalls gelöscht werden?
    Wenn Sie sie behalten, können Sie sie später selbst löschen.
uninstall-done = CloudEdit wurde deinstalliert.
uninstall-signout-failed =
    Die Anmeldedaten konnten nicht gelöscht werden: { $error }
    Löschen Sie die CloudEdit-Einträge in der Windows-Anmeldeinformationsverwaltung.
uninstall-backups-kept =
    Die Sicherungen wurden behalten:
    { $path }
uninstall-backups-failed = Die Sicherungen konnten nicht gelöscht werden: { $error }
uninstall-unsaved-kept =
    Die Daten der noch nicht zurückgeschriebenen Bearbeitungen wurden behalten.
    Wenn Sie CloudEdit erneut installieren, können Sie diese Bearbeitungen speichern oder verwerfen.
uninstall-unexpected-dir = Der Installationsordner wird nicht gelöscht, weil er sich nicht am erwarteten Ort befindet: { $path }
uninstall-remove-failed = Das Löschen des Installationsordners kann nicht gestartet werden

## Window

icon-failed = Das Symbol kann nicht geladen werden
window-failed = Das Fenster konnte nicht angezeigt werden: { $error }
settings = Einstellungen
always-on-top = Immer im Vordergrund
hint-open-file = Klicken Sie mit der rechten Maustaste auf die gewünschte Datei, und wählen Sie unter „Öffnen mit“ den Eintrag „CloudEdit“.
default-service = Standarddienst
default-service-hint = Dieser Dienst wird verwendet, wenn Sie beim Öffnen keinen auswählen
accounts = Konten
button-login = Anmelden
button-logout = Abmelden
status-login-browser = Melden Sie sich im Browser an…
logged-in = Angemeldet
logged-out = Nicht angemeldet
account-fetch-failed = Das Konto kann nicht abgerufen werden: { $error }
backups = Sicherungen
backups-hint = Beim Speichern wird die Originaldatei hier aufbewahrt (die neuesten { $count } pro Datei)
button-change = Ändern
button-open = Öffnen
backup-folder = CloudEdit-Sicherungen
documents-folder = Dokumente
documents-unknown = Der Ordner „Dokumente“ wurde nicht gefunden
settings-save-failed = Speichern in { $path } nicht möglich
backup-pick-title = Speicherort für Sicherungen auswählen
backup-left-behind = Frühere Sicherungen bleiben am bisherigen Speicherort ({ $path })
backup-change-failed = Der Speicherort für Sicherungen kann nicht geändert werden: { $error }
folder-open-failed = Der Ordner kann nicht geöffnet werden: { $error }
open-source-licenses = Open-Source-Lizenzen
notices-open-failed = Die Lizenzen können nicht geöffnet werden: { $error }
notice-close-while-editing = Einige Dateien werden noch bearbeitet. Klicken Sie auf „Fertig und speichern“ oder „Verwerfen“. Wenn Sie das Fenster erneut schließen, wird CloudEdit beendet, und Ihre Änderungen bleiben in der Cloud (beim nächsten Start von CloudEdit können Sie fortfahren).

## Editing a file

status-preparing = Wird vorbereitet…
status-uploading = Wird hochgeladen…
status-login = Im Browser beim { $account } anmelden…
status-choose-service = Mit welchem Dienst bearbeiten?
detail-choose-service = Der ausgewählte Dienst wird zum Standard (Sie können ihn später in den Einstellungen ändern)
status-editing = Im Browser geöffnet (Dateiname: erneut öffnen)
hint-close-tab = Wenn Sie fertig sind, prüfen Sie, ob der Editor „Gespeichert“ anzeigt, schließen Sie den Browsertab, und klicken Sie auf „Fertig und speichern“
status-confirm-discard = Änderungen verwerfen? Das Original bleibt unverändert
status-discarding = Wird verworfen…
status-checking = Änderungen werden geprüft…
status-check-before-save = Vor dem Speichern prüfen
status-downloading = Wird heruntergeladen…
status-target-exists = { $name } ist bereits vorhanden
status-original-changed = Das Original wurde inzwischen geändert (oder gelöscht)
detail-save-as = Beim Speichern als neue Datei: { $name }
status-saving = Wird gespeichert…
status-save-failed = Speichern nicht möglich
status-close-tab = Schließen Sie den Browsertab, um zu speichern
detail-close-tab = Prüfen Sie, ob der Editor „Gespeichert“ anzeigt, und schließen Sie dann den Tab. { $service } schreibt Änderungen mit kurzer Verzögerung in die Datei. Die letzten Änderungen können daher erst abgerufen werden, wenn der Tab geschlossen ist.
detail-locked = Die temporäre Datei in der Cloud ist im Editor geöffnet und kann noch nicht gelöscht werden. Sie wird gelöscht, sobald Sie den Browsertab schließen.
status-saved = Gespeichert (Original wurde gesichert)
status-saved-as = Als neue Datei gespeichert: { $name }
status-unchanged = Es gab keine Änderungen
status-discarded = Verworfen
status-open-failed = Öffnen nicht möglich
notice-resumed = Diese Datei wurde beim letzten Schließen von CloudEdit bearbeitet. Speichern oder verwerfen Sie sie.
cleanup-deferred = Die temporäre Datei in der Cloud wird beim nächsten Start von CloudEdit gelöscht
cleanup-failed = Die temporäre Datei in der Cloud konnte nicht gelöscht werden. Löschen Sie sie bei Bedarf selbst: { $error }
cleanup-defer-failed = { $error } (auch das Löschen beim nächsten Start konnte nicht geplant werden: { $reason })
session-no-remote = Die Informationen zur Datei in der Cloud fehlen
unsupported-format = Dieses Format wird nicht unterstützt: .{ $ext } (unterstützte Formate: { $supported })
button-close = Schließen
button-discard = Verwerfen
button-save = Fertig und speichern
button-back = Zurück
button-confirm-discard = Verwerfen
button-back-to-editor = Zum Editor
button-save-anyway = Trotzdem speichern
button-save-as-xlsx = Alle Blätter als .xlsx speichern
button-save-first-sheet = Erstes Blatt als { $format } speichern
button-cancel = Abbrechen
button-save-as = Als neue Datei
button-overwrite = Ersetzen
button-retry = Wiederholen
button-delete-next-time = Beim nächsten Start löschen
button-open-with = Mit { $service } öffnen

## Microsoft Store package (AppxManifest.xml). Keep these on one line.

msix-description = Lokale Dateien im Editor von Google oder Microsoft 365 bearbeiten und in die Originaldateien zurückschreiben
msix-short-description = Lokale Dateien in einem Cloud-Editor bearbeiten
msix-verb-google = Mit Google bearbeiten
msix-verb-microsoft = Mit Microsoft 365 bearbeiten

## Display language (Settings)

language = Sprache (Language)
language-system = Windows-Einstellung ({ $language })
language-change-failed = Die Spracheinstellung konnte nicht gespeichert werden: { $error }
