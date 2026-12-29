# GNOME and KDE Wayland validation

Validation record: results and follow-ups below retain their chronology. See [current platform support](../SUPPORT.md) and the [documentation index](../INDEX.md#validation-records). Commands and evidence paths are relative to the project root unless stated otherwise.

The native GNOME 43 and KDE Plasma 6 suites passed, including the rebuilt ARM64 AppImage. A real GNOME dialog-parenting bug was fixed. KDE Plasma 5.27 has a remaining portal modality limitation, described below; it is not counted as a pass.

## Environments and evidence

All sessions ran native ARM64 Linux processes inside private, network-disabled containers on the existing ARM64 Podman VM. GNOME Shell/Mutter and KWin/Plasma were real nested Wayland compositors on Xvfb, using software rendering. The application had `DISPLAY` removed, and its captured protocol traffic confirms native Wayland surfaces rather than an XWayland fallback.

| Desktop | Portal/toolkit | Result |
| --- | --- | --- |
| GNOME Shell 43.9, Mutter 43.8 | xdg-desktop-portal 1.16.0, GNOME backend 43.1 | Dialogs and foreground activation passed |
| Same GNOME session with Ubuntu AppIndicators extension 46 | Real GNOME Shell tray host and menu | Hidden and already-open window activation, close-to-tray and Quit passed |
| Plasma/KWin 6.3.6 | KDE portal 6.3.5, Qt 6.8.2 | Dialogs, tray menus and both activation cases passed |
| Plasma/KWin 5.27.5 | KDE portal 5.27.5, Qt 5.15.8 | Parenting/positioning and hidden-window tray Open/Quit passed; modality failed |

The clean reproducible suite is `artifacts/wayland-desktops/run-20261228T215413Z-16627/`. Its `gnome/dialogs/result.json`, `gnome/tray/result.json` and `kde6/integration/result.json` all report success. Screenshots, exact package versions, passive compositor snapshots, application diagnostics, session logs and native Wayland traces are retained alongside them.

The final rebuilt release AppImage independently passed full GNOME and KDE 6 suites:

- `artifacts/wayland-desktops/gnome/appimage-final/result.json`
- `artifacts/wayland-desktops/kde6/appimage-final/result.json`

Those AppImage runs use the runtime's extract-and-run mode because the private container has no FUSE mount. The tests identify the application through the launcher's actual descendant process IDs. They exercise the packaged payload, bundled Wayland libraries, and normal portal/tray integrations.

All fixture launches set `UUEYEOMEGA_NATIVE_TEST_DIR` to a new directory. Four simulated lights in three rooms are used, persistence is isolated, and every recorded transport gate is false. No physical lights or normal user configuration were changed.

## What the suites verify

- Import and Export create a real native chooser with a transient parent matching the exact main window.
- Dialog geometry overlaps the parent, and the compositor marks the dialog modal.
- Clicking an exposed part of the parent redirects focus to the chooser. This verifies behavior, not merely a portal option or an accessibility callback.
- Cancel returns compositor focus to the parent and creates no library. Import persists UTF-8 room/light metadata, and Export produces matching metadata. The GNOME harness uses actual keyboard selection; KDE uses the real chooser's editable filename and action interfaces.
- With a tray host, closing hides the main window while its process remains alive. The real shell tray popup's Open and Quit entries are selected using native input. Qt popup selection uses keyboard input after opening the actual icon's context menu.
- A separate GTK Wayland application takes focus before tray Open. The restored window receives compositor focus and native keyboard focus. A second check switches to the peer with native Alt-Tab and selects Open for the already-existing UuEyeOmega window, so new-window auto-focus cannot substitute for correct activation.
- GNOME and KDE 6 traces contain actual host-provided activation tokens passed to `xdg_activation_v1.activate`, followed by observed focus. No synthetic tokens, compositor activation scripts or disabled focus protections are used.
- Without a GNOME tray extension, close exits cleanly instead of leaving an inaccessible process.

The GNOME observer extension and KWin scripts only read window/focus state. They expose no activation/control operation. Snapshots are written atomically. The nested GNOME desktop disables hot corners to avoid accidental Overview toggles when the outer pointer enters the test surface; normal focus policy is retained.

## Compatibility fix

Pinned Rune binds only `zxdg_exporter_v2`. Mutter 43 advertises `zxdg_exporter_v1`, so the original portal request supplied an empty parent string and the native chooser had no transient parent. Baseline evidence is retained under `artifacts/wayland-desktops/gnome/stock/`.

The application now uses a narrow, local `rune-host` patch: prefer the existing v2 exporter and fall back to v1. The existing per-window export, focus and destruction lifecycle is preserved. GNOME now uses v1; KDE continues using v2. Both paths passed actual native dialog tests. Other Rune dependencies stay pinned to `1363c42c1497a0cc8b4a48d333b6ef8428d38692`.

Only the host crate is vendored; the change is in `vendor/rune-host/src/platform/wayland/foreign/wire.rs`, plus the generated v1 protocol binding. `vendor/rune-host/UPSTREAM.md` records provenance, upstream MIT license, protocol source/hash, manifest normalization and removal instructions. Cargo's shared checkout was not modified. The official [portal window identifier documentation](https://flatpak.github.io/xdg-desktop-portal/docs/window-identifiers.html) explains why the exported handle is needed for cross-process parenting.

## KDE 5.27 compatibility boundary

The legacy KDE portal correctly attaches and centers its chooser after the fix, but KWin reports `modal=false`, and clicking the parent can take focus away from the chooser. The strict test deliberately fails at `parent-pointer-input-redirected-to-modal`; see `artifacts/wayland-desktops/kde/patched-3/result.json` and `import-open.json`. Its real tray Open/Quit test passed separately in `kde/tray-3/`.

This behavior is not hidden with compositor rules, forced activation or replacement dialogs. The same application and test pass with KDE portal 6.3.5 / Qt 6.8.2 / KWin 6.3.6, including actual input redirection. KDE 5.27 remains a known limitation; full file-dialog modality acceptance currently requires the tested KDE 6 stack or GNOME backend. Updating the desktop/portal stack is an environment decision, not an automatic application action.

## Reproduce

From the Rust project root, with an existing configured container engine:

```sh
PODMAN_CONNECTION=YOUR_CONNECTION ./scripts/test-wayland-container.sh
# Or:
CONTAINER_ENGINE=docker ./scripts/test-wayland-container.sh
```

The wrapper builds the images and native binary, starts fresh private GNOME/KDE 6 containers, runs the checks, retains evidence under a unique `artifacts/wayland-desktops/run-*` directory, and removes only its own containers. Set `UUEYEOMEGA_SKIP_TEST_IMAGE_BUILD=1` to reuse previously built images. Cargo/build volumes are retained. The wrapper was executed locally with Podman; Docker support is prepared but not executed here.

The KDE session includes normal `XDG_MENU_PREFIX=plasma-` service discovery and `kbuildsycoca6` initialization. Without the standard service lookup, this minimal session did not identify Plasma as a privileged activation-token requester, returning `not-granted-666`. Correcting the session produced real `kwin-*` tokens; KWin's [activation policy](https://github.com/KDE/kwin/blob/Plasma/6.3/src/xdgactivationv1.cpp) remains enabled. KWin's executable capability is removed only inside the private image so it can run in a rootless container; no host capability or VM setting is changed.

The individual harness supports `gnome`, `kde --kde-version 6`, or legacy `kde --kde-version 5`, with `--binary`, `--tray`, `--tray-only` and a fresh `--output`. It refuses to run without `UUEYEOMEGA_DISPOSABLE_TEST_ENV=1` and requires the private session/observer setup from the session scripts. Legacy KDE modality failures remain strict failures.

## Build and regression results

- All 47 workspace tests, formatting and strict Clippy passed on macOS. Transport tests required permission to bind loopback sockets.
- macOS review bundle rebuilt and signed ad hoc. The existing debug linker unwind-table warning remains; native macOS UI was not rerun for this Linux-only protocol patch.
- Windows MSVC cross-target compile check passed with resources explicitly skipped. This is not Windows execution or an updated Windows installer.
- Linux ARM64 and x64 Debian, portable tar and AppImage artifacts rebuilt, with regenerated checksums. x64 builds were cross-compiled; GNOME/KDE desktop execution was ARM64 only.

These nested, single-monitor, 100% scale, root-in-container sessions do not certify GPU drivers, HiDPI, multiple monitors, physical x64 hardware, a full login/logout session, FUSE/document-portal permission handoff or every distribution version. Windows native validation remains pending. Earlier XFCE/Weston coverage remains documented in `LINUX_DESKTOP_TEST.md`.

## KDE 5.27 application-side safeguard

A follow-up removes the need to upgrade the desktop just to protect application controls while choosing a file. UuEyeOmega now enters a dedicated waiting view for the lifetime of every native file request. The light controls, metadata editors, navigation and import/export actions are unmounted; application keyboard shortcuts are suppressed. Light communication is disabled even if the compositor returns focus to the parent, queued edits are cancelled, and refresh cannot start while selection is pending. Cancel, success and error callbacks clear the waiting state, restoring the existing view and activity gate according to actual visibility/focus.

This is application-enforced interaction blocking, not a change to KWin's native modality/stacking policy. KDE 5.27 still reports `modal=false` and may focus the parent, which now displays only “File selection in progress.” No portal configuration, window rules, environment overrides for the production app, forced activation or replacement file chooser is installed. GNOME/KDE 6 retain their native chooser behavior.

The pinned Rune portal already explicitly sends `modal=true`. KDE's [5.27 FileChooser implementation](https://github.com/KDE/xdg-desktop-portal-kde/blob/Plasma/5.27/src/filechooser.cpp) reads that option and calls `setModal`; toggling the request option therefore cannot resolve the observed cross-process behavior. The application cannot set the portal process's Wayland surface state directly. The safeguard addresses the functional problem without claiming compositor-level modality has been repaired.

Native KDE 5.27 evidence: `artifacts/wayland-desktops/kde527-guard/run-5/result.json` passes 23 checks, including clicks on the exposed parent during both import and export, hidden background actions, blocked Ctrl+W, closed communication gate, cancel recovery, UTF-8 metadata import and export round trip. All three native modal flags remain false in the recorded result. The harness requires explicit `--application-modality` for this acceptance mode; ordinary strict native-modality checks still fail on KDE 5.27. Example after starting the private KDE session/observer:

```sh
python3 scripts/test-wayland-integration.py kde --application-modality \
  --binary /work/dist/build-input/kde527-guard/uueyeomega \
  --output /work/artifacts/wayland-desktops/kde527-guard/new-run
```

Two regression tests cover transport gating across focus changes and restoration/unmounting of the actual view tree. The suite now contains 49 tests (10 core, 15 transport, 24 desktop). Formatting and strict Clippy pass. Native fixture tests use simulated devices with no physical writes. The updated native Linux test executable is in `dist/build-input/kde527-guard/uueyeomega`; previously published/local release packages have not been regenerated for this follow-up.

Fresh GNOME 43 and KDE 6 regression suites also passed with the safeguard in `artifacts/wayland-desktops/run-20261228T231351Z-23316/`. Native modality flags remain true on those desktops, and hidden/existing-window tray activation still passes. The native harness now translates Rune's Wayland-local accessibility bounds through observed compositor geometry when sending real pointer input; chooser confirmation still uses the real portal UI. These follow-up runs use the rebuilt native executable, not regenerated release archives.

The subsequent [Linux release rebuild](LINUX_RELEASE_SAFEGUARD.md) supersedes the earlier unregenerated-package note: both architectures' Debian/tar/AppImage artifacts now include the safeguard, with packaged ARM64 desktop suites and x64 emulated smoke checks completed.
