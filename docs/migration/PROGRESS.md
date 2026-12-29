# Rewrite implementation progress

Migration record and acceptance baseline. See [current platform support](../SUPPORT.md) for the maintained status and the [documentation index](../INDEX.md) for current guides. Source paths and commands below are relative to the project root unless stated otherwise.

## Framework decision

Confirmed by user: anomalyco/rune (native UI toolkit), not rune-rs. Pinned to `1363c42c1497a0cc8b4a48d333b6ef8428d38692`. Rust 1.99 is required by that revision and selected per-project. Upstream instructions used: `skills/rune/SKILL.md`, `examples/hello`, background/tray example, and source/API indexes at the pinned checkout. Rune dependencies share URL and revision, with the documented local rune-host Wayland compatibility patch described in WAYLAND_DESKTOP_TEST.md.

## Implemented in this iteration

- `crates/core`: serialized light/metadata models, typed commands and bounds, stable theme IDs, activity/generation policy, canonical MACs, version-1 import/merge/export and atomic file replacement.
- `crates/wiz`: gated IPv4 UDP request/response transport, 700ms deadline, broadcast, max-64 probe workers, interface/subnet discovery, cancellation before requests, system room IDs, read-back and ack-only outcome distinction.
- `crates/desktop`: native Rune view tree and widgets, worker/event channel, generation-guarded polling, list/detail/rooms, power/sliders/color picker/numeric scene field, native file dialogs and metadata editor, five persisted palettes, app/sidebar/tray icon and Open/Quit behavior.
- Offline demo scene uses four simulated lights in three rooms. It suppresses live transport and preference/metadata writes.
- A queued edit during refresh is invalidated on selection changes or deactivation, avoiding accidental delivery to a different selected light.
- macOS review bundles, Windows per-user installer/portable ZIP, and Linux Debian/portable packages. These are unsigned development artifacts.

## Native macOS follow-up

See [NATIVE_MACOS_TEST.md](../validation/NATIVE_MACOS_TEST.md) for native control, lifecycle, dialog, restart and live read-only results, fixes, and specific unverified cases. Normal native discovery now matches the CLI after correcting macOS packaging. No physical write tests were performed.

## Refresh stability follow-up

[REFRESH_STABILITY.md](../validation/REFRESH_STABILITY.md) records two reproduced 700 ms timeout failures, bounded refresh-only retries, activity-epoch cancellation, and completed CLI/native soak results. The native app completed 372 uninterrupted reads over 15.3 minutes with no failures, including a native-only interval. Fault injection verifies actual dropped-reply recovery; live post-fix runs had no misses to recover. Temporary diagnostic logging is disabled in the review bundle. Windows/Linux packaging resumed after this investigation; see [PACKAGING.md](../development/PACKAGING.md).

## Evidence

- macOS native build and ad-hoc-signed `.app` bundle passed signature verification. Debug linking reports Rune's large unwind-table warning; the build succeeds.
- Cross-target `cargo check --workspace` passed for `x86_64-pc-windows-msvc` and `x86_64-unknown-linux-gnu`. These are compile checks, not linked Windows/Linux packages or native runtime tests.
- 47 tests pass (10 core/model/storage, 15 transport, 22 controller/headless UI), along with formatting and strict Clippy checks.
- Screenshots for all five palettes and settings are in `artifacts/`; the dark-pastel, Retro, Cyberpunk and settings renders were visually inspected.

- Core/protocol tests cover safe off-state settings, unknown power refusal, rejected writes, ack-only results, inactive transport, /31 and /32 subnets, metadata compatibility and merged-size limits.
- Controller tests cover stale reads, queued-write selection/activity changes and unrelated theme error events.
- Headless Rune runtime test selects a light from the native list and finds its slider.
- CPU-rendered preview inspected using the Rune executable, without a WebView.
- Read-only live Rust discovery found `.45`, `.157` and `.206` on `192.168.0.0/24` with three room IDs. The previously seen `.66` did not answer; the existing Go CLI independently timed out at that address too. No physical setting changes were sent.

## Open acceptance gates

- macOS direct tray-menu, close-button, minimum-size and size/draft-retention checks now pass natively; see NATIVE_MACOS_TEST.md. Windows execution remains unverified. Linux XFCE/Weston coverage is complemented by passing GNOME 43 and KDE 6 Wayland dialog/tray/activation suites; KDE 5.27 modality and the documented hardware/session limits remain.
- Fine visual matching remains: Retro now has a native static grid/glow and Cyberpunk has sharper geometry and monospaced headings; these are native equivalents rather than pixel-identical CSS output.
- Refine compact layouts and keyboard/accessibility behavior for picker, scene fields and file dialogs; extend scripted input tests.
- Run the prepared Windows MSVC build/install/render/uninstall workflow on Windows. Verify Windows atomic replacement, tray menus, native file dialogs and desktop-session behavior; consider additional Linux formats only after these gates pass.
- Verify real-device writes only as a separate intentional test; simulation tests cover wire behavior without changing lights.
- Audit all migration checklist rows before claiming complete parity. No automatic external sync, scene-name catalogue or device capability database is introduced.

## UI simplification follow-up

Power is now an accessible switch. Theme selection uses a field-style combobox containing only the five themes, with Library & connection separate. Save details and Apply scene use compact icon-and-text buttons. Removed the manual Refresh control, the Local network / No cloud tagline and routine successful-write text; automatic polling, read-back verification and error reporting remain. Headless interaction tests cover switch toggling, dropdown selection, compact action widths and absence of Refresh. Native offline testing confirmed theme popup contents and selection, separate settings navigation and switch state changes. No real lights were changed.

## Shared-room and capability follow-up

[ROOMS_AND_CAPABILITIES.md](../validation/ROOMS_AND_CAPABILITIES.md) records the current four-device inventory and ranges, shared room-label persistence and native two-light rename verification. Controls now follow RGB/tunable-white capabilities, the main header is concise, and Turn on/off switch contrast is tested in all themes. Real-device checks were read-only; room-rename and switch tests used the isolated native fixture.

## Segmented presets and effects disclosure

Replaced separate preset buttons with Rune SegmentedControl and the effects toggle with Rune Collapsible. Exact preset temperatures drive selection; custom slider values remain unselected. Headless regression covers choosing a preset and opening/closing scene controls. Native offline verification selected Cool (6500 K) and expanded/collapsed Advanced effects successfully. No physical lights were changed.

## Windows and Linux packaging follow-up

[PACKAGING.md](../development/PACKAGING.md) records artifacts, commands and verification boundaries. Windows releases embed the existing bulb ICO, version resources and a per-user/DPI-aware manifest, and use the GUI subsystem. MSVC builds select the static C runtime. NSIS installs for the current user, creates a Start Menu entry and preserves user metadata on removal. Linux packages install a matching desktop ID, launcher and multiple icon sizes; Debian dependency metadata comes from the actual ELF in a matching-architecture environment.

A release-only issue was caught during installed Linux testing: Rune omits headless snapshot flags without its `tooling` feature in optimized builds. The desktop dependency now explicitly enables that feature so installed release smoke tests can run the isolated demo scene.

The manual GitHub Actions workflow builds Windows MSVC and Linux amd64 packages, runs tests, and checks installation/rendering/removal in disposable runners. It has not been submitted to a remote repository or executed. Local cross-built Windows artifacts passed PE resource checks; this does not establish Windows runtime behavior. Linux ARM64 and x64 packages both passed installed rendering, desktop-file validation, virtual X11 startup and uninstall/configuration-preservation checks in disposable Debian 12 containers. The x64 execution used emulation on the ARM64 VM. All six deliverable checksums passed; Linux portable archive layouts and executable permissions passed. Real Linux session D-Bus/tray/portal and Wayland checks remain open.

## Linux desktop follow-up

[LINUX_DESKTOP_TEST.md](../validation/LINUX_DESKTOP_TEST.md) records the successful clean installed ARM64 suite under XFCE/X11 and native Weston Wayland. Real GTK import/cancel/export with Unicode paths, pointer selection from the tray menu, close/reopen, hidden Quit, host disappearance and late-host registration all passed. The app ran without `DISPLAY` in the Wayland phase, with protocol evidence confirming native surfaces, input and application identity.

Fixed close-to-tray incorrectly relying on tray construction instead of a visible host; added restoration when a host disappears after the window is closed. Open menu now forwards a supplied Wayland activation token. Import/Export dialogs have explicit titles. Opt-in diagnostics append preformatted records, and lifecycle fixtures use independent directories. The desktop suite is reproducible with `scripts/test-linux-desktop-container.sh` and is included in the unexecuted manual CI workflow.

No real lights or normal configuration were changed. Weston in this setup lacks xdg-foreign/xdg-activation, so that Weston run could not establish attached-dialog behavior or compositor-enforced token activation; those now pass on GNOME/KDE 6 in the follow-up below. The tray host was XFCE's outer X11 panel, not a native GNOME/KDE Wayland panel. Linux x64 packages were rebuilt with the fixes and passed installed rendering, virtual X11 startup, desktop-file validation and uninstall preservation under emulation. That package smoke remains distinct from the ARM64 desktop suite.

## AppImage follow-up

Linux packaging now emits type-2 AppImages for x64 and ARM64 alongside the existing formats, with shared SHA256SUMS. The image includes Rune's dynamic display libraries/dependencies, keyboard data, icons and library notices, and retains host glibc, desktop portals and tray services. Official AppImage tooling and runtimes are pinned by asset ID/checksum. [APPIMAGE.md](../development/APPIMAGE.md) records usage, validation and emulator/FUSE limits. The prepared manual workflow uploads and smoke-tests AppImages; the desktop harness also supports testing the AppImage launcher directly.

## Windows validation kit preparation

No Windows environment was available; the user selected preparation of a runnable kit. [WINDOWS_NATIVE_TEST.md](../validation/WINDOWS_NATIVE_TEST.md) describes the two-level runner, native UIA suite, evidence and manual acceptance steps. Installer review found ignored deletion failures could leave an executable without registration/shortcut; uninstall now preserves those when deletion fails, and install forbids skipping a failed executable write. The latest GNU EXE/NSIS installer cross-build, PE resource checks and script syntax checks passed. Native Windows installer/tray/dialog/persistence execution and the MSVC packaging workflow remain unverified. The kit archive explicitly records `executed_on_windows=false`.

## Final macOS native follow-up

[NATIVE_MACOS_TEST.md](../validation/NATIVE_MACOS_TEST.md) records the successful clean native ARM64 run in `artifacts/macos-final/verified-run-5`. Exact 850×620 resizing, 700×480 clamping, scrolled lower-control visibility, native close-to-tray, secondary-menu Open/Quit, primary activation, retained unsaved draft/window size and restoration to 1180×790 all passed. Quit terminated the recorded PID with no remaining test instance. All fixture transport gates stayed false.

The fixture builder now accepts a fresh explicit data directory, and `scripts/test-macos-native.py` reproduces the suite with identifier/PID-guarded helpers. Temporary in-app geometry diagnostics were removed. The latest normal review bundle is rebuilt with the shared tray changes, retains no fixture/diagnostic environment, and remains ad-hoc signed rather than notarized. Windows native testing, Linux FUSE/native-x64 limits, KDE 5.27 modality, physical writes and release preparation remain open; the GNOME/KDE 6 protocol follow-up is below.

## GNOME and KDE Wayland follow-up

[WAYLAND_DESKTOP_TEST.md](../validation/WAYLAND_DESKTOP_TEST.md) records the completed fresh GNOME 43 / KDE 6 suites and rebuilt ARM64 AppImage checks. Import/export parenting, modal input redirection, focus restoration, real tray Open/Quit, close without a tray host, and token activation of hidden/already-open windows pass. A narrow vendored rune-host patch adds the missing xdg-foreign v1 exporter fallback for Mutter 43 while preserving KDE's v2 path and the framework pin.

KDE 5.27's native portal attaches/centers its chooser but fails actual modality; this is retained as a strict failing compatibility result, not marked complete. Linux ARM64/x64 release artifacts and macOS review bundle were rebuilt; 47 tests, formatting, strict Clippy and the Windows MSVC compile-only check pass. No physical light settings or host desktop configuration changed. Windows native acceptance and other release/hardware limits remain open.

## KDE 5.27 application modality follow-up

The chooser now has an application-side waiting state that removes background actions and blocks shortcuts/transport until the native result arrives. KDE 5.27 native import/cancel/export checks pass in `artifacts/wayland-desktops/kde527-guard/run-5`; compositor-level modality remains false and is explicitly distinguished from the safeguard in [WAYLAND_DESKTOP_TEST.md](../validation/WAYLAND_DESKTOP_TEST.md). No user desktop configuration changes are required. There are now 49 regression tests. Release packages have not been regenerated for this source/native-test-binary follow-up.

## Safeguarded Linux release rebuild

Both ARM64 and x64 Debian, portable tar and AppImage files now include the KDE 5.27 waiting-state safeguard. [LINUX_RELEASE_SAFEGUARD.md](../validation/LINUX_RELEASE_SAFEGUARD.md) records successful packaged ARM64 AppImage tests on KDE 5.27/GNOME/KDE 6, installed ARM64 Debian KDE 5.27 tests, x64 emulated package/startup checks, portable renders, and all-format checksum/payload verification. The earlier note that packages had not been regenerated is superseded by this rebuild. No external publication or native x64 hardware validation occurred.

## Current macOS/Windows candidate rebuild

[MACOS_WINDOWS_SAFEGUARD.md](../validation/MACOS_WINDOWS_SAFEGUARD.md) records rebuilt macOS ARM64 review and Windows x64 GNU installer/portable/validation-kit artifacts with the chooser safeguard. The latest macOS native tray/minimum-window and AppKit dialog/import/export/restart suites pass; all 49 workspace tests pass. Normal macOS code/data sections match the tested isolated bundle, without fixture environment settings. Windows package/resource/checksum validation passes, while native Windows execution and native MSVC packaging remain pending.

## Room identity follow-up

Room navigation/filtering now uses reported IDs instead of names, rediscovery retains IDs when enrichment fails, and legacy label edits cannot rename identified rooms sharing the same display label. The shared persisted `rooms` map and transfer schema remain unchanged. Native fixture checks confirmed renaming through either shared-room light and restart persistence. See ROOMS_AND_CAPABILITIES.md; package regeneration for Windows/Linux remains separate from this source/macOS review update.

## Room-ID Windows/Linux release rebuild

Windows x64 GNU installer/portable/validation-kit and Linux ARM64/x64 Debian/tar/AppImage artifacts now include the room identity correction. [ROOM_ID_RELEASE.md](../validation/ROOM_ID_RELEASE.md) records package integrity and source provenance, actual packaged ARM64 room rename/filter/restart checks, x64 emulated execution and Windows static verification. Earlier notes that Windows/Linux packages lacked the correction are superseded. Native Windows and native x64 Linux hardware validation remain pending.

## GNOME packaged room-edit verification

[GNOME_ROOM_EDIT_TEST.md](../validation/GNOME_ROOM_EDIT_TEST.md) closes the earlier room-edit driver limitation. Nested Mutter 43 did not forward wheel deltas from XTEST, while native Tab traversal correctly revealed Save details. The driver now waits for fully visible geometry and clicks normally. The complete shared-room edit/filter/restart path passes in the ARM64 AppImage and installed Debian package on GNOME, with ordinary native dialog and tray/focus checks. No application/framework/desktop configuration change was required, and existing release checksums remain valid.
