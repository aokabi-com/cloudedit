# 配布用のリリースビルド。exe に埋め込まれるビルド環境のパス（ユーザー名を含む）を置き換える。
#
#   powershell -ExecutionPolicy Bypass -File scripts\build-release.ps1
#
# 出力: target\dist\release\cloudedit.exe
# 普段のビルド（target\release）とはキャッシュを分ける（フラグが違うと全体が再ビルドになるため）。

$ErrorActionPreference = 'Stop'
$root = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $env:USERPROFILE '.cargo' }
$rustupHome = if ($env:RUSTUP_HOME) { $env:RUSTUP_HOME } else { Join-Path $env:USERPROFILE '.rustup' }

# Rust のソースパス（パニック位置の表示用）を置き換える。後に書いたものが優先される。
$remaps = @(
    "$env:USERPROFILE=~",
    "$cargoHome=cargo",
    "$rustupHome=rustup",
    "$root=cloudedit"
)
# 区切りに 0x1F を使う形式なら、パスに空白があっても壊れない。
$env:CARGO_ENCODED_RUSTFLAGS = ($remaps | ForEach-Object { "--remap-path-prefix=$_" }) -join [char]0x1F

# C のソース（aws-lc など）の __FILE__ からユーザーのホームを取り除く（MSVC）。
$env:CFLAGS = "/d1trimfile:$env:USERPROFILE\"

cargo build --release --target-dir (Join-Path $root 'target\dist')
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

$exe = Join-Path $root 'target\dist\release\cloudedit.exe'
$userName = Split-Path $env:USERPROFILE -Leaf
$text = [System.Text.Encoding]::ASCII.GetString([System.IO.File]::ReadAllBytes($exe))
$leaks = ([regex]::Matches($text, [regex]::Escape("\Users\$userName\"), 'IgnoreCase')).Count
Write-Host "出力: $exe ($([math]::Round((Get-Item $exe).Length / 1MB, 1)) MB)"
Write-Host "残っているホームフォルダのパス: $leaks 箇所"
