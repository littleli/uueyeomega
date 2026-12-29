# Native macOS follow-up

Validation record: results and follow-ups below retain their chronology. See [current platform support](../SUPPORT.md) and the [documentation index](../INDEX.md#validation-records). Commands and evidence paths are relative to the project root unless stated otherwise.

This report separates native observations from headless checks and remaining acceptance gates. The normal application was exercised read-only against real lights. All control writes used the isolated native-test bundle with simulated devices and an always-disabled transport gate. No physical setting changes were sent.

## Final macOS tray and minimum-size validation

The latest shared tray implementation was rebuilt and tested natively on macOS 27.3 ARM64. The final clean run is `artifacts/macos-final/verified-run-5/`; its `result.json` passed. This supersedes the earlier missing direct-menu/minimum-size evidence below.

| Current check | Result |
| --- | --- |
| Native minimum-size resize | Actual AX/CoreGraphics window frame is 850×620 points; a 700×480 request clamps to 850×620. Native screenshots are 1700×1240 pixels on this 2× display. |
| Minimum-size control reachability | Real AXScrollToVisible moves lower controls into view. Save details bounds `[383,629,109,35]` lie inside window `[145,44,850,620]`; the scrolled screenshot was inspected. |
| Native close button | Closes the window and retains the process, with `visible=false` and light transport disabled. |
| Secondary-click tray menu | The real NSStatusBar popup exposes Open UuEyeOmega, a separator and Quit. Its native screenshot is retained. |
| Tray menu Open | Restores the hidden window, its exact minimum size and an unsaved name draft. |
| Primary tray click | Invokes tray activation and reopens the hidden window. |
| Grow after compact layout | Restoring 1180×790 works; a native screenshot confirms the normal list/detail layout. |
| Quit while hidden | Selecting the actual tray Quit item terminates the recorded OS PID and leaves no native-test instance. |
| Foreground/close gate | Every recorded fixture event has `network_allowed=false`; no physical lights were changed. |

The native status icon initially lived in macOS's hidden menu-bar area. Its overflow indicator is owned by MenuBarAgent, not SystemUIServer. The helper expands only the identified `menu-bar-overflow-indicator` control when necessary; no preferences or protection controls are changed, and the overflow is closed at completion. Accessibility Control-click on the status item acted as primary activation, so the secondary menu test uses a real right-pointer event after verifying the hit element's app PID and exact accessibility identifier. Menu items themselves are selected through the real native accessibility hierarchy.

The test app's process-local `AXManualAccessibility` opt-in exposes Rune's lazy control tree. System Events lists are explicitly materialized before iteration. The live inspection capture was moved away from the test app to avoid observations reopening/reactivating it; Quit acceptance uses both OS PID termination and no remaining test instance. No system Accessibility/Automation/Screen Recording permission was changed by the suite.

### Reproduce the native run

```sh
python3 scripts/test-macos-native.py
# Or choose a new evidence directory:
python3 scripts/test-macos-native.py --output "$PWD/artifacts/my-macos-run"
```

Run from a logged-in macOS desktop with Xcode command-line tools and existing Accessibility, System Events Automation and Screen Recording access for the invoking automation host. The helper does not grant those permissions. Close an existing native-test app first; the runner refuses to replace it. The regular live-light app is never launched.

The runner builds/ad-hoc-signs the regular review bundle and the isolated native-test bundle, compiles three small native test helpers, and uses a fresh fixture directory. `package-native-tests.sh` now honors an explicit `UUEYEOMEGA_NATIVE_TEST_DIR`; its original default remains `artifacts/native-tests`. Real controls, window frames, pointer events, menu items, screenshots and lifecycle traces are used, not a headless snapshot standing in for a desktop result. Physical edge dragging through the generic UI tool was unreliable and is not claimed as evidence; exact sizing/clamping is verified through the native AX window interface.

No new application tray/layout regression was found. Temporary in-app tray-geometry instrumentation used during investigation was removed; the production tray behavior remains unchanged. The retained changes are test isolation, reproducible native helpers and evidence.

## Native observations

| Check | Result and evidence |
|---|---|
| App launch and native rendering | Passed for the packaged app, including the bulb icon, custom title band and all expected controls in the accessibility tree. |
| Slider pointer/keyboard input | Passed in the native test bundle: brightness changed 56 → 92 during a pointer drag. Keyboard adjustment worked. The slider handled the drag rather than moving the window. |
| Simulated power/color/scene | Passed: power changed the on-light count; color plane/hue responded; scene 42 was applied in memory. All trace events retained `network_allowed: false`. |
| Exact color entry | Passed: typing and committing `#3366ff`, then selecting RGB, showed 51 / 102 / 255 in the real native controls. |
| Names and rooms | Passed: Native Desk / Native Office saved in the isolated library; room navigation showed one light. |
| Unsaved metadata draft | Passed: an unsaved name survived a simulated brightness change and close/reopen. Device read/write completion no longer replaces label drafts. |
| Native save/open dialogs | Passed: export to `/private/tmp/UuEyeOmega-native-roundtrip.json`, then import through the macOS picker. Export contents match the isolated library. |
| Theme/label restart restoration | Passed: after quitting and relaunching, Cyberpunk and Native Desk / Native Office appeared, including the detail input values. |
| Cmd-W / close to background | Passed in the isolated app: lifecycle trace records close-shortcut, blur, closed and hidden without a quit. Reopening kept the selection, unsaved draft and in-memory light controls. |
| Minimize/restore callbacks | Observed blur/hidden followed by visible/focus in the trace. The inspection tool can reactivate an app while reading it, so snapshots alone were not treated as evidence that it stayed minimized. |
| Cmd-Q | Passed: trace records quit and subsequent close. |
| Live native discovery | Initially failed with `No route to host`, while the same Rust CLI found three lights. The bundle lacked its Local Network purpose string. After adding it and rebuilding/restarting, native discovery found `.45`, `.157`, `.206`, each with a room ID, matching the CLI. No OS privacy setting was changed by automation. |
| Earlier live list/detail check | Passed with the then-reachable three lights. An intermittent refresh episode was subsequently investigated and fixed; the later four-light stability report supersedes the earlier missing soak evidence. Current UI refresh is automatic. |
| Direct tray-menu clicks | Passed in the final native run above: secondary popup, Open, primary activation and hidden Quit. |
| Minimum-size layout | Passed natively at 850×620, including undersize clamping, scrolled lower-control bounds and restoration to 1180×790. |

## Fixes made

- Separate OS focus and visibility. Focusing a hidden window cannot reopen its transport gate. Initialize and reconcile visibility from Rune's runtime, including first-frame readiness. Close and quit invalidate work and stop network requests.
- Register Cmd/Ctrl-W and Cmd/Ctrl-Q explicitly. Reserve a 36-point title band and limit window dragging to that band, keeping content away from native controls.
- Keep metadata and scene drafts separate from device state updates. Startup/import restores metadata fields, and moving the last light out of a filtered room returns to All lights.
- Add exact Hex/RGB inputs and correct disabled semantics for accessibility.
- Stack list/detail below 1020 points wide; retain scrollable content at the minimum size.
- Add `NSLocalNetworkUsageDescription` to macOS packaging. Improve incomplete-discovery and refresh-error messages. Apple's purpose-string documentation: https://developer.apple.com/documentation/bundleresources/information-property-list/nslocalnetworkusagedescription
- Add an isolated, reproducible native-test app builder. Its lifecycle log is opt-in and absent from the normal app.

## Reproduction

```sh
./scripts/package-native-tests.sh
open 'dist/UuEyeOmega Native Tests.app'
```

The builder uses a separate bundle ID and config directory `artifacts/native-tests`. It loads four simulated lights in three rooms, simulates controls in memory, and permits metadata/theme persistence only in that isolated directory. Lifecycle events are serialized to `native-events.jsonl` by a worker. Normal `--scene demo` still suppresses disk writes. No test app enables the WiZ transport.

Native evidence lives in `artifacts/native-macos/lifecycle-events.jsonl` and `roundtrip.json`. Headless renders in that directory show the updated layout; they are not labelled as native screenshots.

## Remaining parity gates

These macOS tray/minimum-window gates are closed for the tested ARM64 desktop. Intel macOS, multi-display/HiDPI variations and broader keyboard/accessibility/error-case coverage are not established by this run. Intentional physical-device write verification remains separate. Windows native execution is pending; Linux XFCE/Weston and AppImage results/limits are documented separately. Signing/notarization for public distribution remains release work; see [PROGRESS.md](../migration/PROGRESS.md) and [PACKAGING.md](../development/PACKAGING.md).

## Refresh investigation follow-up

The later [stability investigation](REFRESH_STABILITY.md) reproduced receive timeouts, added one bounded refresh-only retry and activity cancellation, and completed a 15.3-minute native soak. All four lights were reachable during that run. This supersedes the earlier lack of soak evidence; it does not identify the physical cause of the original unlogged all-lights-offline episode. Windows/Linux packaging and Linux desktop validation have since progressed; see [PACKAGING.md](../development/PACKAGING.md).

## Shared file-dialog safeguard regression

The latest shared waiting-state change is now included in the rebuilt normal review app and validated natively. [MACOS_WINDOWS_SAFEGUARD.md](MACOS_WINDOWS_SAFEGUARD.md) records passing tray/minimum-window/draft tests in `artifacts/macos-safeguard/tray-minimum` and actual AppKit chooser cancellation, waiting-state recovery, UTF-8 import/export and restart-label restoration in `artifacts/macos-safeguard/dialogs-3`. The normal bundle has no fixture/diagnostic environment and its file-backed executable sections match the isolated test app.
