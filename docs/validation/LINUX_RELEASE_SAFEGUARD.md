# Linux release packages with the KDE 5.27 safeguard

Validation record: results and follow-ups below retain their chronology. See [current platform support](../SUPPORT.md) and the [documentation index](../INDEX.md#validation-records). Commands and evidence paths are relative to the project root unless stated otherwise.

Both architectures' version 0.1.0 development packages were rebuilt from the safeguarded source. These local artifacts replace the earlier local files of the same version; nothing was published externally.

| Architecture | Output directory | Formats |
| --- | --- | --- |
| ARM64 | `dist/linux/aarch64-unknown-linux-gnu/` | Debian, portable tar.gz, aarch64 AppImage, SHA256SUMS |
| x64 | `dist/linux/x86_64-unknown-linux-gnu/` | Debian, portable tar.gz, x86_64 AppImage, SHA256SUMS |

## Verification

| Check | Result and boundary |
| --- | --- |
| ARM64 AppImage on KDE 5.27 | Passed actual import/export/cancel, blocked parent controls and Ctrl+W, communication gate, tray Open/Quit and hidden/existing-window focus |
| ARM64 AppImage on GNOME 43 | Passed native dialog parenting/modality, import/export/cancel, no-host close, real tray and focus |
| ARM64 AppImage on KDE 6.3 | Passed native dialog parenting/modality, import/export/cancel, real tray and focus |
| Installed ARM64 Debian package on KDE 5.27 | Passed the same safeguard, dialog and tray/focus checks using `/usr/bin/uueyeomega` |
| ARM64 portable archive | Extracted package renders successfully in offline demo mode |
| x64 Debian package under emulation | Installation, desktop-file validation, actual installed render, eight-second virtual X11 startup and uninstall preserving configuration all passed |
| x64 AppImage under emulation | Archive metadata, icons, desktop entry, keyboard data and bundled-library notices validated; unchanged extracted payload rendered and stayed running under virtual X11 |
| x64 portable archive under emulation | Extracted launcher renders successfully in offline demo mode |
| All six packages | SHA256SUMS verified; ELF architecture checked; all three formats per architecture contain an identical executable with the chooser safeguard |

ARM64 GUI tests ran native Linux processes in isolated, network-disabled nested Wayland desktops on the existing ARM64 VM. They used the four-light fixture, isolated persistence, software rendering and real native portals/tray hosts. No physical lights or normal user configuration were changed. AppImages used their real extract-and-run mode without FUSE.

x64 execution used Linux amd64 emulation on that ARM64 VM. The x64 AppImage's filesystem was extracted with `unsquashfs` and its unchanged AppRun/payload executed, because native AppImage runtime/binfmt behavior is a separate boundary. These results do not establish native x64 hardware, x64 Wayland desktop/tray behavior, GPU drivers or FUSE mounting. The x64 smoke container had no network access; all rendering/startup tests used the offline demo.

KDE 5.27 still reports `modal=false`. The safeguard blocks application controls and transport while its native chooser is pending; it does not alter KWin policy. See [the Wayland report](WAYLAND_DESKTOP_TEST.md).

## Evidence

- ARM64 AppImage suites: `artifacts/wayland-desktops/run-20261228T232208Z-24986/` — all four result files passed (KDE 5.27, GNOME dialogs, GNOME tray, KDE 6).
- Installed ARM64 Debian suite: `artifacts/wayland-desktops/run-20261228T232211Z-25013/kde5/integration/result.json`.
- Integrity records: `artifacts/linux-release-safeguard/arm64-integrity.json` and `x86_64/integrity.json`.
- x64 execution: `artifacts/linux-release-safeguard/x86_64/result.json` and `x64-smoke.log`; render images and native X11 logs sit alongside them or under `artifacts/appimage/x86_64/`.
- ARM64 portable render: `artifacts/linux-release-safeguard/arm64-portable.png` and `arm64-portable-test.log`.
- Build/package logs: `artifacts/wayland-desktops/kde527-guard/{arm64,x64}-release-build.log` and `artifacts/linux-release-safeguard/x64-package.log`.

## Reproduce packaged Wayland checks

The existing wrapper now accepts a packaged executable, an optional Debian package to install, and a desktop selection. It skips compiling a separate executable when `UUEYEOMEGA_TEST_BINARY` is set.

```sh
PODMAN_CONNECTION=YOUR_CONNECTION \
UUEYEOMEGA_SKIP_TEST_IMAGE_BUILD=1 \
UUEYEOMEGA_WAYLAND_DESKTOPS='kde5 gnome kde6' \
UUEYEOMEGA_TEST_BINARY=/work/dist/linux/aarch64-unknown-linux-gnu/UuEyeOmega-0.1.0-aarch64.AppImage \
./scripts/test-wayland-container.sh

PODMAN_CONNECTION=YOUR_CONNECTION \
UUEYEOMEGA_SKIP_TEST_IMAGE_BUILD=1 \
UUEYEOMEGA_WAYLAND_DESKTOPS=kde5 \
UUEYEOMEGA_TEST_DEB=/work/dist/linux/aarch64-unknown-linux-gnu/UuEyeOmega-0.1.0-arm64.deb \
UUEYEOMEGA_TEST_BINARY=/usr/bin/uueyeomega \
./scripts/test-wayland-container.sh
```

Remove `UUEYEOMEGA_SKIP_TEST_IMAGE_BUILD` to build the desktop images first. Desktop execution must match the package architecture. `scripts/test-linux-release.sh --payload-only` reproduces the x64 smoke inside a disposable matching-architecture image prepared by `packaging/linux/Containerfile.release-smoke`; `scripts/verify-linux-release.py` verifies all three formats' checksums, architectures and payload equality. Do not run installation/uninstallation smoke scripts on a normal workstation.
