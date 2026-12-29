# Linux desktop integration

Validation record: results and follow-ups below retain their chronology. See [current platform support](../SUPPORT.md) and the [documentation index](../INDEX.md#validation-records). Commands and evidence paths are relative to the project root unless stated otherwise.

Follow-up: [GNOME and KDE Wayland validation](WAYLAND_DESKTOP_TEST.md) now records passing native GNOME 43 and KDE 6 protocol-specific parenting, modality, tray and activation tests. The Weston-specific limitations below describe that earlier environment; KDE 5.27 retains a separate documented modality limitation.

The installed ARM64 Debian package passed native X11 and Wayland integration checks in a disposable Debian 12 desktop environment. The successful clean run is `artifacts/linux-desktop/run-20261228T015334Z-40544/`. Its `x11/result.json`, `wayland/result.json` and `lifecycle/result.json` each record success; screenshots, service logs, application diagnostics and Wayland protocol traffic are retained beside them.

## Environment and test boundary

The existing ARM64 Podman VM hosted an isolated container with Xvfb, XFWM 4.18, XFCE Panel 4.18's real StatusNotifier tray plugin, Weston 10 nested on X11 with Pixman, and the real XDG desktop portal plus GTK file chooser backend. These are native desktop processes, not headless Rune snapshots or mocked file dialogs. No VM configuration was changed.

The X11 phase ran the installed `/usr/bin/uueyeomega` directly. The Wayland phase removed `DISPLAY` from the application environment, selected Weston's Wayland socket and activated GTK portals with `GDK_BACKEND=wayland`. Captured traffic contains `xdg_wm_base`, `wl_surface`, `set_app_id("local.uueyeomega.rust")`, native keyboard events and creation of a new toplevel after reopening. Thus the app itself did not silently fall back to X11/XWayland. The tray host was the outer XFCE panel in both phases.

All app launches set `UUEYEOMEGA_NATIVE_TEST_DIR` to a new artifact directory. This uses the existing four-light/three-room offline fixture, disables real bulb transport, and isolates metadata/preferences from the user's configuration. Traces reported `network_allowed=false` throughout. No physical lights or normal user metadata were changed.

## Completed checks

| Behavior | Result |
| --- | --- |
| Installed native app starts and renders | Passed on X11 and native Wayland, using Rune's CPU fallback |
| Tray bulb, registration and Open/Quit menu labels | Passed with the real XFCE tray host; screenshots inspected |
| Close to tray while a host is present | Passed; native close callback runs and the process stays alive |
| Select Open with a pointer in the real tray popup | Passed on X11 and Wayland; window becomes visible again |
| Quit through the exported native menu | Passed, including while the window is closed |
| Import opens a native GTK chooser and cancel returns | Passed on X11 and Wayland; cancel creates no library |
| Import from `rooms & names ž.json` | Passed; persisted fixture labels match input |
| Export to `exported rooms & names ž.json` | Passed; exported JSON matches imported metadata |
| JSON filter and suggested export filename | Present in inspected GTK dialogs |
| Tray host disappears while app is closed to tray | Passed; app restores its window rather than becoming inaccessible |
| Close without a host, including fresh no-host startup | Passed; process exits successfully |
| Tray host starts after the app | Passed; registration is detected and close-to-tray starts working |
| Core/UI/transport regression | 47 tests, formatting and strict Clippy passed |
| Windows cross-target compatibility | MSVC compile-only check passed, with resource embedding explicitly skipped; no Windows execution claim |

## Fixes

1. Tray construction can succeed on Linux even when no tray host exists. The app previously enabled background operation whenever construction succeeded; closing then left an invisible process with no way to reopen it. The app now tracks `TrayEvent::HostChanged`/`host_shown()`, enables close-to-tray only for a confirmed host, and explicitly quits on close otherwise. A window closed to tray is restored when its host disappears. Occlusion or minimization alone does not trigger restoration or steal focus.
2. The Open menu handler now synchronously consumes `Tray::take_activation_token()` and forwards a supplied token to `AppHandle::activate`, matching the existing primary tray-activation path. This corrects the missing token path for Wayland hosts that provide it. The XFCE test host does not supply Wayland tokens, so compositor-enforced token activation still needs a supporting Wayland panel/compositor test.
3. Native file dialogs had empty titles. They now explicitly identify Import or Export UuEyeOmega metadata. Both native portal workflows passed after the change.
4. Rapid app exits could interrupt the opt-in diagnostic writer while it formatted a JSON line through many small writes. It now prepares the line before writing. The harness also reads only newline-complete records and separates lifecycle launches into independent fixture directories. Diagnostics remain best-effort, not a durable audit log.

## Reproduce

From the Rust project root with an already configured container engine:

```sh
# Podman; select an existing connection without changing the default:
PODMAN_CONNECTION=YOUR_CONNECTION ./scripts/test-linux-desktop-container.sh

# Docker, including the prepared manual GitHub Actions job:
CONTAINER_ENGINE=docker ./scripts/test-linux-desktop-container.sh
```

The wrapper builds the test image, compiles and packages the current source, installs its Debian package, and runs X11, Wayland and tray-lifecycle phases. Each run gets a new directory under `artifacts/linux-desktop/run-*`. Only its own container is removed at completion/failure. Named Cargo/build caches and evidence remain. Tests use actual AT-SPI actions, GTK editable controls, native input, a real tray popup, and the app's exported D-Bus menu. They do not use Rune's virtual-dialog or inspection-socket substitutes.

`.github/workflows/packages.yml` includes a manual `linux-desktop` job for this suite. It has not been run remotely. The Docker path is prepared for that job; local execution used Podman.

## Remaining limits and observed environment warnings

- This is ARM64 desktop execution under XFCE plus nested Weston, not certification of GNOME Shell, KDE Plasma, Sway, physical x64 hardware, GPU drivers, HiDPI or multiple monitors. Linux x64 packages were rebuilt with the fixes and passed installed rendering, virtual X11 startup, desktop validation and uninstall preservation in a Debian amd64 container under emulation. Its logs are `artifacts/linux-desktop/x64-package-smoke.log`; this is distinct from the ARM64 desktop suite.
- Weston 10 in this setup advertises neither an xdg-foreign exporter nor xdg-activation. Rune consequently supplies an empty portal parent for Wayland dialogs, and the GTK backend logs that it cannot associate the picker with a parent. Import/export still complete, but attached-dialog stacking/modality and token-based focus acceptance need verification on a compositor offering those protocols. The missing protocol is visible in the captured registry globals; no local Rune fork or replacement dialog implementation was introduced to mask it.
- The restricted container has no FUSE document mount, system session manager, RealtimeKit or PipeWire service. Associated portal/session warnings were observed. Unsandboxed local-file selection and round trips worked. Flatpak/document-portal permission handoff, audio/video portals and login/logout behavior were not tested.
- Cancel was exercised on Import. Overwrite confirmation, denied file permissions, remote filesystem selections and a missing/broken portal backend remain separate negative cases. Install/enable `xdg-desktop-portal` and an appropriate file chooser backend for a real desktop; the package recommends them.
- Runtime startup, tray and file-transfer checks used simulated devices. Physical-device writes remain a separate intentional acceptance step.

## API references

The exact pinned [Rune tray implementation](https://github.com/anomalyco/rune/blob/1363c42c1497a0cc8b4a48d333b6ef8428d38692/crates/rune-shell/src/tray/handle.rs) defines host availability and menu activation-token handling. File chooser requests use the standard [XDG portal FileChooser interface](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.FileChooser.html). Weston supports the [nested compositor setup](https://pq.pages.freedesktop.org/weston/toc/running-weston.html) used here.
