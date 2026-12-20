# Textos en español de CloudEdit. Mismas claves y variables que en en.ftl (los códigos de error solo están en en.ftl).

## Common

error-code = Código de error: { $code }
quoted = “{ $text }”
list-separator = { ", " }
list-and-more = { $list }, etc.

## Files

file-not-found = No se encontró el archivo: { $path }
file-read-failed = No se puede leer { $path }

## Edit records (sessions)

session-dir-failed = No se puede crear la carpeta de los datos de edición: { $path }
session-save-failed = No se pueden guardar los datos de edición
session-remove-failed = No se pueden eliminar los datos de edición

## Saving and backups

backup-dir-failed = No se puede crear la carpeta de copias de seguridad: { $path }
backup-copy-failed = No se puede hacer una copia de seguridad de { $path } en { $backup }
backup-remove-failed = No se puede eliminar { $path }
writeback-temp-failed = No se puede escribir el archivo temporal: { $path }
writeback-save-failed = No se puede guardar { $path }
writeback-replace-failed = No se puede reemplazar { $path } (comprueba que no esté abierto en Excel u otra aplicación)

## Formats

format-xlsx = Libro de Excel
format-xlsm = Libro de Excel habilitado para macros
format-xls = Libro de Excel 97-2003
format-docx = Documento de Word
format-doc = Documento de Word 97-2003
format-pptx = Presentación de PowerPoint
format-ppt = Presentación de PowerPoint 97-2003
format-odt = Texto de OpenDocument
format-ods = Hoja de cálculo de OpenDocument
format-odp = Presentación de OpenDocument

opendocument-converted = Los archivos de tipo “{ $format }” se convierten al formato de Google para editarlos, por lo que el formato y el diseño pueden cambiar al guardar.
opendocument-limited = Algunas características de los archivos de tipo “{ $format }” no se pueden editar en Microsoft 365, y el formato y el diseño pueden cambiar al guardar.
opendocument-format-mismatch = No se guardó en el archivo original porque el archivo descargado ya no tiene el formato “{ $format }” (el archivo original no se modificó).
office-saved-as-new = Google no guarda en el formato “{ $format }”, así que los cambios se guardarán como un archivo .{ $ext } nuevo en la misma carpeta (el archivo original se queda como está).
office-convert-to-edit = Microsoft 365 no puede editar directamente este formato antiguo. En el navegador, cambia al modo de edición y elige convertir el archivo cuando se te pregunte. Los cambios se guardarán como un archivo .{ $ext } nuevo en la misma carpeta (el archivo original se queda como está).
office-macros-warning = Las macros no se pueden ejecutar en el navegador. Si al guardar las macros han desaparecido, CloudEdit no modificará el archivo original.
office-not-new-format = No se guardó porque el archivo descargado no tiene el formato nuevo esperado (el archivo original no se modificó).
office-format-mismatch = No se guardó en el archivo original porque el archivo descargado tiene un formato distinto del original ({ $format }). El archivo original no se modificó.
office-macros-lost = No se guardó en el archivo original porque las macros han desaparecido del archivo descargado (el archivo original no se modificó).

## CSV and TSV

csv-meta-missing = Falta la información de formato “{ $key }”
csv-meta-encoding = La codificación registrada es desconocida
csv-export-not-utf8 = El archivo { $format } exportado no está en UTF-8
csv-contains-nul = No se pudo detectar la codificación (puede que sea UTF-16 sin BOM). Guarda el archivo como UTF-16 con BOM o como UTF-8 e inténtalo de nuevo.
csv-bom-mismatch = El archivo empieza con un BOM de { $encoding }, pero su contenido no se puede leer como { $encoding }
csv-detect-failed = No se pudo detectar la codificación (el archivo no se puede leer como { $encoding })
csv-unencodable = { $chars }: estos caracteres no se pueden guardar en la codificación original ({ $encoding }). Reemplázalos en el editor.
csv-to-workbook-failed = No se pudo convertir el archivo al formato de Excel (puede que sea demasiado grande o que contenga valores que Excel no admite)
csv-from-workbook-failed = No se pudo leer el archivo de Excel editado (el archivo original no se modificó)
csv-warning-examples = { $message } (p. ej., { $examples })
csv-warning-leading-zero = Es posible que algunos valores pierdan los ceros iniciales
csv-warning-long-number = Es posible que los números de 16 dígitos o más pierdan los últimos dígitos
csv-warning-date = Es posible que algunos valores se conviertan en fechas u horas y se muestren de otra forma
csv-warning-currency = Es posible que cambie el formato de algunos importes
csv-warning-written-back = Al guardar, estos valores convertidos se escriben tal cual en el archivo.

## Clouds

account-google = cuenta de Google
account-microsoft = cuenta de Microsoft
cloud-file-locked = No se puede eliminar porque está abierto en el editor
cloud-unsupported-format = { $service } no puede editar archivos de tipo “{ $format }”
upload-failed = Error al subir el archivo
download-failed = Error al descargar el archivo

## Sign-in

login-timeout = Se agotó el tiempo para iniciar sesión
login-no-refresh-token = El inicio de sesión no devolvió un token de actualización
not-logged-in = No has iniciado sesión en { $service }
token-refresh-failed = No se pudo renovar tu sesión de { $service }. Vuelve a iniciar sesión.
auth-server-error = Error del servidor de inicio de sesión de { $service } ({ $status }): { $body }
token-broken = La información de inicio de sesión guardada está dañada
login-state-mismatch = El estado del inicio de sesión no coincide (puede que la redirección no sea válida)
login-denied = No se concedió el acceso: { $error }
login-no-code = El inicio de sesión no devolvió un código de autorización
random-failed = No se pudo generar un número aleatorio: { $error }
login-page-done = Has iniciado sesión. Cierra esta pestaña y vuelve a CloudEdit.
login-page-failed = No se pudo iniciar sesión. Consulta la ventana de CloudEdit.

## Google

google-api-error = Error de la API de Google ({ $status }): { $body }
upload-no-url = No se devolvió ninguna URL de subida
google-client-missing = No se encontró la configuración del cliente de OAuth. Coloca el JSON de un cliente de tipo “Aplicación de escritorio” creado en Google Cloud en { $path } (consulta BUILDING.md).
google-client-not-desktop = { $path } no es la configuración de un cliente de tipo “Aplicación de escritorio”
multiple-sheets = Hay { $count } hojas. { $format } solo puede contener la primera, “{ $first }”. Para conservar todas las hojas, guárdelas como un nuevo archivo .xlsx en la misma carpeta (el archivo original no se modifica).
google-sheets-check-failed = No se pudo comprobar el número de hojas (asegúrate de que la API de Sheets esté habilitada en Google Cloud): { $error }

## Microsoft 365

microsoft-lock-check-failed = No se pudo comprobar si el archivo está abierto en el editor
microsoft-rename-back-failed = No se pudo restaurar el nombre del archivo que se cambió para la comprobación
microsoft-not-converted = El archivo aún no se ha convertido, así que no hay nada que guardar. En el navegador, cambia al modo de edición y elige convertir el archivo cuando se te pregunte. Si no necesitas editarlo, haz clic en “Descartar”.
microsoft-multiple-copies = El archivo se ha convertido { $count } veces. Solo se guarda la copia modificada más recientemente, “{ $name }”.
microsoft-graph-error = Error de Microsoft Graph ({ $status }): { $body }

## Windows

credential-read-failed = No se pudo leer la credencial (error de Win32 { $error })
credential-too-large = La credencial es demasiado grande ({ $size } bytes)
credential-save-failed = No se pudo guardar la credencial (error de Win32 { $error })
credential-delete-failed = No se pudo eliminar la credencial (error de Win32 { $error })
credential-read-failed-file = No se puede leer la información de inicio de sesión guardada
folder-create-failed = No se puede crear { $path }
credential-save-failed-file = No se puede guardar la información de inicio de sesión
credential-delete-failed-file = No se puede eliminar la información de inicio de sesión
credential-encrypt-failed = No se puede cifrar la información de inicio de sesión (error de Win32 { $error })
credential-decrypt-failed = No se puede descifrar la información de inicio de sesión guardada (error de Win32 { $error }). Vuelve a iniciar sesión.
instance-pipe-failed = No se puede crear la canalización
instance-connect-failed = No se puede conectar con el CloudEdit que está en ejecución
instance-forward-failed = No se pudo establecer comunicación con el CloudEdit que está en ejecución
instance-receive-timeout = Se agotó el tiempo para recibir los argumentos
registry-failed = No se puede cambiar la clave del Registro { $key } (error de Win32 { $error })
menu-edit = Editar en la nube
menu-edit-with = Editar en la nube con
file-type-legacy = Archivo para editar con CloudEdit
file-type-document = Documento de CloudEdit
file-type-spreadsheet = Hoja de cálculo de CloudEdit
file-type-presentation = Presentación de CloudEdit
file-type-csv = Archivo CSV de CloudEdit
file-type-tsv = Archivo TSV de CloudEdit
list-item = • { $text }
and-n-more = y { $count } más

## Command line

usage =
    Uso:
      cloudedit <archivo>... Editar archivos en un editor del navegador y guardar los cambios en los archivos originales
      cloudedit --provider google|microsoft <archivo>...
                           Editar con el servicio indicado (no cambia el servicio predeterminado)
      cloudedit            Reanudar los archivos que se estaban editando al cerrar CloudEdit por última vez
      cloudedit login [google|microsoft]   Iniciar sesión (Google si se omite)
      cloudedit logout [google|microsoft]  Cerrar sesión (Google si se omite)
      cloudedit whoami     Mostrar las cuentas con sesión iniciada
      cloudedit default [google|microsoft] Mostrar o cambiar el servicio predeterminado
      cloudedit --accounts Abrir la configuración (servicio predeterminado, sesiones, copias de seguridad, idioma)
      cloudedit --install    Instalar CloudEdit y agregarlo al menú contextual (también para actualizar)
      cloudedit --uninstall  Desinstalar
      cloudedit --register   Agregar este exe al menú contextual en su ubicación actual (para desarrollo)
      cloudedit --unregister Quitar CloudEdit del menú contextual
cli-error = Error: { $error }
cli-bad-service = Indica google o microsoft como servicio: { $name }
cli-too-many-args =
    Demasiados argumentos

    { $usage }
cli-whoami-no-args = whoami no admite argumentos
cli-provider-missing = Falta el nombre del servicio después de --provider
cli-unknown-option = Opción desconocida: { $option }
cli-login-allow = Permite el acceso a tu { $account } en el navegador.
cli-browser-failed =
    No se pudo abrir el navegador. Abre esta URL:
    { $url }
cli-logged-in = Sesión iniciada en { $service }: { $user }
cli-logged-out = Se cerró la sesión de { $service }.
cli-not-logged-in = Sesión no iniciada (`{ $command }`)
cli-default-service = Servicio predeterminado: { $service }
cli-default-not-chosen = Todavía no se ha elegido un servicio predeterminado (lo eliges la primera vez que abres un archivo)
cli-default-set = El servicio predeterminado ahora es { $service }.
store-no-install =
    Esta opción no está disponible en la versión de Microsoft Store (no hace falta instalar ni registrar nada).
    Para desinstalar, ve a Configuración → Aplicaciones → Aplicaciones instaladas.
runtime-failed = No se puede iniciar el entorno de ejecución asincrónico
env-missing = La variable de entorno { $name } no está definida

## Install and uninstall

install-ask =
    ¿Quieres instalar CloudEdit?

    Se instala solo para ti y no necesita permisos de administrador.
    CloudEdit se agrega a “Abrir con” en el menú contextual.
install-done =
    CloudEdit se ha instalado: { $path }

    Haz clic con el botón derecho en un archivo ({ $extensions }) y elige “CloudEdit” en “Abrir con”.

    Para abrir archivos con un doble clic, elige “Elegir otra aplicación” en “Abrir con”, selecciona CloudEdit e indica que se use siempre esta aplicación.
legacy-uninstall-ask =
    Hay instalada una versión anterior de CloudEdit (que no es la de Microsoft Store).

    Con las dos instaladas, CloudEdit aparece dos veces en “Abrir con” y en “Aplicaciones instaladas”. ¿Quieres desinstalar la versión anterior?
install-dir-failed = No se puede crear la carpeta de instalación: { $path }
exe-path-unknown = No se puede determinar dónde está el exe en ejecución
install-replace-failed = No se puede reemplazar { $path }. Cierra CloudEdit e inténtalo de nuevo.
install-copy-failed = No se puede copiar en { $path }
register-done = Se agregó al menú contextual: { $path }
unregister-done = Se quitó del menú contextual.
uninstall-running =
    CloudEdit está en ejecución.
    Cierra la ventana de CloudEdit y vuelve a desinstalarlo.
uninstall-unsaved-ask =
    { $count ->
        [one] Hay una edición que todavía no se ha guardado
       *[other] Hay { $count } ediciones que todavía no se han guardado
    } en los archivos originales:
    { $files }

    Si desinstalas CloudEdit, ya no podrás guardar estos cambios en los archivos originales.

    ¿Desinstalar de todos modos?
    Si cancelas, se muestran los archivos que se están editando. Guárdalos o descarta los cambios y vuelve a desinstalar.
uninstall-backups-ask =
    Quedan copias de seguridad de los archivos originales ({ $count ->
        [one] 1 archivo
       *[other] { $count } archivos
    }):
    { $path }

    ¿Eliminar también las copias de seguridad?
    Si las conservas, puedes eliminarlas cuando ya no las necesites.
uninstall-done = CloudEdit se ha desinstalado.
uninstall-signout-failed =
    No se pudo eliminar la información de inicio de sesión: { $error }
    Elimina las entradas de CloudEdit en el Administrador de credenciales de Windows.
uninstall-backups-kept =
    Las copias de seguridad se han conservado:
    { $path }
uninstall-backups-failed = No se pudieron eliminar las copias de seguridad: { $error }
uninstall-unsaved-kept =
    Se han conservado los datos de las ediciones que no se guardaron en los archivos originales.
    Si vuelves a instalar CloudEdit, podrás guardarlas o descartarlas.
uninstall-unexpected-dir = No se elimina la carpeta de instalación porque no está en la ubicación esperada: { $path }
uninstall-remove-failed = No se puede iniciar la eliminación de la carpeta de instalación

## Window

icon-failed = No se puede cargar el icono
window-failed = No se pudo mostrar la ventana: { $error }
settings = Configuración
always-on-top = Siempre visible
hint-open-file = Haz clic con el botón derecho en el archivo que quieras editar y elige “CloudEdit” en “Abrir con”.
default-service = Servicio predeterminado
default-service-hint = El servicio que se usa al abrir un archivo sin elegir uno
accounts = Cuentas
button-login = Iniciar sesión
button-logout = Cerrar sesión
status-login-browser = Inicia sesión en el navegador…
logged-in = Sesión iniciada
logged-out = Sesión no iniciada
account-fetch-failed = No se puede obtener la cuenta: { $error }
backups = Copias de seguridad
backups-hint = Al guardar, el archivo original se conserva aquí (los { $count } más recientes de cada archivo)
button-change = Cambiar
button-open = Abrir
backup-folder = Copias de seguridad de CloudEdit
documents-folder = Documentos
documents-unknown = No se encuentra la carpeta Documentos
settings-save-failed = No se puede guardar en { $path }
backup-pick-title = Elegir dónde guardar las copias de seguridad
backup-left-behind = Las copias de seguridad anteriores siguen en la ubicación previa ({ $path })
backup-change-failed = No se puede cambiar la ubicación de las copias de seguridad: { $error }
folder-open-failed = No se puede abrir la carpeta: { $error }
open-source-licenses = Licencias de código abierto
notices-open-failed = No se pueden abrir las licencias: { $error }
notice-close-while-editing = Todavía hay archivos en edición. Haz clic en “Finalizar y guardar” o “Descartar”. Si vuelves a cerrar, CloudEdit se cierra y deja los cambios en la nube (puedes reanudarlos la próxima vez que inicies CloudEdit).

## Editing a file

status-preparing = Preparando…
status-uploading = Subiendo…
status-login = Inicia sesión en tu { $account }…
status-choose-service = ¿Con qué servicio quieres editar?
detail-choose-service = El servicio que elijas será el predeterminado (puedes cambiarlo después en Configuración)
status-editing = Editando en el navegador (clic en el nombre: reabrir)
hint-close-tab = Cuando termines, comprueba que el editor muestre “Guardado”, cierra la pestaña del navegador y haz clic en “Finalizar y guardar”
status-confirm-discard = ¿Descartar los cambios? El original no se modificará
status-discarding = Descartando…
status-checking = Comprobando si hay cambios…
status-check-before-save = Comprueba esto antes de guardar
status-downloading = Descargando…
status-target-exists = { $name } ya existe
status-original-changed = El archivo original se ha modificado (o eliminado)
detail-save-as = Si guardas como archivo nuevo: { $name }
status-saving = Guardando…
status-save-failed = No se pudo guardar
status-close-tab = Cierra la pestaña del navegador para guardar
detail-close-tab = Comprueba que el editor muestre “Guardado” y cierra la pestaña. { $service } escribe los cambios en el archivo con un breve retraso, por lo que los últimos cambios no se pueden obtener hasta que cierres la pestaña.
detail-locked = El archivo temporal de la nube está abierto en el editor, así que todavía no se puede eliminar. Se eliminará cuando cierres la pestaña del navegador.
status-saved = Guardado (con copia de seguridad del original)
status-saved-as = Guardado como archivo nuevo: { $name }
status-unchanged = No había cambios
status-discarded = Cambios descartados
status-open-failed = No se pudo abrir
notice-resumed = Estabas editando este archivo cuando se cerró CloudEdit. Guárdalo o descarta los cambios.
cleanup-deferred = El archivo temporal de la nube se eliminará la próxima vez que inicies CloudEdit
cleanup-failed = No se pudo eliminar el archivo temporal de la nube. Elimínalo manualmente si hace falta: { $error }
cleanup-defer-failed = { $error } (tampoco se pudo programar su eliminación para el próximo inicio: { $reason })
session-no-remote = Falta la información sobre el archivo en la nube
unsupported-format = Este formato no es compatible: .{ $ext } (formatos compatibles: { $supported })
button-close = Cerrar
button-discard = Descartar
button-save = Finalizar y guardar
button-back = Atrás
button-confirm-discard = Descartar
button-back-to-editor = Volver al editor
button-save-anyway = Guardar de todos modos
button-save-as-xlsx = Guardar todas las hojas como .xlsx
button-save-first-sheet = Guardar la primera hoja como { $format }
button-cancel = Cancelar
button-save-as = Guardar como
button-overwrite = Sobrescribir
button-retry = Reintentar
button-delete-next-time = Eliminar en el próximo inicio
button-open-with = Abrir con { $service }

## Microsoft Store package (AppxManifest.xml). Keep these on one line.

msix-description = Edita archivos locales en el editor de Google o Microsoft 365 y guarda los cambios en los archivos originales
msix-short-description = Edita archivos locales en un editor en la nube
msix-verb-google = Editar con Google
msix-verb-microsoft = Editar con Microsoft 365

## Display language (Settings)

language = Idioma (Language)
language-system = Configuración de Windows ({ $language })
language-change-failed = No se pudo guardar la configuración de idioma: { $error }
