#requires -Version 7.0
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$Installer,
    [switch]$Desktop,
    [string]$Python = 'python'
)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
if (-not $IsWindows) { throw 'Run this kit on Windows; cross-builds cannot validate native behavior.' }
if (-not [Environment]::Is64BitOperatingSystem) { throw '64-bit Windows is required.' }
Set-Location (Split-Path $PSScriptRoot -Parent)
$installerPath = (Resolve-Path -LiteralPath $Installer).Path
if (-not $installerPath.EndsWith('-setup.exe')) { throw 'Pass the NSIS *-setup.exe artifact.' }
$runId = [Guid]::NewGuid().ToString('N')
$out = Join-Path (Get-Location) "artifacts/windows-native/run-$runId"
$installDir = Join-Path $env:LOCALAPPDATA "UuEyeOmega Validation $runId"
$configDir = Join-Path $env:APPDATA 'UuEyeOmega-rust'
$shortcutDir = Join-Path ([Environment]::GetFolderPath('Programs')) 'UuEyeOmega'
$shortcut = Join-Path $shortcutDir 'UuEyeOmega.lnk'
$uninstallKey = 'Software\Microsoft\Windows\CurrentVersion\Uninstall\UuEyeOmega'
$settingsKey = 'Software\UuEyeOmega'
$owned = $false
$checks = [Collections.Generic.List[string]]::new()
$report = [ordered]@{ status='running'; desktop_requested=[bool]$Desktop; installer=$installerPath; installer_sha256=(Get-FileHash -LiteralPath $installerPath -Algorithm SHA256).Hash; checks=$checks; os=[Environment]::OSVersion.VersionString }

function Registry-Value([string]$Key, [string]$Value) {
    foreach ($view in @([Microsoft.Win32.RegistryView]::Registry64, [Microsoft.Win32.RegistryView]::Registry32)) {
        $base = [Microsoft.Win32.RegistryKey]::OpenBaseKey([Microsoft.Win32.RegistryHive]::CurrentUser, $view)
        try {
            $entry = $base.OpenSubKey($Key)
            if ($null -ne $entry) {
                try {
                    $data = $entry.GetValue($Value)
                    if ($null -ne $data) { return $data }
                } finally { $entry.Dispose() }
            }
        } finally { $base.Dispose() }
    }
    return $null
}
function Check([bool]$Condition, [string]$Name) {
    if (-not $Condition) { throw "Check failed: $Name" }
    $checks.Add($Name)
}
function Execute([string]$Exe, [string]$Arguments, [int]$Expected=0, [int]$TimeoutMs=60000) {
    $info = [Diagnostics.ProcessStartInfo]::new()
    $info.FileName = $Exe
    # NSIS /D= and _?= must be the final, unquoted raw command-line parameter.
    $info.Arguments = $Arguments
    $info.UseShellExecute = $false
    $process = [Diagnostics.Process]::Start($info)
    try {
        if (-not $process.WaitForExit($TimeoutMs)) {
            $process.Kill($true)
            throw "Process timed out: $Exe"
        }
        if ($process.ExitCode -ne $Expected) { throw "$Exe returned $($process.ExitCode), expected $Expected" }
    } finally { $process.Dispose() }
}
function Uninstall([string]$Name, [int]$Expected=0) {
    # Execute a copy directly: NSIS's usual self-copy launcher returns before its
    # child and hides the real exit status. _?= keeps this copied runner synchronous.
    $runner = Join-Path $out "$Name.exe"
    Copy-Item -LiteralPath (Join-Path $installDir 'Uninstall.exe') -Destination $runner
    Execute $runner "/S _?=$installDir" $Expected
}

# Refuse to replace an existing app, registration, Start Menu directory or metadata.
# Use a clean test account / Windows Sandbox when those are already present.
if ((Registry-Value $uninstallKey 'DisplayName') -or (Registry-Value $settingsKey 'InstallDir') -or
    (Test-Path -LiteralPath $configDir) -or (Test-Path -LiteralPath $shortcutDir) -or
    (Test-Path -LiteralPath $installDir) -or
    (Get-Process -Name 'UuEyeOmega','uueyeomega-desktop' -ErrorAction SilentlyContinue)) {
    throw 'Existing UuEyeOmega installation or data detected. Use a clean Windows account/Sandbox; nothing was changed.'
}
if ($Desktop -and (-not [Environment]::UserInteractive -or -not (Get-Process explorer -ErrorAction SilentlyContinue))) {
    throw 'Desktop tests require an unlocked interactive Windows session with Explorer.'
}
New-Item -ItemType Directory -Force -Path $out | Out-Null
$report | ConvertTo-Json -Depth 6 | Set-Content (Join-Path $out 'result.json') -Encoding utf8
try {
    $owned = $true
    New-Item -ItemType Directory -Path $configDir | Out-Null
    $sentinel = Join-Path $configDir "validation-$runId.txt"
    'preserve-test' | Set-Content $sentinel -Encoding utf8
    Execute $installerPath "/S /D=$installDir"
    $exe = Join-Path $installDir 'UuEyeOmega.exe'
    Check (Test-Path -LiteralPath $exe) 'installed-executable'
    Check ((Registry-Value $settingsKey 'InstallDir') -eq $installDir) 'registered-install-directory'
    Check ((Registry-Value $uninstallKey 'DisplayName') -eq 'UuEyeOmega') 'registered-uninstaller'
    Check (Test-Path -LiteralPath $shortcut) 'start-menu-shortcut'
    $shell = New-Object -ComObject WScript.Shell
    Check ($shell.CreateShortcut($shortcut).TargetPath -eq $exe) 'shortcut-target'
    $unknownFile = Join-Path $installDir 'user-file-preserve.txt'
    'uninstaller-must-preserve-this' | Set-Content $unknownFile -Encoding utf8
    $png = Join-Path $out 'installed-demo.png'
    Execute $exe "--scene demo --snap `"$png`" --scale 1 --settle"
    Check ((Test-Path $png) -and (Get-Item $png).Length -gt 1000) 'installed-offline-render'
    Execute $installerPath "/S /D=$installDir"
    Check ((Test-Path $sentinel) -and (Test-Path $unknownFile)) 'reinstall-preserves-user-files'

    $lock = [IO.File]::Open($exe, [IO.FileMode]::Open, [IO.FileAccess]::Read, [IO.FileShare]::Read)
    try {
        Uninstall 'uninstall-locked' 2
        Check ((Test-Path $exe) -and (Test-Path $shortcut) -and
            ((Registry-Value $uninstallKey 'DisplayName') -eq 'UuEyeOmega')) 'locked-uninstall-preserves-registration-and-shortcut'
    } finally { $lock.Dispose() }

    if ($Desktop) {
        $venv = Join-Path $out '.venv'
        & $Python -m venv $venv
        if ($LASTEXITCODE) { throw 'Cannot create Windows UI test virtual environment (use Python 3.11/3.12).' }
        $testPython = Join-Path $venv 'Scripts/python.exe'
        & $testPython -m pip install --disable-pip-version-check -r packaging/windows/tests/requirements.txt *> (Join-Path $out 'pip.log')
        if ($LASTEXITCODE) { throw 'UI automation dependencies failed to install; see pip.log.' }
        $desktopOut = Join-Path $out 'desktop'
        Execute $testPython "-u scripts/test-windows-desktop.py --exe `"$exe`" --output `"$desktopOut`"" 0 300000
        $checks.Add('native-tray-dialogs-restart-persistence')
    }
    Uninstall 'uninstall-final'
    Check (-not (Test-Path $exe)) 'uninstalled-executable'
    Check (-not (Test-Path $shortcut)) 'removed-shortcut'
    Check ($null -eq (Registry-Value $uninstallKey 'DisplayName')) 'removed-registration'
    Check ((Test-Path $sentinel) -and (Test-Path $unknownFile)) 'uninstall-preserves-config-and-unknown-files'
    $report.status = 'passed'
    $report['desktop_status'] = $(if ($Desktop) { 'passed' } else { 'not_run' })
    # Remove only files/directories created and owned by this successful run.
    Remove-Item -LiteralPath $sentinel
    if (@(Get-ChildItem -LiteralPath $configDir -Force).Count -eq 0) { Remove-Item -LiteralPath $configDir }
    Remove-Item -LiteralPath $unknownFile
    if (@(Get-ChildItem -LiteralPath $installDir -Force).Count -eq 0) { Remove-Item -LiteralPath $installDir }
    Write-Output "Windows validation passed. Evidence: $out"
} catch {
    $report.status = 'failed'
    $report['error'] = $_.Exception.Message
    # Preserve failed state for diagnosis; never recursively delete an install or config.
    Write-Warning "Validation failed; owned test state is retained at $installDir and $out. Close the test app, then run its uninstaller before retrying."
    throw
} finally {
    if ($owned) { $report | ConvertTo-Json -Depth 6 | Set-Content (Join-Path $out 'result.json') -Encoding utf8 }
}
