# Starts the title with the settings this fork is played with (README.md, "How to run it").
# It runs as the Series S, at 1280x720.
#   scripts\play.ps1 -Exe <path of your own copy's executable>
# -Safe         without the newer, faster ways (the first thing to try when something is wrong)
# -RayTracing   the title's own ray-traced indirect light: lit interiors, about a third slower
# -Build        target\diag (the default, the build all measurements are of) or target\release
# -More         other settings: -More @{PHOENIX_PANEL='1'}
# Device-removed data keeps page faults only (PHOENIX_D3D12_DRED=faults): the runtime's breadcrumbs
# after every command (=light) cost an RTX 2080 Ti about 37 ms of card time a frame. For a device
# loss: -More @{PHOENIX_D3D12_DRED='light'}
# Run it from a normal window, not as administrator: the driver then keeps its shader cache elsewhere.
# These are the settings docs\findings.md was measured with. scripts\play-nvidia.ps1 and phoenix.exe play set
# more since (the heaps' records at the submit, write-combined copies left on the card, the texture pool's): to
# compare with those, pass them with -More.
param(
    [Parameter(Mandatory)][string]$Exe,
    [switch]$Safe,
    [switch]$RayTracing,
    [ValidateSet('diag', 'release')][string]$Build = 'diag',
    [hashtable]$More = @{}
)
$settings = @{
    PHOENIX_TEXTURE_NO_WAIT = '1'; PHOENIX_RELAY = '2'; PHOENIX_WIDE_BACK = '1'; PHOENIX_CARD_REHASH_RUNS = '1'
    PHOENIX_JOIN_COPIES = '1'; PHOENIX_INDIRECT_WINDOW = '1'; PHOENIX_RELAY_COPY = '1'; PHOENIX_CARD_STEPS = '2'
    PHOENIX_INDIRECT_BATCH = '2'; PHOENIX_MAP_THREADS = '1'; PHOENIX_TITLE_PRIORITIES = '0'; PHOENIX_CARD_AWAKE = '0'
    PHOENIX_SHOW_AFTER = '1'; PHOENIX_AMBIENT = '0.8'; PHOENIX_D3D12_DRED = 'faults'; PHOENIX_SKIP_PIPELINES = 'none'
    PHOENIX_DISPLAY_MODE = '1280x720'
}
if ($Safe) {
    $settings.PHOENIX_UNDER_WIDE = '0'; $settings.PHOENIX_LAND_ECHO = '0'
} else {
    $settings.PHOENIX_THIN = '1'; $settings.PHOENIX_JOIN_PARTS = '8'; $settings.PHOENIX_UPLOAD_AHEAD = '1'
}
if ($RayTracing) { $settings.PHOENIX_BVH_BUILDER = '1' }
foreach ($k in $More.Keys) { $settings[$k] = $More[$k] }

$phoenix = Join-Path $PSScriptRoot "..\target\$Build\phoenix.exe"
if (-not (Test-Path $phoenix)) { Write-Host "No $phoenix. Build it first (README.md)."; exit 1 }
if (-not (Test-Path $Exe)) { Write-Host "No $Exe."; exit 1 }
# (Other settings left over in this window go; where your files are, and which card, stay: the launcher's KEPT,
# apps\phoenix\src\play.rs. Without PHOENIX_HOME here the files went to %LOCALAPPDATA%, #751.)
$paths = 'PHOENIX_MENU_PAD', 'PHOENIX_HOME', 'PHOENIX_ADAPTER', 'PHOENIX_CONFIG', 'PHOENIX_GAME_DIR', 'PHOENIX_CACHE_DIR', 'PHOENIX_DATA_DIR', 'PHOENIX_STREAMLINE_DIR', 'PHOENIX_FIDELITYFX_DIR', 'PHOENIX_LOG'
Get-ChildItem Env:PHOENIX_* | Where-Object { $_.Name -notin $paths } | ForEach-Object { Remove-Item "Env:$($_.Name)" }
foreach ($k in $settings.Keys) { Set-Item "Env:$k" $settings[$k] }
$Exe = (Resolve-Path $Exe).Path
Push-Location (Join-Path $PSScriptRoot '..')   # phoenix.toml is looked for here
try { & $phoenix run $Exe --console series-s --execute } finally { Pop-Location }
exit $LASTEXITCODE
