# Windows and Linux packages with room-ID navigation

Validation record: results and follow-ups below retain their chronology. See [current platform support](../SUPPORT.md) and the [documentation index](../INDEX.md#validation-records). Commands and evidence paths are relative to the project root unless stated otherwise.

Version 0.1.0 local development packages were rebuilt with the room identity correction: room selection/filtering uses reported IDs, shared names remain mapped to IDs, failed enrichment preserves known IDs, and legacy label edits cannot rename unrelated identified rooms. Existing local files of the same version were replaced; nothing was published externally.

## Artifacts

- Windows x64 GNU NSIS installer and portable ZIP: `dist/windows/x86_64-pc-windows-gnu/`, with `SHA256SUMS`.
- Refreshed Windows validation kit: `dist/windows/UuEyeOmega-0.1.0-windows-validation-kit.zip`, with `.sha256`.
- Linux ARM64 Debian, portable tar and AppImage: `dist/linux/aarch64-unknown-linux-gnu/`, with `SHA256SUMS`.
- Linux x64 Debian, portable tar and AppImage: `dist/linux/x86_64-unknown-linux-gnu/`, with `SHA256SUMS`.

All formats retain the previously implemented native chooser safeguard. These are development artifacts; Windows native execution and native MSVC packaging remain pending.

## Packaged room regression

The Linux native harness now exercises room operations through the actual packaged executable, using the existing four-light/three-room fixture:

1. Import/export metadata through real native dialogs.
2. Select the RGB member of room ID 2 and rename the room to Shared office through the native Room name field and Save action.
3. Select its white-light member and verify the shared label.
4. Rename through that member to Studio, then verify the RGB member follows.
5. Filter Studio and verify both members remain while the unrelated light is excluded.
6. Check unrelated metadata and individual light names remain unchanged.
7. Quit/restart the packaged application and verify the ID-based name persists.
8. Exercise real tray Open/Quit, hidden/existing-window focus, and verify fixture transport stays disabled.

Native ARM64 KDE 5.27 runs passed all 35 checks for both formats:

- AppImage: `artifacts/wayland-desktops/run-20261228T234740Z-27578/kde5/integration/result.json`.
- Installed Debian package (`/usr/bin/uueyeomega`): `artifacts/wayland-desktops/run-20261228T234743Z-27601/kde5/integration/result.json`.

The fixture's RGB controls place Save below the initial viewport. The test driver was extended for real scrolling/keyboard traversal rather than treating an offscreen pointer action as success. Earlier incomplete test attempts are retained as failures, not counted as passes. Native GUI sessions run as isolated software-rendered ARM64 Wayland desktops; they do not establish native x64 hardware behavior. AppImage runs use its real extract-and-run mode without FUSE.

## Package checks

- `artifacts/room-release/arm64-integrity.json` verifies all ARM64 checksums, ELF architecture, identical payloads across Debian/tar/AppImage, and presence of both room-ID navigation and chooser safeguard. The actual ARM64 portable archive rendered successfully; see `arm64-portable.log` and `.png`.
- `artifacts/room-release/x86_64/integrity.json` verifies the same properties for Linux x64. `x86_64/result.json` and `x64-smoke.log` record successful Debian install/render/X11 startup, uninstall preserving configuration, AppImage payload render/X11 startup, and portable archive rendering under x64 emulation.
- The x64 AppImage filesystem was extracted and its unchanged payload executed under emulation. Native x64 AppImage runtime/FUSE and x64 Wayland desktop testing remain separate acceptance work.
- `artifacts/room-release/windows-package.json` records PE/icon/version/DPI manifest, ZIP CRC, package checksum and room-ID/safeguard payload checks. The GNU cross-build's DLL imports contain no unbundled MinGW runtime dependency. This is static verification, not execution on Windows.
- The refreshed Windows kit explicitly records `executed_on_windows=false`; all archive/member hashes and CRC were verified.
- Build/package logs and source input hashes are under `artifacts/room-release/`.

The existing source regression suite contains 54 passing tests for room identity and other application behavior; source changes since that run are limited to packaging verification/test-driver and documentation work. No physical lights or normal user configuration were changed by package testing.

## Reproduction

Use the existing package build scripts and the packaged-executable options documented in [LINUX_RELEASE_SAFEGUARD.md](LINUX_RELEASE_SAFEGUARD.md). Native runs use `scripts/test-wayland-container.sh` with `UUEYEOMEGA_TEST_BINARY` set to the AppImage or `/usr/bin/uueyeomega`; set `UUEYEOMEGA_TEST_DEB` to install a candidate first. The harness includes the room regression automatically in its KDE 5.27 full integration phase; GNOME/KDE 6 phases cover native dialog/tray/focus behavior. `scripts/test-linux-release.sh --payload-only` provides the matching-architecture x64 emulation smoke suite; `UUEYEOMEGA_RELEASE_OUTPUT` selects its evidence directory. All install/uninstall tests require disposable containers.

GNOME room-edit test extensions did not establish reliable activation of Save below the RGB viewport with that driver. Those attempts are retained as failures and are not room-edit passes. The passing packaged room-edit evidence is specifically KDE 5.27 (using native scrolling and pointer input). Standard packaged GNOME/KDE 6 dialog/tray regressions are recorded separately. No production code was changed to accommodate test input.

The rebuilt ARM64 AppImage also passed the standard GNOME 43 native dialog and tray suites and KDE 6 native dialog/tray/focus suite in `artifacts/wayland-desktops/run-20261228T235147Z-27909/`. These are dialog/tray regressions, distinct from the KDE 5.27 room-edit checks above. All final release/kit hashes are recorded in `artifacts/room-release/artifacts.json`.

The later [GNOME room-edit investigation](GNOME_ROOM_EDIT_TEST.md) resolves the earlier verification limitation. Native keyboard traversal reveals Save details; geometry-checked real pointer activation now passes the complete room-edit/filter/restart workflow in both the AppImage and installed Debian package on GNOME. The earlier failed test-driver attempts remain historical evidence and are superseded by these passes; no production package rebuild was required.
