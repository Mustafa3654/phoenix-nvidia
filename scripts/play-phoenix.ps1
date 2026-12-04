# Starts the game on Phoenix with its own settings and keys. Started by Play-Phoenix.cmd.
#   Play-Phoenix.cmd "D:\my dump"      the folder with your own game_scarlett_master.exe (PHOENIX_GAME_DIR works too)
#   Play-Phoenix.cmd "D:\my dump" -Set PHOENIX_FPS_LINE=1
# Settings, keys, saves and logs are in %LOCALAPPDATA%\Phoenix, or in PHOENIX_HOME if that is set.
param([string]$GameDir = $env:PHOENIX_GAME_DIR, [string[]]$Set = @())
$repo = Split-Path $PSScriptRoot
# A release has the program in its main folder; a build of your own is in target.
$exe = "$repo\phoenix.exe", "$repo\target\release\phoenix.exe" | Where-Object { Test-Path -LiteralPath $_ } | Select-Object -First 1
if (-not $exe) { 'Build Phoenix first: cargo build --release --locked -p phoenix'; exit 1 }
if (-not $GameDir) { 'Say where your game folder is: Play-Phoenix.cmd "D:\my dump"'; exit 1 }
$game = Join-Path $GameDir 'game_scarlett_master.exe'
if (-not (Test-Path -LiteralPath $game)) { "Not found: $game"; exit 1 }
if (-not $env:PHOENIX_HOME) { $env:PHOENIX_HOME = "$env:LOCALAPPDATA\Phoenix" }
New-Item -ItemType Directory -Force $env:PHOENIX_HOME | Out-Null
# Written once; from then on they are the player's (F1 changes them).
$first = @{ 'phoenix-settings.txt' = "$PSScriptRoot\first-settings.txt"
    'bindings.ini' = "$repo\controls\bindings.ini"; 'bindings-driving.ini' = "$repo\controls\bindings-driving.ini" }
foreach ($f in $first.GetEnumerator()) {
    $to = Join-Path $env:PHOENIX_HOME $f.Key
    if (-not (Test-Path -LiteralPath $to)) { Copy-Item -LiteralPath $f.Value $to }
}
# Where Get-NVIDIA-DLSS.cmd puts NVIDIA's files.
$sdk = "$repo\nvidia-sdk\Streamline\bin\x64"
if (-not $env:PHOENIX_STREAMLINE_DIR -and (Test-Path -LiteralPath $sdk)) { $env:PHOENIX_STREAMLINE_DIR = $sdk }
$a = @('play', $game, '--series-s')
foreach ($s in @('PHOENIX_STEP_CAP_MS=125', 'PHOENIX_WINDOW_TITLE=Phoenix', 'PHOENIX_BINDINGS_ONLY=1',
        "PHOENIX_BINDINGS_DRIVING=$env:PHOENIX_HOME\bindings-driving.ini") + $Set) { $a += @('--set', $s) }
& $exe $a
exit $LASTEXITCODE
