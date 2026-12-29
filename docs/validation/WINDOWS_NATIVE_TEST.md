# Windows native validation kit — prepared, not executed

Validation record: results and follow-ups below retain their chronology. See [current platform support](../SUPPORT.md) and the [documentation index](../INDEX.md#validation-records). Commands and evidence paths are relative to the project root unless stated otherwise.

There is no Windows runtime available in the current macOS session. The user selected preparation of a runnable validation kit. No Windows installer, tray, dialog or persistence result is claimed from the local checks below.

## Ready-to-run bundle

`dist/windows/UuEyeOmega-0.1.0-windows-validation-kit.zip` contains the freshly cross-built x64 GNU NSIS installer, the PowerShell runner, native UI Automation script, pinned Python requirements, this guide and local-check status. It does not contain a Windows VM or the full Rust source/toolchain. Its archive checksum is in `dist/windows/UuEyeOmega-0.1.0-windows-validation-kit.zip.sha256`.

Use a clean Windows 10/11 x64 test account or Windows Sandbox. The runner refuses an existing UuEyeOmega installation, registration, Start Menu directory or normal configuration directory. It installs to a unique path under `%LOCALAPPDATA%`, checks its current-user registration, and never requires elevation. Keep the desktop unlocked with Explorer running; an English Windows desktop at 1440×1000 or larger and 100% scaling is recommended for the UI locators and visible controls.

Prerequisites:

- PowerShell **7+** (`pwsh`). The runner intentionally does not target Windows PowerShell 5.1.
- Python **3.11 or 3.12** for `-Desktop`; the runner creates a private virtual environment and installs the pinned dependencies. This step needs access to PyPI. The app itself uses the existing offline fixture during all tests.
- A trusted local copy of the kit/installer. These development executables are unsigned; normal Windows publisher/download prompts may require handling before automation can run.

Extract the bundle, open a non-elevated terminal at its root, then run:

```powershell
pwsh -NoLogo -NoProfile -File .\scripts\test-windows-native.ps1 `
  -Installer .\dist\windows\x86_64-pc-windows-gnu\UuEyeOmega-0.1.0-x86_64-pc-windows-gnu-setup.exe `
  -Desktop
```

Without `-Desktop`, the runner executes installer and offline rendering checks only. Its result explicitly says `desktop_status: not_run`; that is not tray/dialog acceptance.

For a native MSVC build from the full source checkout, install the project's Rust toolchain, Visual Studio C++ Build Tools/Windows SDK and NSIS, then:

```powershell
pwsh -File .\scripts\package-windows.ps1
pwsh -File .\scripts\test-windows-native.ps1 `
  -Installer .\dist\windows\x86_64-pc-windows-msvc\UuEyeOmega-0.1.0-x86_64-pc-windows-msvc-setup.exe `
  -Desktop
```

## Automated coverage

The PowerShell runner checks:

1. Silent per-user installation to a unique path containing spaces, registered install directory/uninstaller, and a valid Start Menu shortcut target.
2. Offline rendering through the installed EXE. `--scene demo` disables light transport and preference writes.
3. Reinstallation preserving a user-config sentinel and an unknown file in the install directory.
4. A deterministic delete lock on the installed EXE: silent uninstall must return code 2 while preserving executable, registration and shortcut.
5. Optional interactive suite described below.
6. Successful uninstall after releasing the lock, removal of executable/shortcut/registration, preservation of configuration and unknown files. Only run-owned files are removed afterward; failed state is kept for diagnosis.

The `-Desktop` suite launches the installed executable with `UUEYEOMEGA_NATIVE_TEST_DIR` pointing at an isolated fixture directory. All light transport stays disabled. It uses actual Windows UI Automation and pointer input to check:

- Native Import dialog and cancellation without creating metadata.
- Two imports to the same metadata path, covering replacement of an existing file on Windows.
- Unicode/spaced filename import/export and JSON round trip.
- Theme persistence, then restart restoring the light label and theme in the native UI, followed by another export for content comparison.
- Closing to tray, finding the real Explorer icon (including overflow), opening its actual popup menu, choosing Open and Quit, and Quit while the app window is hidden.

There are no virtual file dialogs, synthetic tray-callback messages or direct writes to the app's metadata/theme files to simulate those UI operations. Failure to find a tray icon, common dialog, control or persisted result fails the test rather than silently skipping it. Windows shell variations may need locator adjustments when first run; the prepared scripts have not yet been executed there.

## Evidence and failure recovery

Each run writes `artifacts/windows-native/run-GUID/result.json`. The desktop phase adds screenshots, application/lifecycle logs, fixture metadata, exports and its own `desktop/result.json`. On failure it tries to capture UIA trees for the app's top-level windows. Dependency-install output goes to `pip.log`. The private Python environment is under that run's `.venv` and is excluded from CI evidence uploads.

A successful run removes its registration, installed app files and owned sentinel; fixture exports/evidence remain. An unknown file is deliberately retained during uninstall to prove that deletion is not recursive, then removed by the successful runner. On failure, review the printed install/evidence paths, quit the test app, and use that installation's uninstaller before retrying. Do not delete another installation or recursively remove the normal configuration directory to bypass the preflight. A fresh clean test account is the easiest reset.

The runner copies the uninstaller to its evidence directory and invokes it with a final unquoted `_?=INSTALLDIR` parameter. This prevents NSIS's usual asynchronous self-copy launcher from hiding the child exit status, while allowing the original installed uninstaller to be removed. It does not stop or kill Explorer. Only test-owned processes are terminated on timeout/failure.

## Installer review fixes

The original uninstall section ignored `Delete` errors and removed shortcuts/registration even if Windows refused deletion of a running/locked executable. It now checks deletion before changing registration or shortcuts, offers Retry/Cancel interactively, and aborts silent uninstall with code 2. Installation no longer offers Skip for an executable write failure and checks file/uninstaller creation before proceeding. No app process is forcibly killed.

These are fixes found by source review against documented NSIS behavior, not a claim that the original failure or fix has been reproduced on Windows. The kit's lock regression is ready to verify it there.

## CI and manual acceptance

The manual `Desktop packages` workflow now calls the same native runner on Windows. Its `windows_desktop` boolean defaults to false. Enable it only on a runner with a usable unlocked Explorer session; hosted runner UI availability is not guaranteed. Default runs do not claim tray/dialog coverage. The workflow has not been submitted to or executed by a remote repository.

After automated tests pass, manually check:

- Installer wizard pages, Cancel and visible Retry behavior while the app is running.
- Taskbar/window/tray bulb icons; scaling and keyboard navigation on the target Windows version.
- Metadata/theme retention through a real version upgrade.
- File-dialog overwrite confirmation and denied-write errors.
- Foreground/minimize networking behavior with simulated peers, and a separately scheduled physical-light test if required.
- Optional Explorer restart recovery on a disposable desktop; the suite deliberately does not restart the user's shell.

## Local verification performed

- Current Windows GNU release cross-build and NSIS installer compilation passed on Linux.
- Packaged executable resource verification passed: x64 GUI PE, embedded bulb icon, version and asInvoker/DPI manifest; no extra MinGW runtime DLL imports.
- PowerShell scripts parsed with checksum-verified official PowerShell 7.7.1 on macOS. This is syntax validation, not Windows execution.
- Python syntax compilation and CLI help passed; relevant pywinauto wrapper APIs were checked against its pinned distribution source. Workflow YAML parsed.
- No native Windows checks have run. `LOCAL_VALIDATION.json` in the bundle records that distinction.

References: [NSIS Delete error behavior](https://nsis.sourceforge.io/Reference/Delete), [AllowSkipFiles](https://nsis.sourceforge.io/Reference/AllowSkipFiles), [NSIS exit-status/self-copy caveat](https://nsis.sourceforge.io/Docs/AppendixD.html), and [Microsoft Windows UI Automation overview](https://learn.microsoft.com/en-us/windows/win32/winauto/uiauto-uiautomationoverview).

## Latest shared-safeguard rebuild

The Windows x64 GNU executable, NSIS installer, portable ZIP and validation kit were rebuilt with the shared native-file-dialog waiting state. PE/resource checks, safeguard-payload inspection, archive CRC and package/kit checksums passed. This remains a cross-build and static package verification; no Windows execution is claimed. Native MSVC packaging and the unlocked-desktop validation suite remain pending. See [the macOS/Windows rebuild report](MACOS_WINDOWS_SAFEGUARD.md).

## Room-ID correction rebuild

The x64 GNU installer, portable ZIP and validation kit were subsequently rebuilt with typed room-ID navigation and preservation of known IDs after failed enrichment. Package/resource/checksum and room-ID payload inspection passed. Windows native execution remains pending; this rebuild does not close that gate. See ROOM_ID_RELEASE.md in the source documentation for the corresponding Linux packaged-app evidence.
