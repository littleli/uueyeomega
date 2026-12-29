# Windows and Linux development packages

Build and format reference. Verification notes retain their historical context; see [current platform support](../SUPPORT.md) for the maintained summary and [validation records](../INDEX.md#validation-records) for evidence. Commands run from the project root.

Packaging has resumed after the refresh investigation. These are unsigned development artifacts, not published releases. The Wails project is unchanged. All local package smoke tests use `--scene demo`, which disables bulb transport and metadata/preference writes.

## Formats and current verification

| Target | Outputs | Verification |
| --- | --- | --- |
| Windows x64 GNU | NSIS per-user installer, portable ZIP, SHA256SUMS, DLL import report | Linked on Linux with MinGW; NSIS compilation and executable resource checks passed. Not executed on Windows. |
| Windows x64 MSVC | Same installer and ZIP, with static C runtime | Compile-only target check passed on macOS with resources explicitly skipped. Native build/install/render/uninstall workflow prepared, not run. |
| Linux ARM64 | `.deb`, portable `.tar.gz`, `.AppImage`, SHA256SUMS | Release ELF linked in Debian 12 ARM64; installed render, virtual X11 startup, desktop validation and uninstall preservation passed. Native XFCE/Weston tray and GTK portal checks also passed; see LINUX_DESKTOP_TEST.md. |
| Linux x64 | `.deb`, portable `.tar.gz`, `.AppImage`, SHA256SUMS | Release ELF cross-linked on ARM64; installed render, virtual X11 startup, desktop validation and uninstall preservation passed in an emulated Debian 12 amd64 container. |
| macOS ARM64 | Existing ad-hoc-signed `.app` | Prior native validation is recorded in NATIVE_MACOS_TEST.md. |

Windows ARM64 is accepted by the native packaging script but has not been built or tested. Windows x64 is the primary Windows validation target. Linux packages target Debian 12 / compatible distributions; other distributions and older glibc environments are not established by these checks. Portable tar archives still require system libraries. The separate AppImage bundles display client libraries and keyboard data while retaining host glibc/desktop-service dependencies; see [APPIMAGE.md](APPIMAGE.md).

## Build on Windows

Install Rust 1.99.0, Visual Studio C++ Build Tools with Windows SDK, and NSIS. From the project root in PowerShell:

```powershell
cargo test --locked --workspace
./scripts/package-windows.ps1
python scripts/verify-windows-package.py (Get-ChildItem dist/windows/x86_64-pc-windows-msvc/*.zip | Select-Object -First 1).FullName
```

Output: `dist/windows/x86_64-pc-windows-msvc/`. The version comes from Cargo metadata. The ZIP contains `UuEyeOmega.exe`, its icon and README. The installer writes to `%LOCALAPPDATA%\Programs\UuEyeOmega`, adds a Start Menu shortcut and an uninstall entry for the current user. It requests no elevation. Exit the running tray app before replacing it. The uninstaller removes known application files and preserves `%APPDATA%\UuEyeOmega-rust` and user exports.

Executable resources include the existing pastel bulb icon, application/version metadata, `asInvoker` execution level, per-monitor DPI awareness and long-path support. Release builds use the Windows GUI subsystem. `UUEYEOMEGA_SKIP_WINDOWS_RESOURCES=1` is available only for compile-only debug checks without a resource compiler; release packaging rejects it.

Unsigned executables may be identified as an unknown publisher by Windows. Code signing and publisher identity remain release work; no certificate or identity has been invented. No firewall rules, services, login items or automatic launches are installed. Any OS prompt for LAN access must be handled on the target machine.

## Build on Linux

Use Debian 12 or the provided container. For a native Debian build, install the packages listed in `packaging/linux/Containerfile`, then:

```sh
cargo test --locked --workspace
./scripts/package-linux.sh
```

Artifacts appear in `dist/linux/x86_64-unknown-linux-gnu/` or `dist/linux/aarch64-unknown-linux-gnu/`. Install a candidate with `sudo apt install ./path/to/package.deb`, or extract the archive and run `UuEyeOmega/AppRun`. The Debian launcher runs `uueyeomega` with application ID `local.uueyeomega.rust`; matching icons are installed at 48, 128, 256, 512 and 1024 pixels.

`dpkg-shlibdeps` derives ELF-linked dependencies. Runtime-loaded XKB and Wayland libraries are declared explicitly. XDG desktop portals/backends and Mesa Vulkan drivers are recommended for dialogs and rendering. Tray availability depends on the desktop environment. The packages add no services, autostart entries or firewall rules. Uninstallation preserves the normal `dirs::config_dir()/UuEyeOmega-rust` directory, typically `~/.config/UuEyeOmega-rust`.

Before external distribution, set `UUEYEOMEGA_MAINTAINER='Name <email>'` when invoking the Python packager; the default is a development placeholder. Finalize license and publisher metadata before publishing to a package repository.

## Container builds from macOS or Linux

An already configured Linux container engine is required. The wrappers default to Podman; `CONTAINER_ENGINE=docker` selects Docker. They build isolated images and use named Cargo/target caches, and do not configure or start a VM.

```sh
# Linux package matching the container host architecture:
./scripts/package-linux-container.sh

# Linux x64, including on an ARM64 host with amd64 container execution available:
./scripts/package-linux-x64-container.sh

# Cross-built Windows x64 GNU package:
./scripts/package-windows-container.sh
```

The x64 helper cross-compiles with a native-speed Rust compiler, then resolves Debian dependencies in an amd64 Debian container. It requires the engine to already support amd64 execution; it does not install emulation or change VM settings. The Windows helper builds with MinGW and NSIS and rejects imports of extra MinGW runtime DLLs. Its output uses `x86_64-pc-windows-gnu` in filenames, separate from the native MSVC output.

For this validation, commands explicitly used the existing Podman connection `YOUR_CONNECTION`. To reproduce on a named connection without changing your default, invoke the underlying `podman --connection NAME build/run` commands from the wrappers. Named caches are `uueyeomega-cargo`, `uueyeomega-linux-target` and `uueyeomega-windows-target`; source and artifact outputs are bind-mounted at `/work`. Container builds need network access for Rust, Debian and pinned Rune dependencies.

## Disposable Linux smoke test

Run this only inside a disposable Debian container/VM: it installs and removes the supplied application package.

```sh
podman run --rm --platform linux/arm64 \
  -e UUEYEOMEGA_DISPOSABLE_TEST_ENV=1 \
  -v "$PWD:/work" -w /work debian:bookworm-slim \
  ./scripts/smoke-linux.sh /work/dist/linux/aarch64-unknown-linux-gnu/UuEyeOmega-0.1.0-arm64.deb
```

Use `--platform linux/amd64` and the matching x64 path for the other architecture. Explicit platform selection matters when both Debian image variants are cached. The test validates the installed desktop file, renders an offline scene, keeps the installed native X11 window process alive under Xvfb for eight seconds, and verifies a configuration sentinel survives removal. A virtual X11 session does not establish actual desktop tray, Wayland, GPU, focus lifecycle, file-dialog or physical light behavior.

## CI and release gates

`.github/workflows/packages.yml` is manual (`workflow_dispatch`) and assumes this Rust directory is the repository root. It tests and packages Linux amd64 and Windows x64 MSVC, uploads development artifacts and performs installed-app checks. It has not been pushed or run remotely. The Windows job renders the isolated scene through the installed EXE and checks configuration preservation on uninstall. A separate manual `linux-desktop` job runs the installed XFCE/Weston/GTK suite and uploads evidence. Full interactive Windows testing remains required even after its job passes.

Before calling a platform complete, check real desktop launch/icon/taskbar integration, tray Open/Quit and close-to-tray, foreground-only UDP gating, slider/focus behavior, file dialogs and metadata import/export, persistence across upgrades, and a consciously scheduled physical-device write/read-back. Test real GNOME/KDE Wayland sessions separately from Xvfb. RPM, Flatpak, macOS notarization and Windows signing are not delivered by these scripts.

## Local validation record

- 47 workspace tests and strict Clippy checks pass after the Linux desktop follow-up.
- Windows GNU release linked and both ZIP/NSIS installer were produced. `verify-windows-package.py` checked ZIP integrity, x64 GUI subsystem, exact embedded bulb icon frames, version resources and manifest fields. No extra MinGW runtime DLL imports were found. No Windows runtime result is claimed.
- Linux ARM64 installed-package smoke passed on Debian 12 ARM64. Logs and offline screenshot are under `artifacts/packaging/linux-arm64-*`.
- Linux x64 installed-package smoke passed on Debian 12 amd64 under emulation in the existing ARM64 VM. Logs and offline screenshot are under `artifacts/packaging/linux-amd64-*`. This is executed x64 software testing, not validation on physical x64 hardware.
- All current deliverable checksums passed; both portable Linux archives have the expected layout and executable permissions.
- Linux smoke environments had no session D-Bus service or GPU; tray initialization correctly reported unavailable and Rune used its CPU renderer. The later desktop suite exercises real XFCE tray, GTK portal and Weston Wayland behavior; see [LINUX_DESKTOP_TEST.md](../validation/LINUX_DESKTOP_TEST.md) for results and remaining GNOME/KDE/protocol limits.

SHA256SUMS covers the three Linux deliverables per architecture and the two Windows deliverables. Checksums detect file changes; they do not establish publisher trust or signing. Build timestamps mean these packages are not claimed to be bit-for-bit reproducible.

## AppImage follow-up

AppImage is now generated alongside Debian and portable tar artifacts by default. [APPIMAGE.md](APPIMAGE.md) covers running without FUSE, bundled libraries, pinned tooling, local validation and remaining compatibility limits. The manual Linux CI job includes AppImage smoke testing; the desktop job includes AppImage X11/Wayland phases. Neither workflow has been run remotely.

## Prepared Windows native validation kit

[WINDOWS_NATIVE_TEST.md](../validation/WINDOWS_NATIVE_TEST.md) documents the runnable kit for installer/reinstall/uninstall, real Explorer tray menus, native file choosers and metadata/theme persistence. The Windows workflow calls the same runner, with interactive coverage opt-in through `windows_desktop`; no workflow or native Windows checks have run yet. The installer now aborts a failed executable deletion before removing its registration/shortcut and disallows skipped file installation. Those source-review fixes passed NSIS cross-compilation, not native runtime validation.
