# Linux AppImage artifacts

Build and format reference. Verification notes retain their historical context; see [current platform support](../SUPPORT.md) for the maintained summary and [validation records](../INDEX.md#validation-records) for evidence. Commands run from the project root.

Linux packaging now creates three artifacts per architecture: `.deb`, portable `.tar.gz`, and a type-2 `.AppImage`, all covered by the same `SHA256SUMS`. Existing formats remain available. No application source or metadata format changed for this packaging addition.

## Run

Choose `x86_64` for an ordinary 64-bit Intel/AMD Linux desktop or `aarch64` for ARM64:

```sh
chmod +x UuEyeOmega-0.1.0-x86_64.AppImage
./UuEyeOmega-0.1.0-x86_64.AppImage
```

If FUSE mounting is unavailable, the runtime also supports:

```sh
./UuEyeOmega-0.1.0-x86_64.AppImage --appimage-extract-and-run
```

No package installation or administrator access is required. The app keeps using the normal `UuEyeOmega-rust` configuration directory, typically `~/.config/UuEyeOmega-rust`. Moving the AppImage does not automatically move names/rooms/preferences; use the existing local JSON export/import for metadata transfer.

The image bundles Rune's runtime-loaded X11/XCB, Wayland and XKB client libraries, their non-glibc dependencies, keyboard data, the existing bulb icons, desktop entry and bundled-library copyright notices/common license texts. It uses host glibc and the ELF loader. GPU drivers remain optional host components; CPU fallback is available. The desktop supplies D-Bus, the tray host and XDG file chooser portal/backend. An AppImage does not install these desktop services or add autostart/firewall settings.

Builds use Debian 12. Compatibility with older distributions, musl-based distributions, every GPU driver or every desktop environment is not established by these artifacts. These remain unsigned development packages; no automatic update server/channel is configured and nothing has been published externally.

## Build

Use the existing native or container packaging commands from [PACKAGING.md](PACKAGING.md). AppImage generation is part of `scripts/package-linux.py` by default, so CI's Linux artifact upload includes it automatically. `--appimage-only` rebuilds that format while retaining any existing Debian/tar files in the checksum manifest.

```sh
# Native matching-architecture Debian environment, with packaging prerequisites:
./scripts/package-linux.sh

# Linux artifact matching the configured container host architecture:
./scripts/package-linux-container.sh

# Linux x64, including cross-compilation on ARM with existing amd64 execution:
./scripts/package-linux-x64-container.sh
```

The added native prerequisites are `ca-certificates`, `squashfs-tools`, `file`, `xkb-data` and the display client libraries listed in `packaging/linux/Containerfile`. Library lookup and dependency collection run in the same architecture as the payload. Dependencies loaded with `dlopen` are included explicitly rather than relying solely on `ldd`.

`scripts/appimage.py` uses official AppImage tooling/runtime assets pinned by GitHub asset ID and SHA-256 in `packaging/linux/appimage/tools.json`. Cached files are verified again before use; mismatch or missing assets fail packaging. The build downloads them on first use into ignored `dist/appimage-tools`, or `UUEYEOMEGA_APPIMAGE_CACHE` if set. The runtime file is supplied explicitly to appimagetool, preventing an implicit runtime update/download. To update tooling, deliberately update the asset IDs and digests together after checking the official release.

The verified tool AppImage is extracted with `unsquashfs`, then its unchanged `AppRun` is executed. This avoids requiring FUSE during packaging and supports existing emulator registrations that accept normal ELF binaries but reject the AppImage `AI` marker. No binfmt or VM configuration is changed. The resulting application artifact retains the normal type-2 AppImage marker/runtime. Build-container extended filesystem attributes are excluded, avoiding embedded SELinux labels and extraction errors on other filesystems.

## Validation

`scripts/smoke-appimage.sh PATH` checks type-2 extraction, the desktop entry, icon, internal symlinks, bundled libraries/notices and keyboard data, renders the isolated offline scene through the actual AppImage runtime, and starts the native X11 host under Xvfb. It requires Python, `desktop-file-utils`, Xvfb and xauth. It neither installs the app nor changes lights.

```sh
./scripts/smoke-appimage.sh /absolute/path/UuEyeOmega-0.1.0-aarch64.AppImage
```

For an emulator whose binfmt registration rejects the AppImage header, append `--payload-only`; this extracts with `unsquashfs` and runs the unchanged `AppRun`/application payload. That is explicitly a payload test, not a test of direct runtime execution or FUSE mounting.

The manual Linux CI job now smoke-tests the AppImage and uploads its evidence. The repeatable desktop suite also tests the AppImage's real tray menus and GTK import/export/cancel dialogs on X11 and native Weston Wayland via extract-and-run. Use `scripts/test-linux-desktop-container.sh`; the extra phases write `appimage-x11` and `appimage-wayland` evidence. The native harness accepts `--app-name` when the launcher filename differs from the payload's accessibility name.

Local validation in this iteration:

- ARM64 AppImage: built successfully; actual runtime extraction/extract-and-run, offline render and native X11 startup passed in clean Debian with host XKB/Wayland client libraries absent.
- ARM64 AppImage: real XFCE tray Open/Quit, close/reopen, GTK cancel/import/export with Unicode filenames, and native Weston Wayland passed. Desktop container networking was disabled. The final label-free artifact also repeated runtime smoke and native Wayland checks successfully (`arm64-smoke-final.log`, `desktop/wayland-final/result.json`). Evidence: `artifacts/appimage/desktop/{x11,wayland}/result.json` plus screenshots/protocol/service logs.
- Linux x64 AppImage: built successfully; filesystem/icon/library/notice checks, offline rendering and X11 startup passed in clean Debian amd64 under emulation, with host XKB/Wayland client libraries absent. Evidence is `artifacts/appimage/x64-smoke-final.log`. The ARM VM's existing binfmt registration rejects the type-2 launcher header, so this is payload-only execution, not a native x64 runtime/FUSE test.
- FUSE mounting itself is not tested because the VM/container has no usable FUSE device. The previously documented Weston/GNOME/KDE integration limits still apply; see [LINUX_DESKTOP_TEST.md](../validation/LINUX_DESKTOP_TEST.md).

The updated workflow is prepared locally and has not run remotely. AppStream catalogue metadata and publisher signing remain separate distribution work; appimagetool's optional AppStream warning does not prevent generation or execution.

## References

The layout follows the official [manual AppImage packaging guide](https://docs.appimage.org/packaging-guide/manual.html). The official [FUSE troubleshooting guide](https://docs.appimage.org/user-guide/troubleshooting/fuse.html) documents extract-and-run. The builder uses assets from [AppImage/appimagetool](https://github.com/AppImage/appimagetool/releases/tag/continuous) and [AppImage/type2-runtime](https://github.com/AppImage/type2-runtime/releases/tag/continuous).

## GNOME and KDE Wayland follow-up

The rebuilt ARM64 AppImage passed native GNOME 43 and KDE 6 portal import/export, actual modality and parent-focus restoration, real tray Open/Quit, and token activation of hidden and already-open windows. These tests used extract-and-run in isolated offline desktop containers. See [the Wayland report](../validation/WAYLAND_DESKTOP_TEST.md) for exact versions, evidence, the narrow Rune host compatibility patch and the remaining KDE 5.27 modality limitation. Linux x64 artifacts were rebuilt but were not executed in these ARM64 Wayland desktop sessions.

Both architectures' AppImages have now been rebuilt with the KDE 5.27 application-side safeguard. See [the release verification report](../validation/LINUX_RELEASE_SAFEGUARD.md) for native ARM64 packaged desktop results, x64 emulation boundaries, identical-payload checks and evidence.

Both AppImage architectures were rebuilt again with ID-based room navigation and lookup-failure retention. See [ROOM_ID_RELEASE.md](../validation/ROOM_ID_RELEASE.md) for packaged room-renaming/filter/restart checks, format payload equality and x64 emulation boundaries.
