# Builds a release: dist\phoenix-<version>.zip, with everything a player needs but their own game and NVIDIA's files.
#   powershell -File scripts\build-release.ps1 -Version v2026.12.04.01
# This PC's folders (and the user name in them) do not end up in the program. Publishes nothing.
param([Parameter(Mandatory)][ValidatePattern('^v\d{4}\.\d\d\.\d\d\.\d\d$')][string]$Version)
$ErrorActionPreference = 'Stop'
$repo = Split-Path $PSScriptRoot
$cargo = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { "$env:USERPROFILE\.cargo" }
$env:PHOENIX_BUILD_NAME = $Version
$env:CARGO_ENCODED_RUSTFLAGS = @("--remap-path-prefix=$env:USERPROFILE=home", "--remap-path-prefix=$cargo=cargo", "--remap-path-prefix=$repo=phoenix",
    '-Clink-arg=/PDBALTPATH:phoenix.pdb') -join [char]0x1f
Push-Location $repo
$ErrorActionPreference = 'Continue' # (cargo reports its progress as errors)
try { cargo build --release --locked -p phoenix; if ($LASTEXITCODE) { throw "cargo ended with code $LASTEXITCODE" } } finally { Pop-Location }
$ErrorActionPreference = 'Stop'
$exe = "$repo\target\release\phoenix.exe"
$text = [Text.Encoding]::GetEncoding(28591).GetString([IO.File]::ReadAllBytes($exe))
foreach ($name in "\$env:USERNAME\", "/$env:USERNAME/") {
    if ($text.IndexOf($name, [StringComparison]::OrdinalIgnoreCase) -ge 0) { throw "phoenix.exe has this PC's user name in it ($name): not packed" }
}
$dist = "$repo\dist"; $in = "$dist\Phoenix"
if (Test-Path $in) { Remove-Item $in -Recurse -Force }
New-Item -ItemType Directory -Force "$in\scripts", "$in\controls", "$in\docs" | Out-Null
Copy-Item $exe, "$repo\Play-Phoenix.cmd", "$repo\README.md", "$repo\CHANGES.md", "$repo\CREDITS.md", "$repo\LICENSE" $in
Copy-Item "$repo\scripts\play-phoenix.ps1", "$repo\scripts\first-settings.txt" "$in\scripts"
Copy-Item "$repo\controls\*.ini" "$in\controls"
Copy-Item "$repo\docs\*.png", "$repo\docs\troubleshooting.md", "$repo\docs\reference.md" "$in\docs"
$zip = "$dist\phoenix-$Version.zip"
if (Test-Path $zip) { Remove-Item $zip }
& "$env:SystemRoot\System32\tar.exe" -a -c -f $zip -C $dist Phoenix # (Compress-Archive writes backslashes into it)
'{0}  {1}' -f (Get-FileHash $zip -Algorithm SHA256).Hash.ToLower(), (Split-Path $zip -Leaf) | Set-Content "$dist\SHA256SUMS.txt" -Encoding ascii
"made: $zip ($([int]((Get-Item $zip).Length / 1MB)) MB)"
