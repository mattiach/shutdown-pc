# Builds the three release files into target\dist, for the version in Cargo.toml:
#   shutdown-timer-<version>-portable.exe, shutdown-timer-<version>-setup.exe (NSIS), shutdown-timer-<version>-x64.msi (WiX 5)
#   powershell -ExecutionPolicy Bypass -File scripts\release.ps1
# Used as is by .github\workflows\release.yml. Set MAKENSIS if NSIS is not in the default location.
$ErrorActionPreference = 'Stop'
Set-Location (Split-Path $PSScriptRoot)

$version = (Select-String -Path Cargo.toml -Pattern '^version\s*=\s*"(.+)"' | Select-Object -First 1).Matches.Groups[1].Value
if (-not $version) { throw 'version not found in Cargo.toml' }
$makensis = if ($env:MAKENSIS) { $env:MAKENSIS } else { "${env:ProgramFiles(x86)}\NSIS\makensis.exe" }
if (-not (Test-Path $makensis)) { throw "makensis not found at $makensis; install NSIS or set MAKENSIS" }
if (-not (Get-Command wix -ErrorAction SilentlyContinue)) { throw 'wix not found: dotnet tool install --global wix --version 5.0.2' }

function Invoke-Checked { & $args[0] $args[1..($args.Count - 1)]; if ($LASTEXITCODE) { throw "$($args[0]) failed ($LASTEXITCODE)" } }

$dist = 'target\dist'
Remove-Item -Recurse -Force $dist -ErrorAction SilentlyContinue
New-Item -ItemType Directory $dist | Out-Null

Invoke-Checked cargo build --release --locked
Copy-Item target\release\shutdown-timer.exe "$dist\shutdown-timer-$version-portable.exe"
Invoke-Checked $makensis /V2 "/DVERSION=$version" installer\installer.nsi
Invoke-Checked wix build installer\shutdown-timer.wxs -arch x64 -d "Version=$version" -o "$dist\shutdown-timer-$version-x64.msi"
Remove-Item "$dist\*.wixpdb" -ErrorAction SilentlyContinue

Get-ChildItem $dist | ForEach-Object { Write-Host $_.FullName }
