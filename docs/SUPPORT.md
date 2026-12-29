# Platform support

This page summarizes current development-build support. It is the maintained status page; older [validation reports](INDEX.md#validation-records) and [migration history](migration/PROGRESS.md) retain their original chronology and may describe gates that later closed. The [v0.1.0 pre-release](https://github.com/littleli/uueyeomega/releases/tag/v0.1.0) is publicly available; it remains a preview rather than a declaration of full migration parity.

| Platform | Available builds | Verification boundary |
| --- | --- | --- |
| macOS Apple Silicon | ARM64 app ZIP | Native controls, minimum-size layout, tray, dialogs, metadata and restart checks passed locally. The hosted optimized release build and signature checks pass; the downloaded executable also passed offline rendering. Ad-hoc signed, not notarized. Intel macOS is not validated. |
| Windows x64 | MSVC installer and portable ZIP | Native hosted Windows build, all source tests, executable resources, installation, offline rendering and uninstall-preservation checks passed. Interactive tray/dialog/persistence acceptance remains pending; treat as experimental. Earlier GNU cross-builds remain local development artifacts. |
| Linux ARM64 | Debian, AppImage and portable tar | Native Linux processes tested in isolated software-rendered XFCE/Weston, GNOME 43 and KDE 5.27/6 Wayland sessions. Packaged room edit/filter/restart, dialogs and tray/focus checks passed. |
| Linux x64 | Debian, AppImage and portable tar | Native hosted x64 Debian installation/rendering, virtual X11 startup and AppImage smoke checks passed, supplementing earlier emulation. GNOME/KDE desktop behavior on x64 remains unverified. |

Windows ARM64 has no verified build. Linux builds target Debian 12-compatible environments; older glibc, musl-based distributions and all GPU/desktop combinations are not certified. Linux AppImages were tested without FUSE using extraction; native FUSE mounting is a separate boundary.

## Desktop behavior

Tray support depends on the desktop host. GNOME may require an extension; the app works without a tray and exits when its window is closed in that case. KDE 5.27 can allow parent focus while a chooser is open; UuEyeOmega blocks background controls and light communication until the chooser finishes. GNOME/KDE 6 native chooser modality and the application safeguard on KDE 5.27 have been exercised.

## Remaining acceptance work

Interactive Windows desktop acceptance, x64 Linux GNOME/KDE desktop validation, Intel macOS and broader multi-monitor/HiDPI coverage remain open. Real-light discovery and refresh have been tested read-only; intentional physical-light writes remain a separate acceptance session. Software/simulated-device tests cover command behavior without changing lights. Hosted CI is now operational; public signing/notarization remains separate release work.

## Hosted builds

The [v0.1.0 release record](validation/GITHUB_RELEASE_v0.1.0.md) records the first successful four-target workflow. The pre-release is published, and anonymous downloads of every attachment have been verified.

## Evidence

- [macOS/Windows candidate rebuild](validation/MACOS_WINDOWS_SAFEGUARD.md)
- [Room-ID release packages](validation/ROOM_ID_RELEASE.md)
- [GNOME room-edit verification](validation/GNOME_ROOM_EDIT_TEST.md)
- [Full migration checklist](migration/MIGRATION_PLAN.md)

For user-facing help, start with [installation](INSTALL.md) and [troubleshooting](TROUBLESHOOTING.md).
