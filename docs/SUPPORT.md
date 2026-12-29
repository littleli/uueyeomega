# Platform support

This page summarizes current development-build support. It is the maintained status page; older [validation reports](INDEX.md#validation-records) and [migration history](migration/PROGRESS.md) retain their original chronology and may describe gates that later closed. Packages are local development artifacts; public releases have not been published.

| Platform | Available builds | Verification boundary |
| --- | --- | --- |
| macOS Apple Silicon | ARM64 review app and ZIP | Native controls, minimum-size layout, tray, dialogs, metadata and restart checks passed. Ad-hoc signed debug review build; not notarized. Intel macOS is not validated. |
| Windows x64 | GNU cross-built installer and portable ZIP | Build, executable resources and package integrity checked. Native installer, tray, dialogs and persistence still await Windows execution; treat as experimental. Native MSVC packaging is prepared, not executed. |
| Linux ARM64 | Debian, AppImage and portable tar | Native Linux processes tested in isolated software-rendered XFCE/Weston, GNOME 43 and KDE 5.27/6 Wayland sessions. Packaged room edit/filter/restart, dialogs and tray/focus checks passed. |
| Linux x64 | Debian, AppImage and portable tar | Installed rendering/startup, removal preserving configuration and portable/AppImage payload checks passed under emulation. Native x64 desktop/Wayland behavior remains unverified. |

Windows ARM64 has no verified build. Linux builds target Debian 12-compatible environments; older glibc, musl-based distributions and all GPU/desktop combinations are not certified. Linux AppImages were tested without FUSE using extraction; native FUSE mounting is a separate boundary.

## Desktop behavior

Tray support depends on the desktop host. GNOME may require an extension; the app works without a tray and exits when its window is closed in that case. KDE 5.27 can allow parent focus while a chooser is open; UuEyeOmega blocks background controls and light communication until the chooser finishes. GNOME/KDE 6 native chooser modality and the application safeguard on KDE 5.27 have been exercised.

## Remaining acceptance work

Native Windows execution, native x64 Linux desktop validation, Intel macOS and broader multi-monitor/HiDPI coverage remain open. Real-light discovery and refresh have been tested read-only; intentional physical-light writes remain a separate acceptance session. Software/simulated-device tests cover command behavior without changing lights. Public signing/notarization and hosted CI execution are separate release work.

## Evidence

- [macOS/Windows candidate rebuild](validation/MACOS_WINDOWS_SAFEGUARD.md)
- [Room-ID release packages](validation/ROOM_ID_RELEASE.md)
- [GNOME room-edit verification](validation/GNOME_ROOM_EDIT_TEST.md)
- [Full migration checklist](migration/MIGRATION_PLAN.md)

For user-facing help, start with [installation](INSTALL.md) and [troubleshooting](TROUBLESHOOTING.md).
