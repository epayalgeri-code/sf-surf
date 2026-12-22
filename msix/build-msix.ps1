# Build the SF Surf MSIX package on Windows (Windows SDK required).
# Usage:  powershell -ExecutionPolicy Bypass -File msix\build-msix.ps1
# The Store signs the uploaded .msixupload/.msix with the publisher identity,
# so no code-signing certificate has to be bought. For a local sideload test,
# sign with a self-signed cert whose subject matches the manifest Publisher.
$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
$stage = Join-Path $env:TEMP "sfsurf-msix-stage"
if (Test-Path $stage) { Remove-Item $stage -Recurse -Force }
New-Item -ItemType Directory $stage | Out-Null
Copy-Item (Join-Path $root "SF-Surf.exe") $stage
Copy-Item (Join-Path $root "WebView2Loader.dll") $stage
Copy-Item (Join-Path $PSScriptRoot "AppxManifest.xml") $stage
Copy-Item (Join-Path $PSScriptRoot "Assets") $stage -Recurse
$makeappx = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\*\x64\makeappx.exe" |
  Sort-Object FullName -Descending | Select-Object -First 1
if (-not $makeappx) { throw "makeappx.exe not found - install the Windows SDK." }
$out = Join-Path $root "SF-Surf.msix"
& $makeappx.FullName pack /d $stage /p $out /o
Write-Host "Built $out - upload it in Partner Center; Microsoft signs it there."
