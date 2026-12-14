# MSIX パッケージ（Microsoft Store 版）を作る。
#
#   powershell -ExecutionPolicy Bypass -File scripts\build-msix.ps1 [-Store] [-Register]
#
# 出力:
#   target\msix\layout\                    パッケージの中身（-Register で登録するのはここ）
#   target\msix\CloudEdit_<版>_x64.msix    パッケージ（署名なし）
#   -Store を付けると、Partner Center に出すパッケージを target\msix-store\ に作る（Store が署名する）。
#   登録中の開発版は target\msix\layout\ から動いているので、出力先を分けている。
#
# 前提: Windows SDK（makeappx.exe と makepri.exe）。-Register には開発者モードが必要。

param(
    # Partner Center の「製品 ID」ページの値（下の if ($Store) の中）で、提出用のパッケージを作る。
    [switch]$Store,
    [string]$IdentityName = 'CloudEdit.Dev',
    [string]$Publisher = 'CN=CloudEdit Dev',
    [string]$PublisherDisplayName = 'CloudEdit (開発版)',
    # Microsoft 365 の設定を埋め込まないビルドでは、サービスを選ぶ右クリックの項目を出さない。
    [switch]$WithoutMicrosoft,
    # cargo のビルドを省き、前回の target\dist\release\cloudedit.exe を使う。
    [switch]$SkipBuild,
    # 作ったレイアウトを、この PC にパッケージとして登録する（動作確認用）。
    [switch]$Register
)

$ErrorActionPreference = 'Stop'
$root = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$out = Join-Path $root 'target\msix'
if ($Store) {
    $IdentityName = 'aokabi.com.CloudEdit'
    $Publisher = 'CN=3DD0E350-02C1-4B7B-992D-A3C2AE00E092'
    $PublisherDisplayName = 'aokabi.com'
    $out = Join-Path $root 'target\msix-store'
}
$layout = Join-Path $out 'layout'

function Find-SdkTool([string]$name) {
    $bin = Join-Path ${env:ProgramFiles(x86)} 'Windows Kits\10\bin'
    $tool = Get-ChildItem $bin -Directory -ErrorAction SilentlyContinue |
        Where-Object { $_.Name -match '^\d+\.\d+\.\d+\.\d+$' } |
        Sort-Object { [version]$_.Name } -Descending |
        ForEach-Object { Join-Path $_.FullName "x64\$name" } |
        Where-Object { Test-Path $_ } |
        Select-Object -First 1
    if (-not $tool) { throw "$name が見つかりません。Windows SDK をインストールしてください" }
    $tool
}

# ファイルごとの出力が多いので、失敗したときだけ表示する。
function Invoke-Tool([string]$exe, [string[]]$toolArgs) {
    $output = & $exe @toolArgs 2>&1
    if ($LASTEXITCODE -ne 0) {
        $output | Out-Host
        throw "$(Split-Path $exe -Leaf) が失敗しました（終了コード $LASTEXITCODE）"
    }
}

# 1. 配布用の exe（ホームフォルダのパスを取り除いたもの）
if (-not $SkipBuild) {
    & (Join-Path $PSScriptRoot 'build-release.ps1')
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
}
$exe = Join-Path $root 'target\dist\release\cloudedit.exe'
if (-not (Test-Path $exe)) { throw "$exe がありません（-SkipBuild を外してください）" }

# 2. 版は Cargo.toml の workspace.package.version に 4 つ目の 0 を付ける（MSIX は 4 つの数）。
$cargoToml = Get-Content (Join-Path $root 'Cargo.toml') -Raw
if ($cargoToml -notmatch '(?m)^version\s*=\s*"(\d+)\.(\d+)\.(\d+)"') { throw 'Cargo.toml の version が読めません' }
$version = "$($Matches[1]).$($Matches[2]).$($Matches[3]).0"
if ($Store -and $version.StartsWith('0.')) { throw 'Store は、版の先頭が 0 のパッケージを受け付けません（Cargo.toml の version を 1.0.0 以上にしてください）' }

# 3. レイアウト
if (Test-Path $layout) { Remove-Item $layout -Recurse -Force }
New-Item -ItemType Directory -Path $layout | Out-Null
Copy-Item $exe $layout
Copy-Item (Join-Path $root 'packaging\assets') (Join-Path $layout 'assets') -Recurse

$verbs = if ($WithoutMicrosoft) { '' } else {
@'
<uap2:SupportedVerbs>
              <uap3:Verb Id="google" Parameters="--provider=google &quot;%1&quot;">ms-resource:msix-verb-google</uap3:Verb>
              <uap3:Verb Id="microsoft" Parameters="--provider=microsoft &quot;%1&quot;">ms-resource:msix-verb-microsoft</uap3:Verb>
            </uap2:SupportedVerbs>
'@.Trim()
}
# 対応する言語は、アプリの文言のある言語（crates\i18n\locales\*.ftl）。最初の英語が、訳のない言語での代わりになる。
$locales = Join-Path $root 'crates\i18n\locales'
$languages = @('en') + @(Get-ChildItem $locales -Filter '*.ftl' |
    ForEach-Object { $_.BaseName } | Where-Object { $_ -ne 'en' } | Sort-Object)
$resources = ($languages | ForEach-Object { "<Resource Language=""$_"" />" }) -join "`r`n    "

$manifest = (Get-Content (Join-Path $root 'packaging\AppxManifest.xml') -Raw -Encoding UTF8).
    Replace('{{IDENTITY_NAME}}', $IdentityName).
    Replace('{{PUBLISHER}}', [Security.SecurityElement]::Escape($Publisher)).
    Replace('{{PUBLISHER_DISPLAY_NAME}}', [Security.SecurityElement]::Escape($PublisherDisplayName)).
    Replace('{{VERSION}}', $version).
    Replace('{{VERBS}}', $verbs).
    Replace('{{RESOURCES}}', $resources)
[IO.File]::WriteAllText((Join-Path $layout 'AppxManifest.xml'), $manifest, (New-Object Text.UTF8Encoding $false))

# 4. resources.pri（ロゴの scale-200 や targetsize-16 などと、manifest の ms-resource: の文言を、
#    Windows が選べるようにする）。文言は .ftl から、manifest が使うものだけを resources.resw にして入れる。
$keys = @([regex]::Matches($manifest, 'ms-resource:([a-z0-9-]+)') | ForEach-Object { $_.Groups[1].Value } |
    Sort-Object -Unique)
$resheaders = @'
  <resheader name="resmimetype"><value>text/microsoft-resx</value></resheader>
  <resheader name="version"><value>2.0</value></resheader>
  <resheader name="reader"><value>System.Resources.ResXResourceReader, System.Windows.Forms, Version=4.0.0.0, Culture=neutral, PublicKeyToken=b77a5c561934e089</value></resheader>
  <resheader name="writer"><value>System.Resources.ResXResourceWriter, System.Windows.Forms, Version=4.0.0.0, Culture=neutral, PublicKeyToken=b77a5c561934e089</value></resheader>
'@
$strings = Join-Path $layout 'strings'
foreach ($lang in $languages) {
    $found = @{}
    foreach ($line in Get-Content (Join-Path $locales "$lang.ftl") -Encoding UTF8) {
        if ($line -match '^([a-z][a-z0-9-]*) = (.+)$' -and $keys -contains $Matches[1]) {
            $found[$Matches[1]] = $Matches[2].Trim()
        }
    }
    $missing = @($keys | Where-Object { -not $found.ContainsKey($_) })
    if ($lang -eq 'en' -and $missing) { throw "en.ftl に 1 行の文言 $($missing -join ', ') がありません" }
    $data = ($found.GetEnumerator() | Sort-Object Name | ForEach-Object {
        "  <data name=""$($_.Name)"" xml:space=""preserve""><value>$([Security.SecurityElement]::Escape($_.Value))</value></data>"
    }) -join "`r`n"
    $dir = Join-Path $strings $lang
    New-Item -ItemType Directory -Path $dir -Force | Out-Null
    [IO.File]::WriteAllText((Join-Path $dir 'resources.resw'),
        "<?xml version=""1.0"" encoding=""utf-8""?>`r`n<root>`r`n$resheaders$data`r`n</root>`r`n",
        (New-Object Text.UTF8Encoding $false))
}
$makepri = Find-SdkTool 'makepri.exe'
$priconfig = Join-Path $out 'priconfig.xml'
Invoke-Tool $makepri @('createconfig', '/cf', $priconfig, '/dq', $languages[0], '/pv', '10.0.0', '/o')
# 既定の設定は、言語や倍率ごとの候補を別の .pri（バンドル用のリソースパッケージ）に分ける。
# 1 つの .msix では分けた .pri が読まれないので、すべて resources.pri に入れる。
$config = [xml](Get-Content $priconfig -Raw)
$packaging = $config.SelectSingleNode('/resources/packaging')
if ($packaging) { [void]$packaging.ParentNode.RemoveChild($packaging) }
$config.Save($priconfig)
Invoke-Tool $makepri @('new', '/pr', $layout, '/cf', $priconfig, '/mn', (Join-Path $layout 'AppxManifest.xml'),
    '/of', (Join-Path $layout 'resources.pri'), '/o')
# 文言は resources.pri に入ったので、パッケージには入れない。
Remove-Item $strings -Recurse -Force

# 5. パッケージ
$makeappx = Find-SdkTool 'makeappx.exe'
$msix = Join-Path $out "CloudEdit_${version}_x64.msix"
Invoke-Tool $makeappx @('pack', '/d', $layout, '/p', $msix, '/o')
Write-Host "出力: $msix"

# 6. 動作確認用の登録（署名は不要だが、開発者モードが必要）
if ($Register) {
    Get-AppxPackage -Name $IdentityName | Remove-AppxPackage
    Add-AppxPackage -Register (Join-Path $layout 'AppxManifest.xml')
    Write-Host "登録しました: $IdentityName（スタートメニューの CloudEdit から起動できます）"
}
