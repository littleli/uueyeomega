# macOS and Windows shared-safeguard rebuild

Validation record: results and follow-ups below retain their chronology. See [current platform support](../SUPPORT.md) and the [documentation index](../INDEX.md#validation-records). Commands and evidence paths are relative to the project root unless stated otherwise.

The macOS ARM64 review app and Windows x64 GNU packages were rebuilt from the source containing the native file chooser waiting-state safeguard. Linux packages were rebuilt and verified separately in [LINUX_RELEASE_SAFEGUARD.md](LINUX_RELEASE_SAFEGUARD.md). No packages were published externally.

## Artifacts

- `dist/UuEyeOmega.app`: current ARM64 debug review build, ad-hoc signed and signature-verified; not notarized.
- `dist/UuEyeOmega-0.1.0-macos-arm64.zip` and `.zip.sha256`: distributable copy of that bundle. ZIP CRC, exact executable payload and absence of fixture/diagnostic environment were verified.
- `dist/windows/x86_64-pc-windows-gnu/UuEyeOmega-0.1.0-x86_64-pc-windows-gnu-setup.exe`: current unsigned per-user NSIS installer.
- Corresponding Windows portable ZIP and `SHA256SUMS` in the same directory.
- `dist/windows/UuEyeOmega-0.1.0-windows-validation-kit.zip` and `.zip.sha256`: refreshed kit with the current installer, scripts, guide and explicit `executed_on_windows=false` metadata.

## Native macOS results

These checks ran on macOS 27.3 ARM64 using only the isolated `local.uueyeomega.rust.native-tests` bundle with four simulated lights, fresh fixture persistence and disabled physical-light transport. Existing authorization for native System Events/AppleScript automation was used. No permission grants or desktop preference changes were performed.

`artifacts/macos-safeguard/tray-minimum/result.json` passes all 12 recorded checks:

- Native 850×620 minimum size and clamping of a 700×480 request.
- Native scroll-to-visible and lower-control geometry within the minimum window.
- Draft entered through native accessibility, retained across close/tray Open.
- Close-to-tray retains the process, selection and minimum window size.
- Real secondary tray menu Open and primary tray activation.
- Reversible return to 1180×790.
- Real tray Quit while hidden terminates the tested PID.
- Every recorded transport gate stays false. Temporary menu-overflow visibility is restored where required.

`artifacts/macos-safeguard/dialogs-3/result.json` passes all 12 recorded checks:

- Real native AppKit chooser sheets open with the waiting view visible underneath.
- The communication gate is closed while selecting files.
- Native Escape cancellation clears the pending state and creates no library.
- Controls return: a second Import and subsequent Export can be invoked.
- Import persists UTF-8 room/light metadata; native Save filename editing and folder navigation produce an identical exported metadata map.
- Quit/relaunch restores the imported light label.
- Every fixture event retains `network_allowed=false`, and the final test instance quits.

Earlier dialog attempts exposed test launch-readiness and AppleScript collection-enumeration problems; the reproducible `scripts/test-macos-dialogs.py` now waits for the native window and enumerates accessibility names individually. The passing run is `dialogs-3`; earlier incomplete runs are not counted as passes. Existing tray/minimum checks remain reproducible through `scripts/test-macos-native.py`.

The normal bundle contains no `LSEnvironment`. All file-backed Mach-O section hashes match the tested isolated bundle. Whole-file hashes intentionally differ because the bundles have different identifiers and code signatures. See `artifacts/package-safeguard/macos-payload.json`.

## Windows verification and boundary

The existing isolated Linux cross toolchain built the current x64 GNU release executable and compiled the NSIS installer. Package inspection passed ZIP CRC, x64 GUI PE structure, embedded bulb icon pixels, version resource, asInvoker/DPI manifest and absence of unbundled MinGW runtime DLL imports. The executable contains the chooser safeguard, both package hashes match `SHA256SUMS`, and validation-kit member hashes match its manifest.

This is not Windows execution. Native installer/dialog/tray/persistence/upgrade testing and the native MSVC build remain pending. The current kit is ready for that work; follow [WINDOWS_NATIVE_TEST.md](WINDOWS_NATIVE_TEST.md) on an unlocked Windows desktop.

## Other evidence and reproduction

- `artifacts/windows-safeguard-build.log`: cross-build and NSIS output.
- `artifacts/package-safeguard/result.json`: artifact hashes and validation boundaries.
- `artifacts/package-safeguard/tests.log`: all 49 workspace tests passed (10 core, 24 desktop, 15 transport).
- Both macOS bundle signatures passed strict verification. The existing debug linker unwind-table warning remains and did not prevent packaging or native execution.

Run sequentially on macOS with the existing automation permissions, closing any earlier isolated fixture app first:

```sh
CARGO_NET_OFFLINE=true python3 scripts/test-macos-native.py --output artifacts/macos-new-tray
python3 scripts/test-macos-dialogs.py --output artifacts/macos-new-dialogs
```

Each runner rebuilds the isolated app and requires a fresh evidence directory. Ordinary user configuration and physical lights remain outside these tests. Intel macOS, multi-display/HiDPI coverage, public signing/notarization and intentional physical-device writes remain separate acceptance/release work.
