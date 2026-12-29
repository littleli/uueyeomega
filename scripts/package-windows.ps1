param([ValidateSet('x86_64-pc-windows-msvc','aarch64-pc-windows-msvc')][string]$Target='x86_64-pc-windows-msvc')
$ErrorActionPreference='Stop'
Set-Location (Split-Path $PSScriptRoot -Parent)
if (-not $IsWindows -and $env:OS -ne 'Windows_NT') { throw 'Run this script on Windows with the MSVC toolchain and Windows SDK.' }
if ($env:UUEYEOMEGA_SKIP_WINDOWS_RESOURCES) { throw 'Resource skipping is forbidden for packaging.' }
$metadata = cargo metadata --no-deps --format-version 1 | ConvertFrom-Json
if ($LASTEXITCODE) {throw 'cargo metadata failed'}
$version=($metadata.packages | Where-Object name -eq 'uueyeomega-desktop').version
cargo build --locked --release --target $Target -p uueyeomega-desktop
if ($LASTEXITCODE) {throw 'cargo build failed'}
$root=(Get-Location).Path
$out=Join-Path $root "dist/windows/$Target"
$stage=Join-Path ([IO.Path]::GetTempPath()) ('UuEyeOmega-package-'+[Guid]::NewGuid().ToString())
try {
New-Item -ItemType Directory -Force $out,$stage | Out-Null
Copy-Item "$($metadata.target_directory)/$Target/release/uueyeomega-desktop.exe" "$stage/UuEyeOmega.exe" -Force
Copy-Item assets/icons/icon.ico "$stage/app.ico" -Force
Copy-Item packaging/windows/README.txt "$stage/README.txt" -Force
Copy-Item LICENSE "$stage/LICENSE.txt" -Force
$zip=Join-Path $out "UuEyeOmega-$version-$Target.zip"
Compress-Archive -Path "$stage/*" -DestinationPath $zip -Force
$nsis=Get-Command makensis.exe -ErrorAction SilentlyContinue
if (-not $nsis) {
 $candidate="${env:ProgramFiles(x86)}/NSIS/makensis.exe"
 if (Test-Path $candidate) {$compiler=$candidate} else {throw "Portable ZIP created; install NSIS to also build the installer: $zip"}
} else {$compiler=$nsis.Source}
$installer=Join-Path $out "UuEyeOmega-$version-$Target-setup.exe"
& $compiler "/DAPP_VERSION=$version" "/DSOURCE_DIR=$stage" "/DOUTPUT_FILE=$installer" packaging/windows/installer.nsi
if ($LASTEXITCODE) {throw 'NSIS failed'}
Get-FileHash -Algorithm SHA256 $zip,$installer | ForEach-Object {"$($_.Hash.ToLower())  $([IO.Path]::GetFileName($_.Path))"} | Set-Content (Join-Path $out 'SHA256SUMS')
Write-Output $out
} finally {
 if (Test-Path -LiteralPath $stage) {Remove-Item -LiteralPath $stage -Recurse -Force}
}
