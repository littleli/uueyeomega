# Building and running

Commands here run from the project root. Rust 1.99.0 is selected by [rust-toolchain.toml](../../rust-toolchain.toml); Cargo uses the project's toolchain without changing the machine's global default. Rune and rune-kit-core are pinned to revision `1363c42c1497a0cc8b4a48d333b6ef8428d38692`, and Cargo.lock pins resolved dependencies. Builds need access to those dependencies initially; offline builds work after they are cached.

## Prerequisites

Install Rust through rustup and a native linker/toolchain:

- macOS: Xcode Command Line Tools (`xcode-select --install`). Native-test automation additionally needs the existing Accessibility/Automation/Screen Recording permissions described in its report; ordinary source builds do not need those test permissions.
- Windows: Visual Studio C++ Build Tools and Windows SDK for the MSVC target. NSIS is additionally required for installer packaging.
- Linux: a C compiler/linker, Git and the runtime font/display libraries. The [Debian builder image](../../packaging/linux/Containerfile) is the source of the package list. Native file dialogs require the desktop's XDG portal and an appropriate backend.

For a Debian 12 development desktop, the basic build/runtime packages are:

```sh
sudo apt install build-essential pkg-config git libfontconfig1 libfreetype6 \
  libxkbcommon0 libxkbcommon-x11-0 libwayland-client0 xkb-data libx11-6 \
  libxcursor1 libxi6 libxrandr2 libxinerama1 libgl1 xdg-desktop-portal
```

Use the portal backend supplied for the desktop rather than forcing another one globally. GPU rendering is optional; Rune can use its CPU fallback. Package creation needs additional tools documented in [packaging](PACKAGING.md).

## Run and build

```sh
cargo run --locked -p uueyeomega-desktop
cargo build --locked --release -p uueyeomega-desktop
```

The executable is `target/release/uueyeomega-desktop` (with `.exe` on Windows). This is an executable build; use the [packaging scripts](PACKAGING.md) to create the app bundle, installer, desktop integration or AppImage.

## Offline UI inspection

The four-light/three-room demo suppresses physical transport and metadata/preference writes:

```sh
cargo run --locked -p uueyeomega-desktop -- --scene demo --snap artifacts/demo.png --size 1180x1000 --settle
cargo run --locked -p uueyeomega-desktop -- --scene demo --tree artifacts/tree.json
```

These are Rune tooling flags and CPU/GPU native-renderer outputs. A headless image is not evidence that native tray menus or file dialogs work. `--scene demo` also prevents import/export persistence; opt-in native fixture apps use a separate config directory and simulate devices while allowing isolated persistence. See the [native macOS report](../validation/NATIVE_MACOS_TEST.md) and [Wayland report](../validation/WAYLAND_DESKTOP_TEST.md).

The [README image](../images/main-window.png) is an offline sample-light render copied to a stable documentation asset path.

## Protocol diagnostics

Read-only discovery on an explicitly selected local subnet:

```sh
cargo run --locked -p uueyeomega-wiz --example discover -- 192.168.0.0/24
```

Use your actual subnet. This communicates with lights, unlike the offline demo. Application communication remains gated by focus/visibility; protocol workers and file operations stay off the UI thread.

Tests and style checks are listed in [CONTRIBUTING.md](../../CONTRIBUTING.md). Detailed validation commands stay with their [reports](../INDEX.md#validation-records), and the previous implementation narrative is retained as [migration history](../migration/IMPLEMENTATION_NOTES.md).
