# GNOME room-edit investigation and packaged regression

Validation record: results and follow-ups below retain their chronology. See [current platform support](../SUPPORT.md) and the [documentation index](../INDEX.md#validation-records). Commands and evidence paths are relative to the project root unless stated otherwise.

The GNOME room-edit verification limitation is resolved. No production UI or framework patch was needed: native keyboard focus reveals the controls and the fully visible Save details button can then be clicked normally. The test driver now uses observed geometry and native Tab traversal instead of assuming wheel input or a single unverified focus request succeeded.

## Reproduction and diagnosis

The current ARM64 AppImage ran under unmodified nested Mutter/GNOME 43 with software rendering, in a private network-disabled container. The initial RGB view placed Save details at client rectangle `(605, 874, 109, 35)` outside the 1180×790 client frame. Twelve actual XTEST wheel-down clicks did not move it. Captured Wayland traffic contains `wl_pointer.axis_source(0)` and `frame`, but no `axis`, `axis_discrete` or `axis_value120` scroll amount. Thus the client did not receive a scroll delta to act on; this was not evidence that Rune ignored valid wheel input.

The official Mutter 43.8 [Wayland scroll dispatch](https://github.com/GNOME/mutter/blob/43.8/src/wayland/meta-wayland-pointer.c) treats discrete and value120 scroll events separately. Its v8 client path suppresses ordinary axis events for discrete input without converting that path into value120. The nested X11/XTEST path used here supplies the legacy discrete event. The official [X11 virtual input implementation](https://github.com/GNOME/mutter/blob/43.8/src/backends/x11/meta-virtual-input-device-x11.c) also maps scrolling to XTEST buttons, so substituting its virtual scroll method would not establish a different input path.

This diagnosis applies to the tested nested/XTEST session. It does not establish a general failure of physical mice/trackpads or current GNOME versions. No compositor source, advertised protocol version, focus policy, window rule or desktop preference was changed to obtain a pass.

Actual Tab input traverses the app's native controls and automatically reveals focused elements. As focus reaches Room name and Save details, Save moves into the frame, at `(605, 755, 109, 35)`. The preceding driver's assumed focus/Tab sequence did not verify the resulting focused control or visibility before continuing. That assumption has been removed.

Diagnostic evidence:

- `artifacts/gnome-scroll/probe/app.log`: Wayland protocol traffic for wheel input.
- `artifacts/gnome-scroll/probe/after-wheel.png`: unchanged RGB view after wheel attempts.
- `artifacts/gnome-scroll/keyboard.log`: actual focused control and geometry across Tab traversal.
- `artifacts/gnome-scroll/keyboard-2/keyboard-end.png`: keyboard continuation evidence.

## Driver correction

`scripts/test-wayland-integration.py` now checks whether a target lies inside the native client frame. An offscreen target is revealed using actual Tab keys, with geometry re-read on subsequent turns. Only once the full Save rectangle is inside the frame does the driver send a real pointer click at its observed location. Save geometry and the keyboard reveal are recorded in `result.json`; the driver does not invoke an offscreen accessibility Press action, synthetic application callback, or direct persistence write to simulate room renaming.

Room-edit tests are re-enabled for all full desktop integration phases. They rename room ID 2 through its RGB member, verify its white member, rename through the white member and verify the RGB member, filter both members, preserve unrelated labels and individual names, and quit/restart to verify persistence. Native chooser and tray/focus regressions run alongside these checks.

## Packaged GNOME evidence

- ARM64 AppImage: `artifacts/wayland-desktops/run-20261229T000229Z-28924/gnome/dialogs/result.json` passes the full room, chooser and persistence checks. Its separate `gnome/tray/result.json` passes native tray/focus checks.
- Installed ARM64 Debian package: `artifacts/wayland-desktops/run-20261229T000233Z-28950/gnome/dialogs/result.json` passes the same full path using `/usr/bin/uueyeomega`, including clean close when no tray host exists. Its tray phase is recorded separately.
- Both full results record keyboard reveal and two physically contained Save rectangles: RGB `(605, 755, 109, 35)` and white `(605, 615, 109, 35)` in a 1180×790 frame.

The existing room-ID release files were tested directly; there were no production code changes requiring a package rebuild. These are native ARM64 nested desktop tests with simulated lights and isolated fixture metadata. Physical lights, normal user configuration, native x64 hardware and Windows execution remain outside this run. AppImages use extract-and-run without FUSE.

The generic [packaged-app wrapper](../../scripts/test-wayland-container.sh) reproduces these checks with `UUEYEOMEGA_TEST_BINARY` selecting the AppImage or `/usr/bin/uueyeomega`, and `UUEYEOMEGA_TEST_DEB` optionally installing a candidate first. Exact invocations and the current packages are described in [ROOM_ID_RELEASE.md](ROOM_ID_RELEASE.md).

## Final regression result

The complete ARM64 AppImage run `artifacts/wayland-desktops/run-20261229T000229Z-28924/` passed all four result files: GNOME full room/dialog workflow, GNOME tray/focus, KDE 6 full integration and KDE 5.27 full integration. The installed ARM64 Debian run `run-20261229T000233Z-28950/` passed both GNOME full workflow and tray/focus phases. All full phases now include room editing through both members, filtering and packaged restart. Existing x64 emulation and Windows static-verification boundaries are unchanged.

All six Linux release checksums still match, recorded in `artifacts/gnome-scroll/integrity.json`. No release binary was modified. Earlier GNOME room-edit failures in ROOM_ID_RELEASE.md are superseded by these geometry-verified passes.
