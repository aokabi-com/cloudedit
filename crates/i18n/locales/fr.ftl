# Textes français de CloudEdit. Mêmes clés et variables que en.ftl (les codes d'erreur ne figurent que dans en.ftl).

## Common

error-code = Code d’erreur : { $code }
quoted = « { $text } »
list-separator = { ", " }
list-and-more = { $list }, etc.

## Files

file-not-found = Fichier introuvable : { $path }
file-read-failed = Impossible de lire { $path }

## Edit records (sessions)

session-dir-failed = Impossible de créer le dossier des données de modification : { $path }
session-save-failed = Impossible d’enregistrer les données de modification
session-remove-failed = Impossible de supprimer les données de modification

## Saving and backups

backup-dir-failed = Impossible de créer le dossier de sauvegarde : { $path }
backup-copy-failed = Impossible de sauvegarder { $path } vers { $backup }
backup-remove-failed = Impossible de supprimer { $path }
writeback-temp-failed = Impossible d’écrire le fichier temporaire : { $path }
writeback-save-failed = Impossible d’enregistrer { $path }
writeback-replace-failed = Impossible de remplacer { $path } (vérifiez qu’il n’est pas ouvert dans Excel ou une autre application)

## Formats

format-xlsx = Classeur Excel
format-xlsm = Classeur Excel (prenant en charge les macros)
format-xls = Classeur Excel 97-2003
format-docx = Document Word
format-doc = Document Word 97-2003
format-pptx = Présentation PowerPoint
format-ppt = Présentation PowerPoint 97-2003
format-odt = Texte OpenDocument
format-ods = Feuille de calcul OpenDocument
format-odp = Présentation OpenDocument

opendocument-converted = Les fichiers de type « { $format } » sont convertis au format Google pour être modifiés ; la mise en forme et la mise en page peuvent donc changer à l’enregistrement.
opendocument-limited = Certaines fonctionnalités des fichiers de type « { $format } » ne sont pas modifiables dans Microsoft 365 ; la mise en forme et la mise en page peuvent changer à l’enregistrement.
opendocument-format-mismatch = L’enregistrement dans le fichier d’origine a été interrompu, car le fichier téléchargé n’est plus au format « { $format } » (le fichier d’origine n’a pas été modifié).
office-saved-as-new = Google n’enregistre pas au format « { $format } » ; vos modifications seront donc enregistrées dans un nouveau fichier .{ $ext } du même dossier (le fichier d’origine reste tel quel).
office-convert-to-edit = Microsoft 365 ne peut pas modifier directement cet ancien format. Dans le navigateur, passez en mode édition et choisissez de convertir le fichier lorsque cela vous est proposé. Vos modifications seront enregistrées dans un nouveau fichier .{ $ext } du même dossier (le fichier d’origine reste tel quel).
office-macros-warning = Les macros ne peuvent pas s’exécuter dans le navigateur. Si elles ont disparu au moment de l’enregistrement, CloudEdit ne remplacera pas le fichier d’origine.
office-not-new-format = L’enregistrement a été interrompu, car le fichier téléchargé n’est pas au nouveau format attendu (le fichier d’origine n’a pas été modifié).
office-format-mismatch = L’enregistrement dans le fichier d’origine a été interrompu, car le format du fichier téléchargé diffère de celui d’origine ({ $format }). Le fichier d’origine n’a pas été modifié.
office-macros-lost = L’enregistrement dans le fichier d’origine a été interrompu, car les macros ont disparu du fichier téléchargé (le fichier d’origine n’a pas été modifié).

## CSV and TSV

csv-meta-missing = L’information de format « { $key } » est manquante
csv-meta-encoding = L’encodage mémorisé est inconnu
csv-export-not-utf8 = Le fichier { $format } exporté n’est pas en UTF-8
csv-contains-nul = Impossible de détecter l’encodage (il s’agit peut-être d’UTF-16 sans BOM). Enregistrez le fichier en UTF-16 avec BOM ou en UTF-8, puis réessayez.
csv-bom-mismatch = Le fichier commence par un BOM { $encoding }, mais son contenu n’est pas lisible en { $encoding }
csv-detect-failed = Impossible de détecter l’encodage (le fichier n’est pas lisible en { $encoding })
csv-unencodable = { $chars } : impossible d’enregistrer ces caractères dans l’encodage d’origine ({ $encoding }). Remplacez-les dans l’éditeur.
csv-to-workbook-failed = Impossible de convertir le fichier au format Excel (il est peut-être trop volumineux ou contient des valeurs qu’Excel ne peut pas gérer)
csv-from-workbook-failed = Impossible de lire le fichier Excel modifié (le fichier d’origine n’a pas été modifié)
csv-warning-examples = { $message } (p. ex. { $examples })
csv-warning-leading-zero = Certaines valeurs risquent de perdre leurs zéros initiaux
csv-warning-long-number = Les nombres de 16 chiffres ou plus risquent de perdre leurs derniers chiffres
csv-warning-date = Certaines valeurs risquent d’être converties en dates ou en heures et affichées différemment
csv-warning-currency = Le format de certains montants risque de changer
csv-warning-written-back = À l’enregistrement, ces valeurs converties sont écrites telles quelles dans le fichier.

## Clouds

account-google = compte Google
account-microsoft = compte Microsoft
cloud-file-locked = Suppression impossible, car le fichier est ouvert dans l’éditeur
cloud-unsupported-format = { $service } ne peut pas modifier les fichiers de type « { $format } »
upload-failed = Échec de l’envoi
download-failed = Échec du téléchargement

## Sign-in

login-timeout = Le délai de connexion a expiré
login-no-refresh-token = La connexion n’a pas renvoyé de jeton d’actualisation
not-logged-in = Vous n’êtes pas connecté à { $service }
token-refresh-failed = Impossible de renouveler votre connexion à { $service }. Veuillez vous reconnecter.
auth-server-error = Erreur du serveur de connexion de { $service } ({ $status }) : { $body }
token-broken = Les informations de connexion enregistrées sont endommagées
login-state-mismatch = L’état de la connexion ne correspond pas (redirection peut-être non valide)
login-denied = L’accès n’a pas été accordé : { $error }
login-no-code = La connexion n’a pas renvoyé de code d’autorisation
random-failed = Impossible de générer un nombre aléatoire : { $error }
login-page-done = Vous êtes connecté. Fermez cet onglet et revenez à CloudEdit.
login-page-failed = Échec de la connexion. Consultez la fenêtre de CloudEdit.

## Google

google-api-error = Erreur de l’API Google ({ $status }) : { $body }
upload-no-url = Aucune URL d’envoi n’a été renvoyée
google-client-missing = Paramètres du client OAuth introuvables. Placez le fichier JSON d’un client « Application de bureau » créé dans Google Cloud à l’emplacement { $path } (voir BUILDING.md).
google-client-not-desktop = { $path } n’est pas la configuration d’un client « Application de bureau »
multiple-sheets = Il y a { $count } feuilles. Le format { $format } ne peut contenir que la première, « { $first } ». Pour conserver toutes les feuilles, enregistrez-les dans un nouveau fichier .xlsx dans le même dossier (le fichier d’origine reste inchangé).
google-sheets-check-failed = Impossible de vérifier le nombre de feuilles (assurez-vous que l’API Sheets est activée dans Google Cloud) : { $error }

## Microsoft 365

microsoft-lock-check-failed = Impossible de vérifier si le fichier est ouvert dans l’éditeur
microsoft-not-converted = Le fichier n’a pas encore été converti ; il n’y a donc rien à enregistrer. Dans le navigateur, passez en mode édition et choisissez de convertir le fichier lorsque cela vous est proposé. Si vous ne souhaitez pas le modifier, cliquez sur « Abandonner ».
microsoft-multiple-copies = Le fichier a été converti { $count } fois. Seule la copie modifiée en dernier, « { $name } », est enregistrée.
microsoft-graph-error = Erreur Microsoft Graph ({ $status }) : { $body }

## Windows

credential-read-failed = Impossible de lire les informations d’identification (erreur Win32 { $error })
credential-too-large = Les informations d’identification sont trop volumineuses ({ $size } octets)
credential-save-failed = Impossible d’enregistrer les informations d’identification (erreur Win32 { $error })
credential-delete-failed = Impossible de supprimer les informations d’identification (erreur Win32 { $error })
credential-read-failed-file = Impossible de lire les informations de connexion enregistrées
folder-create-failed = Impossible de créer { $path }
credential-save-failed-file = Impossible d’enregistrer les informations de connexion
credential-delete-failed-file = Impossible de supprimer les informations de connexion
credential-encrypt-failed = Impossible de chiffrer les informations de connexion (erreur Win32 { $error })
credential-decrypt-failed = Impossible de déchiffrer les informations de connexion enregistrées (erreur Win32 { $error }). Veuillez vous reconnecter.
instance-pipe-failed = Impossible de créer le canal de communication
instance-connect-failed = Impossible de se connecter à l’instance de CloudEdit en cours d’exécution
instance-forward-failed = Impossible de communiquer avec l’instance de CloudEdit en cours d’exécution
instance-receive-timeout = Le délai de réception des arguments a expiré
registry-failed = Impossible de modifier la clé de Registre { $key } (erreur Win32 { $error })
menu-edit = Modifier dans le cloud
menu-edit-with = Modifier dans le cloud avec
file-type-legacy = Fichier à modifier avec CloudEdit
file-type-document = Document CloudEdit
file-type-spreadsheet = Feuille de calcul CloudEdit
file-type-presentation = Présentation CloudEdit
file-type-csv = Fichier CSV CloudEdit
file-type-tsv = Fichier TSV CloudEdit
list-item = • { $text }
and-n-more = et { $count } de plus

## Command line

usage =
    Utilisation :
      cloudedit <fichier>... Modifier des fichiers dans un éditeur du navigateur, puis mettre à jour les fichiers d’origine
      cloudedit --provider google|microsoft <fichier>...
                           Modifier avec le service indiqué (sans changer le service par défaut)
      cloudedit            Reprendre les fichiers en cours de modification à la dernière fermeture de CloudEdit
      cloudedit login [google|microsoft]   Se connecter (Google si omis)
      cloudedit logout [google|microsoft]  Se déconnecter (Google si omis)
      cloudedit whoami     Afficher les comptes connectés
      cloudedit default [google|microsoft] Afficher ou changer le service par défaut
      cloudedit --accounts Ouvrir les paramètres (service par défaut, connexion, sauvegardes, langue)
      cloudedit --install    Installer CloudEdit et l’ajouter au menu contextuel (aussi pour mettre à jour)
      cloudedit --uninstall  Désinstaller
      cloudedit --register   Ajouter cet exe au menu contextuel à son emplacement actuel (pour le développement)
      cloudedit --unregister Retirer CloudEdit du menu contextuel
cli-error = Erreur : { $error }
cli-bad-service = Indiquez google ou microsoft comme service : { $name }
cli-too-many-args =
    Trop d’arguments

    { $usage }
cli-whoami-no-args = whoami n’accepte aucun argument
cli-provider-missing = Il manque le nom du service après --provider
cli-unknown-option = Option inconnue : { $option }
cli-login-allow = Autorisez l’accès à votre { $account } dans le navigateur.
cli-browser-failed =
    Impossible d’ouvrir le navigateur. Ouvrez cette URL :
    { $url }
cli-logged-in = Connecté à { $service } : { $user }
cli-logged-out = Déconnecté de { $service }.
cli-not-logged-in = Non connecté (`{ $command }`)
cli-default-service = Service par défaut : { $service }
cli-default-not-chosen = Aucun service par défaut n’a encore été choisi (vous le choisirez à la première ouverture d’un fichier)
cli-default-set = Le service par défaut est maintenant { $service }.
store-no-install =
    Cette option n’est pas disponible dans la version du Microsoft Store (l’installation et l’ajout au menu ne sont pas nécessaires).
    Pour désinstaller, accédez à Paramètres → Applications → Applications installées.
runtime-failed = Impossible de démarrer l’environnement d’exécution asynchrone
env-missing = La variable d’environnement { $name } n’est pas définie

## Install and uninstall

install-ask =
    Voulez-vous installer CloudEdit ?

    L’installation ne concerne que votre compte et ne nécessite pas de droits d’administrateur.
    CloudEdit sera ajouté à « Ouvrir avec » dans le menu contextuel.
install-done =
    CloudEdit est installé : { $path }

    Cliquez avec le bouton droit sur un fichier ({ $extensions }), puis choisissez « CloudEdit » sous « Ouvrir avec ».

    Pour ouvrir les fichiers par un double-clic, choisissez « Choisir une autre application » sous « Ouvrir avec », sélectionnez CloudEdit et indiquez de toujours utiliser cette application.
legacy-uninstall-ask =
    Une version antérieure de CloudEdit (autre que celle du Microsoft Store) est installée.

    Si les deux sont installées, CloudEdit apparaît deux fois dans « Ouvrir avec » et « Applications installées ». Voulez-vous désinstaller la version antérieure ?
install-dir-failed = Impossible de créer le dossier d’installation : { $path }
exe-path-unknown = Impossible de déterminer l’emplacement de l’exe en cours d’exécution
install-replace-failed = Impossible de remplacer { $path }. Fermez CloudEdit et réessayez.
install-copy-failed = Impossible de copier vers { $path }
register-done = Ajouté au menu contextuel : { $path }
unregister-done = Retiré du menu contextuel.
uninstall-running =
    CloudEdit est en cours d’exécution.
    Fermez la fenêtre de CloudEdit, puis relancez la désinstallation.
uninstall-unsaved-ask =
    { $count ->
        [one] Une modification n’a pas encore été enregistrée
       *[other] { $count } modifications n’ont pas encore été enregistrées
    } dans les fichiers d’origine :
    { $files }

    Si vous désinstallez CloudEdit, vous ne pourrez plus enregistrer ces modifications dans les fichiers d’origine.

    Désinstaller quand même ?
    Si vous annulez, les fichiers en cours de modification s’affichent. Enregistrez-les ou abandonnez les modifications, puis relancez la désinstallation.
uninstall-backups-ask =
    Il reste des sauvegardes des fichiers d’origine ({ $count ->
        [one] 1 fichier
       *[other] { $count } fichiers
    }) :
    { $path }

    Supprimer aussi les sauvegardes ?
    Si vous les conservez, vous pourrez les supprimer vous-même quand vous n’en aurez plus besoin.
uninstall-done = CloudEdit a été désinstallé.
uninstall-signout-failed =
    Impossible de supprimer les informations de connexion : { $error }
    Supprimez les entrées CloudEdit dans le Gestionnaire d’identification de Windows.
uninstall-backups-kept =
    Les sauvegardes ont été conservées :
    { $path }
uninstall-backups-failed = Impossible de supprimer les sauvegardes : { $error }
uninstall-unsaved-kept =
    Les données des modifications non enregistrées dans les fichiers d’origine ont été conservées.
    Si vous réinstallez CloudEdit, vous pourrez les enregistrer ou les abandonner.
uninstall-unexpected-dir = Le dossier d’installation n’est pas supprimé, car il ne se trouve pas à l’emplacement prévu : { $path }
uninstall-remove-failed = Impossible de lancer la suppression du dossier d’installation

## Window

icon-failed = Impossible de charger l’icône
window-failed = Impossible d’afficher la fenêtre : { $error }
settings = Paramètres
always-on-top = Toujours au premier plan
hint-open-file = Cliquez avec le bouton droit sur le fichier à modifier, puis choisissez « CloudEdit » sous « Ouvrir avec ».
default-service = Service par défaut
default-service-hint = Service utilisé quand vous ouvrez un fichier sans en choisir un
accounts = Comptes
button-login = Se connecter
button-logout = Se déconnecter
status-login-browser = Connectez-vous dans le navigateur…
logged-in = Connecté
logged-out = Non connecté
account-fetch-failed = Impossible d’obtenir le compte : { $error }
backups = Sauvegardes
backups-hint = À l’enregistrement, le fichier d’origine est conservé ici (les { $count } plus récents par fichier)
button-change = Modifier
button-open = Ouvrir
backup-folder = Sauvegardes CloudEdit
documents-folder = Documents
documents-unknown = Dossier Documents introuvable
settings-save-failed = Impossible d’enregistrer dans { $path }
backup-pick-title = Choisir l’emplacement des sauvegardes
backup-left-behind = Les sauvegardes précédentes restent à l’ancien emplacement ({ $path })
backup-change-failed = Impossible de changer l’emplacement des sauvegardes : { $error }
folder-open-failed = Impossible d’ouvrir le dossier : { $error }
open-source-licenses = Licences open source
notices-open-failed = Impossible d’ouvrir les licences : { $error }
notice-close-while-editing = Des fichiers sont encore en cours de modification. Cliquez sur « Terminer et enregistrer » ou « Abandonner ». Si vous fermez à nouveau, CloudEdit se ferme et laisse vos modifications dans le cloud (vous pourrez les reprendre au prochain démarrage de CloudEdit).

## Editing a file

status-preparing = Préparation…
status-uploading = Envoi…
status-login = Connectez-vous à votre { $account }…
status-choose-service = Avec quel service voulez-vous modifier ?
detail-choose-service = Le service choisi devient le service par défaut (modifiable plus tard dans les paramètres)
status-editing = Ouvert dans le navigateur (nom : rouvrir)
hint-close-tab = Quand vous avez terminé, vérifiez que l’éditeur affiche « Enregistré », puis fermez l’onglet du navigateur. CloudEdit vérifie alors s’il y a des modifications
status-confirm-discard = Abandonner ? Le fichier d’origine restera inchangé
status-discarding = Abandon…
status-checking = Recherche de modifications…
status-check-before-save = À vérifier avant l’enregistrement
status-downloading = Téléchargement…
status-target-exists = { $name } existe déjà
status-original-changed = Le fichier d’origine a été modifié (ou supprimé)
detail-save-as = En cas d’enregistrement dans un nouveau fichier : { $name }
status-saving = Enregistrement…
status-save-failed = Échec de l’enregistrement
status-close-tab = Fermez l’onglet du navigateur pour enregistrer
detail-close-tab = Vérifiez que l’éditeur affiche « Enregistré », puis fermez l’onglet. { $service } écrit les modifications dans le fichier avec un léger décalage ; les dernières modifications ne peuvent donc être récupérées qu’une fois l’onglet fermé.
detail-locked = Le fichier temporaire dans le cloud est ouvert dans l’éditeur et ne peut pas encore être supprimé. Il le sera quand vous fermerez l’onglet du navigateur.
status-saved = Enregistré (fichier d’origine sauvegardé)
status-saved-as = Nouveau fichier enregistré : { $name }
status-unchanged = Aucune modification
status-discarded = Modifications abandonnées
status-open-failed = Échec de l’ouverture
notice-resumed = Ce fichier était en cours de modification à la dernière fermeture de CloudEdit. Enregistrez-le ou abandonnez les modifications.
notice-tab-closed = L’onglet du navigateur a été fermé. Enregistrez ou abandonnez les modifications.
cleanup-deferred = Le fichier temporaire dans le cloud sera supprimé au prochain démarrage de CloudEdit
cleanup-failed = Impossible de supprimer le fichier temporaire dans le cloud. Supprimez-le vous-même si nécessaire : { $error }
cleanup-defer-failed = { $error } (impossible également de programmer sa suppression au prochain démarrage : { $reason })
session-no-remote = Les informations sur le fichier dans le cloud sont manquantes
unsupported-format = Ce format n’est pas pris en charge : .{ $ext } (formats pris en charge : { $supported })
button-close = Fermer
button-discard = Abandonner
button-save = Terminer et enregistrer
button-back = Retour
button-confirm-discard = Abandonner
button-back-to-editor = Revenir à l’éditeur
button-save-anyway = Enregistrer quand même
button-save-as-xlsx = Enregistrer toutes les feuilles en .xlsx
button-save-first-sheet = Enregistrer la 1re feuille en { $format }
button-cancel = Annuler
button-save-as = Nouveau fichier
button-overwrite = Remplacer
button-retry = Réessayer
button-delete-next-time = Supprimer au prochain démarrage
button-open-with = Ouvrir avec { $service }

## Microsoft Store package (AppxManifest.xml). Keep these on one line.

msix-description = Modifiez des fichiers locaux dans l’éditeur de Google ou de Microsoft 365, puis enregistrez les modifications dans les fichiers d’origine
msix-short-description = Modifiez des fichiers locaux dans un éditeur cloud
msix-verb-google = Modifier avec Google
msix-verb-microsoft = Modifier avec Microsoft 365

## Display language (Settings)

language = Langue (Language)
language-system = Paramètre de Windows ({ $language })
language-change-failed = Impossible d’enregistrer le paramètre de langue : { $error }
