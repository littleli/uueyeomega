# Historical implementation overview

This preserves the former project README as migration history. Statements about implementation status or pending work describe their original point in time. See [current platform support](../SUPPORT.md) and [the documentation index](../INDEX.md). Commands, source paths and evidence paths in this history are relative to the project root unless stated otherwise.

# UuEyeOmega — native Rust + Rune rewrite

A working first implementation of the Wails v3 migration in a separate workspace. `../UuEyeOmega` remains unchanged. This app uses Anomaly's native GPU/CPU-rendered Rune framework; no Go process, Svelte, JavaScript bridge or WebView is used at runtime.

## Run

Rust **1.99.0** is selected by `rust-toolchain.toml`. Rune and rune-kit-core share the exact revision `1363c42c1497a0cc8b4a48d333b6ef8428d38692` from https://github.com/anomalyco/rune. `Cargo.lock` pins resolved dependencies. The machine's global Rust default is unchanged.

```sh
cargo run -p uueyeomega-desktop
```

Use the same LAN as your WiZ lights and choose **Discover lights**. Automatic discovery combines broadcast with unicast probes of active private IPv4 LANs (/22 or narrower). Set an override in Library & connection if necessary. Workers perform networking and file operations outside the UI thread. Changes to settings preserve reported power. Read/write is not atomic; another controller can race the operation.

The tray offers Open and Quit. Closing keeps the app running only when a tray host is confirmed available; otherwise closing quits. If the host disappears while the app is closed to tray, its window is restored. Foreground-only network gating, a 10-second polling interval, editing guards and stale-read generation checks are implemented. An already-running UDP receive may finish after deactivation, but subsequent sends are rejected. Only explicitly starting discovery scans the LAN. Linux tray visibility depends on the desktop environment.

## Implemented

- Typed UDP transport, broadcast and subnet discovery, room-ID lookup, MAC deduplication, numeric IP sorting and scan cancellation between requests.
- Native room sidebar, list/detail selection, power switch, brightness, white temperature, color picker, numeric scene selection and effect speed.
- Missing lights retained as unreachable for the current process, including IP updates after rediscovery.
- Local metadata with canonical MAC keys, UTF-8 byte limits, bounded version-1 JSON import/export, imported labels winning, post-merge capacity checks and atomic file replacement.
- Five selectable, remembered palettes and border widths: Classic, Light pastel, Dark pastel, Neon Retro and Cyberpunk 2077. Retro includes a static grid/glow; Cyberpunk uses sharper geometry and monospaced headings. Native effects are still being visually matched to Wails.
- Native dialogs, separate Rust configuration directory (`dirs::config_dir()/UuEyeOmega-rust`), app/sidebar/tray bulb marks.

Import an export from Wails to transfer labels. The app deliberately does not write Wails' `UuEyeOmega/library.json`. Its WebView localStorage preference cannot be assumed accessible to Rune; choose the desired theme in the Rust UI. Dark pastel is the default.

## Refresh reliability

Refresh now retries a receive timeout once after 150 ms, while retaining the 700 ms deadline per attempt. It never automatically retries writes. Both failed attempts still mark the light unreachable; activity changes cancel old reads and backoff. See [the stability report](../validation/REFRESH_STABILITY.md) for the reproduced timeout, 10.5-minute CLI and 15.3-minute native results, fault-injection tests and limitations. Optional local diagnostic logging is disabled in the ordinary review bundle.

## Native testing

Native macOS controls, metadata dialogs, restart persistence and close/reopen behavior were exercised with an isolated simulated-device app. The final native follow-up also passed direct tray Open/Quit, primary activation, exact minimum-size clamping and size/draft retention. `python3 scripts/test-macos-native.py` reproduces those checks. The normal native app also discovers and refreshes the currently reachable LAN lights read-only. See [the native macOS report](../validation/NATIVE_MACOS_TEST.md) for precise results and remaining checks. Run `./scripts/package-native-tests.sh` to reproduce the isolated test app; it never enables bulb transport.

Linux installed-package testing now covers real XFCE tray menus, native Wayland under Weston, GTK import/export/cancel dialogs, and tray-host loss/restart. See [the Linux desktop report](../validation/LINUX_DESKTOP_TEST.md) for reproduction and compositor-specific limits.

macOS packaging includes the Local Network purpose description. If access fails, check Wi-Fi/subnet and the app entry in System Settings → Privacy & Security → Local Network.

## Preview and verification

A deterministic four-light/three-room scene is isolated from live network requests and metadata writes:

```sh
cargo run -p uueyeomega-desktop -- --scene demo --snap artifacts/demo.png --size 1180x1000 --settle
cargo run -p uueyeomega-desktop -- --scene demo --tree artifacts/tree.json
cargo test --workspace
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
```

Headless rendering uses Rune's CPU fallback if a GPU is unavailable. Headless previews alone are not evidence of native tray behavior. `--scene demo` also prevents preference writes and imports/exports. Rune headless CLI flags, not an external browser, drive inspection.

Read-only protocol diagnostics:

```sh
cargo run -p uueyeomega-wiz --example discover -- 192.168.0.0/24
```

## Package

On macOS, `./scripts/package-macos.sh` makes an ad-hoc-signed debug review app at `dist/UuEyeOmega.app`; pass `release` for an optimized build. It is not notarized.

Windows packaging produces a per-user NSIS installer and portable ZIP with the embedded bulb icon, version information and DPI manifest. Linux packaging produces Debian packages, portable archives and AppImages with desktop launchers and icons. A [runnable Windows validation kit](../validation/WINDOWS_NATIVE_TEST.md) is prepared for a clean Windows desktop; native Windows results are still pending. See [AppImage usage and validation](../development/APPIMAGE.md). See [packaging commands and validation](../development/PACKAGING.md) for native builds, container builds, artifacts and platform limitations. Packages are unsigned development builds.

See [progress](PROGRESS.md) and [the migration plan](MIGRATION_PLAN.md) for remaining acceptance work. GNOME 43 and KDE 6 native Wayland dialog/tray/focus checks now pass, including the ARM64 AppImage; see [Wayland validation](../validation/WAYLAND_DESKTOP_TEST.md). KDE 5.27 retains a compositor-level modality limitation; an application waiting state now blocks background controls, shortcuts and light communication while its chooser is open, without desktop configuration changes. Windows installer execution, physical x64 desktop validation, theme decorative matching and physical write verification remain open. Packaging has resumed following the refresh stability investigation.

## UI controls

Themes are selected from a five-option combobox; Library & connection remains a separate sidebar button. The light detail has a power switch and compact Save details / Apply scene buttons with intent icons. Refresh runs automatically at the existing ten-second cadence; there is no manual Refresh button. Successful light writes update the controls silently while rejected commands and failed read-back verification remain visible. The redundant local-network tagline has been removed.

## Shared rooms and supported controls

Editing Room name renames that room for every light with the same WiZ room ID. Shared labels persist and travel in exports using an optional `rooms` map; existing version-1 exports still import. Light names remain individual. The three tunable-white bulbs expose white-tone controls and presets, while the RGB bulb also exposes color controls. Discovery reads module and CCT reports; advanced scene/speed controls are collapsed by default. See [room and capability findings](../validation/ROOMS_AND_CAPABILITIES.md) for the read-only device inventory, compatibility details and limits. The switch is labelled Power; counts appear once in the sidebar, with one short update-status line in the main header.

White-tone presets use a single Warm / Neutral / Cool segmented control, selected only for an exact matching temperature. Advanced effects is a disclosure section with a persistent arrow; it expands/collapses the scene and speed controls. Both use Rune kit components with keyboard/accessibility behavior.

Before discovery, the main area shows only its header/status and one instruction to connect to the WiZ network and click Discover lights; redundant empty-state headings and the premature selection prompt are omitted.
