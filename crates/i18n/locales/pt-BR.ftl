# Textos do CloudEdit em português (Brasil). Mesmas chaves e variáveis de en.ftl (os códigos de erro ficam só em en.ftl).

## Common

error-code = Código do erro: { $code }
quoted = “{ $text }”
list-separator = { ", " }
list-and-more = { $list } etc.

## Files

file-not-found = Arquivo não encontrado: { $path }
file-read-failed = Não é possível ler { $path }

## Edit records (sessions)

session-dir-failed = Não é possível criar a pasta dos dados de edição: { $path }
session-save-failed = Não é possível salvar os dados de edição
session-remove-failed = Não é possível excluir os dados de edição

## Saving and backups

backup-dir-failed = Não é possível criar a pasta de backup: { $path }
backup-copy-failed = Não é possível fazer o backup de { $path } em { $backup }
backup-remove-failed = Não é possível excluir { $path }
writeback-temp-failed = Não é possível gravar o arquivo temporário: { $path }
writeback-save-failed = Não é possível salvar { $path }
writeback-replace-failed = Não é possível substituir { $path } (verifique se ele não está aberto no Excel ou em outro aplicativo)

## Formats

format-xlsx = Pasta de Trabalho do Excel
format-xlsm = Pasta de Trabalho Habilitada para Macro do Excel
format-xls = Pasta de Trabalho do Excel 97-2003
format-docx = Documento do Word
format-doc = Documento do Word 97-2003
format-pptx = Apresentação do PowerPoint
format-ppt = Apresentação do PowerPoint 97-2003
format-odt = Texto OpenDocument
format-ods = Planilha OpenDocument
format-odp = Apresentação OpenDocument

opendocument-converted = Arquivos do tipo “{ $format }” são convertidos para o formato do Google para edição; por isso, a formatação e o layout podem mudar ao salvar.
opendocument-limited = Alguns recursos de arquivos do tipo “{ $format }” não podem ser editados no Microsoft 365, e a formatação e o layout podem mudar ao salvar.
opendocument-format-mismatch = A gravação no arquivo original foi interrompida porque o arquivo baixado não está mais no formato “{ $format }” (o arquivo original não foi alterado).
office-saved-as-new = O Google não salva no formato “{ $format }”; por isso, suas edições serão salvas como um novo arquivo .{ $ext } na mesma pasta (o arquivo original permanece como está).
office-convert-to-edit = O Microsoft 365 não pode editar diretamente este formato antigo. No navegador, mude para o modo de edição e escolha converter o arquivo quando solicitado. Suas edições serão salvas como um novo arquivo .{ $ext } na mesma pasta (o arquivo original permanece como está).
office-macros-warning = Não é possível executar macros no navegador. Se as macros tiverem sumido ao salvar, o CloudEdit não alterará o arquivo original.
office-not-new-format = O salvamento foi interrompido porque o arquivo baixado não está no formato mais novo esperado (o arquivo original não foi alterado).
office-format-mismatch = A gravação no arquivo original foi interrompida porque o arquivo baixado está em um formato diferente do original ({ $format }). O arquivo original não foi alterado.
office-macros-lost = A gravação no arquivo original foi interrompida porque as macros sumiram do arquivo baixado (o arquivo original não foi alterado).

## CSV and TSV

csv-meta-missing = A informação de formato “{ $key }” está ausente
csv-meta-encoding = A codificação registrada é desconhecida
csv-export-not-utf8 = O arquivo { $format } exportado não está em UTF-8
csv-contains-nul = Não foi possível detectar a codificação (o arquivo pode estar em UTF-16 sem BOM). Salve o arquivo como UTF-16 com BOM ou como UTF-8 e tente novamente.
csv-bom-mismatch = O arquivo começa com um BOM de { $encoding }, mas o conteúdo não pode ser lido como { $encoding }
csv-detect-failed = Não foi possível detectar a codificação (o arquivo não pode ser lido como { $encoding })
csv-unencodable = { $chars }: não é possível salvar estes caracteres na codificação original ({ $encoding }). Substitua-os no editor.
csv-to-workbook-failed = Não foi possível converter o arquivo para o formato do Excel (ele pode ser grande demais ou conter valores que o Excel não aceita)
csv-from-workbook-failed = Não foi possível ler o arquivo do Excel editado (o arquivo original não foi alterado)
csv-warning-examples = { $message } (ex.: { $examples })
csv-warning-leading-zero = Alguns valores podem perder os zeros à esquerda
csv-warning-long-number = Números com 16 dígitos ou mais podem perder os últimos dígitos
csv-warning-date = Alguns valores podem ser convertidos em datas ou horas e aparecer de outra forma
csv-warning-currency = O formato de alguns valores monetários pode mudar
csv-warning-written-back = Ao salvar, esses valores convertidos são gravados no arquivo como estão.

## Clouds

account-google = Conta do Google
account-microsoft = conta da Microsoft
cloud-file-locked = Não é possível excluir porque o arquivo está aberto no editor
cloud-unsupported-format = { $service } não pode editar arquivos do tipo “{ $format }”
upload-failed = Falha no upload
download-failed = Falha no download

## Sign-in

login-timeout = O tempo para entrar se esgotou
login-no-refresh-token = A entrada não retornou um token de atualização
not-logged-in = Você não entrou no { $service }
token-refresh-failed = Não foi possível renovar sua entrada no { $service }. Entre novamente.
auth-server-error = Erro do servidor de autenticação do { $service } ({ $status }): { $body }
token-broken = As informações de entrada salvas estão corrompidas
login-state-mismatch = O estado da entrada não corresponde (possível redirecionamento inválido)
login-denied = O acesso não foi concedido: { $error }
login-no-code = A entrada não retornou um código de autorização
random-failed = Não foi possível gerar um número aleatório: { $error }
login-page-done = Você entrou. Feche esta guia e volte ao CloudEdit.
login-page-failed = Falha ao entrar. Verifique a janela do CloudEdit.

## Google

google-api-error = Erro da API do Google ({ $status }): { $body }
upload-no-url = Nenhuma URL de upload foi retornada
google-client-missing = Configurações do cliente OAuth não encontradas. Coloque o JSON de um cliente do tipo “App para computador” criado no Google Cloud em { $path } (consulte BUILDING.md).
google-client-not-desktop = { $path } não é a configuração de um cliente do tipo “App para computador”
multiple-sheets = Há { $count } planilhas. O { $format } só pode conter a primeira, “{ $first }”. Para manter todas as planilhas, salve-as como um novo arquivo .xlsx na mesma pasta (o arquivo original não é alterado).
google-sheets-check-failed = Não foi possível verificar o número de planilhas (confirme se a API Sheets está ativada no Google Cloud): { $error }

## Microsoft 365

microsoft-lock-check-failed = Não foi possível verificar se o arquivo está aberto no editor
microsoft-rename-back-failed = Não foi possível restaurar o nome do arquivo que foi alterado para a verificação
microsoft-not-converted = O arquivo ainda não foi convertido; por isso, não há nada para salvar. No navegador, mude para o modo de edição e escolha converter o arquivo quando solicitado. Se não precisar editá-lo, clique em “Descartar”.
microsoft-multiple-copies = O arquivo foi convertido { $count } vezes. Somente a cópia alterada mais recentemente, “{ $name }”, é salva.
microsoft-graph-error = Erro do Microsoft Graph ({ $status }): { $body }

## Windows

credential-read-failed = Não foi possível ler a credencial (erro do Win32 { $error })
credential-too-large = A credencial é grande demais ({ $size } bytes)
credential-save-failed = Não foi possível salvar a credencial (erro do Win32 { $error })
credential-delete-failed = Não foi possível excluir a credencial (erro do Win32 { $error })
credential-read-failed-file = Não é possível ler as informações de entrada salvas
folder-create-failed = Não é possível criar { $path }
credential-save-failed-file = Não é possível salvar as informações de entrada
credential-delete-failed-file = Não é possível excluir as informações de entrada
credential-encrypt-failed = Não é possível criptografar as informações de entrada (erro do Win32 { $error })
credential-decrypt-failed = Não é possível descriptografar as informações de entrada salvas (erro do Win32 { $error }). Entre novamente.
instance-pipe-failed = Não é possível criar o pipe
instance-connect-failed = Não é possível se conectar ao CloudEdit em execução
instance-forward-failed = Não foi possível se comunicar com o CloudEdit em execução
instance-receive-timeout = O tempo para receber os argumentos se esgotou
registry-failed = Não é possível alterar a chave do Registro { $key } (erro do Win32 { $error })
menu-edit = Editar na nuvem
menu-edit-with = Editar na nuvem com
file-type-legacy = Arquivo para editar com o CloudEdit
file-type-document = Documento do CloudEdit
file-type-spreadsheet = Planilha do CloudEdit
file-type-presentation = Apresentação do CloudEdit
file-type-csv = Arquivo CSV do CloudEdit
file-type-tsv = Arquivo TSV do CloudEdit
list-item = • { $text }
and-n-more = e mais { $count }

## Command line

usage =
    Uso:
      cloudedit <arquivo>... Editar arquivos em um editor no navegador e gravar as edições nos arquivos originais
      cloudedit --provider google|microsoft <arquivo>...
                           Editar com o serviço indicado (não altera o serviço padrão)
      cloudedit            Retomar os arquivos que estavam em edição quando o CloudEdit foi fechado
      cloudedit login [google|microsoft]   Entrar (Google, se omitido)
      cloudedit logout [google|microsoft]  Sair (Google, se omitido)
      cloudedit whoami     Mostrar as contas conectadas
      cloudedit default [google|microsoft] Mostrar ou alterar o serviço padrão
      cloudedit --accounts Abrir as configurações (serviço padrão, contas, backups, idioma)
      cloudedit --install    Instalar o CloudEdit e adicioná-lo ao menu de contexto (também para atualizar)
      cloudedit --uninstall  Desinstalar
      cloudedit --register   Adicionar este exe ao menu de contexto no local atual (para desenvolvimento)
      cloudedit --unregister Remover o CloudEdit do menu de contexto
cli-error = Erro: { $error }
cli-bad-service = Especifique google ou microsoft como serviço: { $name }
cli-too-many-args =
    Argumentos demais

    { $usage }
cli-whoami-no-args = whoami não aceita argumentos
cli-provider-missing = Falta o nome do serviço depois de --provider
cli-unknown-option = Opção desconhecida: { $option }
cli-login-allow = Permita o acesso à sua { $account } no navegador.
cli-browser-failed =
    Não foi possível abrir o navegador. Abra esta URL:
    { $url }
cli-logged-in = Conectado ao { $service }: { $user }
cli-logged-out = Você saiu do { $service }.
cli-not-logged-in = Não conectado (`{ $command }`)
cli-default-service = Serviço padrão: { $service }
cli-default-not-chosen = Nenhum serviço padrão foi escolhido ainda (você escolhe ao abrir um arquivo pela primeira vez)
cli-default-set = O serviço padrão agora é { $service }.
store-no-install =
    Esta opção não está disponível na versão da Microsoft Store (não é preciso instalar nem registrar).
    Para desinstalar, acesse Configurações → Aplicativos → Aplicativos instalados.
runtime-failed = Não é possível iniciar o ambiente de execução assíncrono
env-missing = A variável de ambiente { $name } não está definida

## Install and uninstall

install-ask =
    Deseja instalar o CloudEdit?

    A instalação é só para você e não exige direitos de administrador.
    O CloudEdit será adicionado a “Abrir com” no menu de contexto.
install-done =
    O CloudEdit foi instalado: { $path }

    Clique com o botão direito em um arquivo ({ $extensions }) e escolha “CloudEdit” em “Abrir com”.

    Para abrir arquivos com um clique duplo, escolha “Escolher outro aplicativo” em “Abrir com”, selecione o CloudEdit e defina para sempre usar este aplicativo.
legacy-uninstall-ask =
    Uma versão anterior do CloudEdit (que não é a da Microsoft Store) está instalada.

    Com as duas instaladas, o CloudEdit aparece duas vezes em “Abrir com” e em “Aplicativos instalados”. Deseja desinstalar a versão anterior?
install-dir-failed = Não é possível criar a pasta de instalação: { $path }
exe-path-unknown = Não é possível determinar o local do exe em execução
install-replace-failed = Não é possível substituir { $path }. Feche o CloudEdit e tente novamente.
install-copy-failed = Não é possível copiar para { $path }
register-done = Adicionado ao menu de contexto: { $path }
unregister-done = Removido do menu de contexto.
uninstall-running =
    O CloudEdit está em execução.
    Feche a janela do CloudEdit e desinstale novamente.
uninstall-unsaved-ask =
    { $count ->
        [one] Há uma edição ainda não gravada
       *[other] Há { $count } edições ainda não gravadas
    } nos arquivos originais:
    { $files }

    Se você desinstalar, não poderá mais gravar essas edições nos arquivos originais.

    Desinstalar mesmo assim?
    Se você cancelar, os arquivos em edição serão exibidos. Salve ou descarte as edições e desinstale novamente.
uninstall-backups-ask =
    Ainda há backups dos arquivos originais ({ $count ->
        [one] 1 arquivo
       *[other] { $count } arquivos
    }):
    { $path }

    Excluir também os backups?
    Se você os mantiver, poderá excluí-los quando não precisar mais deles.
uninstall-done = O CloudEdit foi desinstalado.
uninstall-signout-failed =
    Não foi possível excluir as informações de entrada: { $error }
    Exclua as entradas do CloudEdit no Gerenciador de Credenciais do Windows.
uninstall-backups-kept =
    Os backups foram mantidos:
    { $path }
uninstall-backups-failed = Não foi possível excluir os backups: { $error }
uninstall-unsaved-kept =
    Os dados das edições ainda não gravadas nos arquivos originais foram mantidos.
    Se você instalar o CloudEdit novamente, poderá salvá-las ou descartá-las.
uninstall-unexpected-dir = A pasta de instalação não será excluída porque não está no local esperado: { $path }
uninstall-remove-failed = Não é possível iniciar a exclusão da pasta de instalação

## Window

icon-failed = Não é possível carregar o ícone
window-failed = Não foi possível exibir a janela: { $error }
settings = Configurações
always-on-top = Sempre visível
hint-open-file = Clique com o botão direito no arquivo que deseja editar e escolha “CloudEdit” em “Abrir com”.
default-service = Serviço padrão
default-service-hint = O serviço usado quando você abre um arquivo sem escolher um
accounts = Contas
button-login = Entrar
button-logout = Sair
status-login-browser = Entre pelo navegador…
logged-in = Conectado
logged-out = Não conectado
account-fetch-failed = Não é possível obter a conta: { $error }
backups = Backups
backups-hint = Ao salvar, o arquivo original é mantido aqui (os { $count } mais recentes de cada arquivo)
button-change = Alterar
button-open = Abrir
backup-folder = Backups do CloudEdit
documents-folder = Documentos
documents-unknown = Não é possível encontrar a pasta Documentos
settings-save-failed = Não é possível salvar em { $path }
backup-pick-title = Escolher onde salvar os backups
backup-left-behind = Os backups anteriores continuam no local antigo ({ $path })
backup-change-failed = Não é possível alterar o local dos backups: { $error }
folder-open-failed = Não é possível abrir a pasta: { $error }
open-source-licenses = Licenças de código aberto
notices-open-failed = Não é possível abrir as licenças: { $error }
notice-close-while-editing = Ainda há arquivos em edição. Clique em “Concluir e salvar” ou “Descartar”. Se você fechar novamente, o CloudEdit será encerrado e suas edições ficarão na nuvem (você poderá retomá-las na próxima vez que iniciar o CloudEdit).

## Editing a file

status-preparing = Preparando…
status-uploading = Enviando…
status-login = Entre na sua { $account }…
status-choose-service = Com qual serviço você quer editar?
detail-choose-service = O serviço escolhido passa a ser o padrão (você pode mudá-lo depois em Configurações)
status-editing = Editando no navegador (clique no nome: reabrir)
hint-close-tab = Quando terminar, verifique se o editor mostra “Salvo”, feche a guia do navegador e clique em “Concluir e salvar”
status-confirm-discard = Descartar as edições? O original não será alterado
status-discarding = Descartando…
status-checking = Verificando alterações…
status-check-before-save = Verifique antes de salvar
status-downloading = Baixando…
status-target-exists = { $name } já existe
status-original-changed = O arquivo original foi alterado (ou excluído)
detail-save-as = Se você salvar como um novo arquivo: { $name }
status-saving = Salvando…
status-save-failed = Não foi possível salvar
status-close-tab = Feche a guia do navegador para salvar
detail-close-tab = Verifique se o editor mostra “Salvo” e feche a guia. O { $service } grava as edições no arquivo com um pequeno atraso; por isso, as últimas edições só podem ser obtidas depois que você fechar a guia.
detail-locked = O arquivo temporário na nuvem está aberto no editor e ainda não pode ser excluído. Ele será excluído quando você fechar a guia do navegador.
status-saved = Salvo (com backup do arquivo original)
status-saved-as = Salvo como um novo arquivo: { $name }
status-unchanged = Não houve alterações
status-discarded = Edições descartadas
status-open-failed = Não foi possível abrir
notice-resumed = Você estava editando este arquivo quando o CloudEdit foi fechado. Salve ou descarte as edições.
cleanup-deferred = O arquivo temporário na nuvem será excluído na próxima vez que você iniciar o CloudEdit
cleanup-failed = Não foi possível excluir o arquivo temporário na nuvem. Exclua-o manualmente, se necessário: { $error }
cleanup-defer-failed = { $error } (também não foi possível agendar a exclusão para a próxima inicialização: { $reason })
session-no-remote = Faltam as informações sobre o arquivo na nuvem
unsupported-format = Este formato não é compatível: .{ $ext } (formatos compatíveis: { $supported })
button-close = Fechar
button-discard = Descartar
button-save = Concluir e salvar
button-back = Voltar
button-confirm-discard = Descartar
button-back-to-editor = Voltar ao editor
button-save-anyway = Salvar mesmo assim
button-save-as-xlsx = Salvar todas as planilhas como .xlsx
button-save-first-sheet = Salvar a primeira planilha como { $format }
button-cancel = Cancelar
button-save-as = Salvar como novo
button-overwrite = Substituir
button-retry = Tentar novamente
button-delete-next-time = Excluir na próxima inicialização
button-open-with = Abrir com { $service }

## Microsoft Store package (AppxManifest.xml). Keep these on one line.

msix-description = Edite arquivos locais no editor do Google ou do Microsoft 365 e grave as edições nos arquivos originais
msix-short-description = Edite arquivos locais em um editor na nuvem
msix-verb-google = Editar com o Google
msix-verb-microsoft = Editar com o Microsoft 365

## Display language (Settings)

language = Idioma (Language)
language-system = Configuração do Windows ({ $language })
language-change-failed = Não foi possível salvar a configuração de idioma: { $error }
