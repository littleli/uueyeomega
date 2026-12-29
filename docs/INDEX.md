# Documentation index

## For users

- [Install](INSTALL.md): packages, updates and removal.
- [User guide](USER_GUIDE.md): discovery, lighting controls, names/rooms, transfer, themes and tray.
- [Troubleshooting](TROUBLESHOOTING.md): network access, tray/portals and lower controls.
- [Platform support](SUPPORT.md): current availability and verification boundaries.

## Development

- [Contributing](../CONTRIBUTING.md): checks and documentation conventions.
- [Build and run](development/BUILDING.md): prerequisites, Cargo commands, offline inspection and diagnostics.
- [Architecture](development/ARCHITECTURE.md): workspace, state, identity, transport and shell.
- [GitHub builds and releases](development/GITHUB_RELEASES.md): workflows and draft-first publication.
- [GitHub/release proposal](development/GITHUB_RELEASE_PLAN.md): repository import, CI matrix and draft releases.
- [Packaging](development/PACKAGING.md): native/container packaging scripts and release tooling.
- [AppImage details](development/APPIMAGE.md): bundled libraries, generation and format checks.

## Migration history

- [Migration plan and acceptance checklist](migration/MIGRATION_PLAN.md).
- [Progress history](migration/PROGRESS.md).
- [Former README implementation narrative](migration/IMPLEMENTATION_NOTES.md).
- [Wails source baseline hashes](migration/source-manifest.json).

These preserve the work's chronology. Use [platform support](SUPPORT.md) for the maintained current summary rather than inferring it from an older entry.

## Validation records

Commands, source paths and evidence paths in these reports are relative to the project root unless stated otherwise. Reports retain historical failures, follow-ups and environment boundaries; evidence directories under `artifacts/` are local outputs rather than published downloads.

| Report | Coverage |
| --- | --- |
| [GitHub v0.1.0 draft](validation/GITHUB_RELEASE_v0.1.0.md) | First four-target hosted builds and draft assets |
| [Native macOS](validation/NATIVE_MACOS_TEST.md) | Controls, lifecycle, tray and minimum-size layout |
| [Windows native kit](validation/WINDOWS_NATIVE_TEST.md) | Prepared Windows installer/UI validation and pending execution |
| [Linux desktop](validation/LINUX_DESKTOP_TEST.md) | XFCE/Weston installed desktop integrations |
| [Wayland desktops](validation/WAYLAND_DESKTOP_TEST.md) | GNOME/KDE protocols, parenting/modality and focus |
| [GNOME room editing](validation/GNOME_ROOM_EDIT_TEST.md) | Input diagnosis, visible Save activation and packaged regressions |
| [Rooms and capabilities](validation/ROOMS_AND_CAPABILITIES.md) | Device inventory, shared identity and capability-specific controls |
| [Refresh stability](validation/REFRESH_STABILITY.md) | Timeout investigation, retries, cancellation and soak results |
| [Linux safeguard release](validation/LINUX_RELEASE_SAFEGUARD.md) | Packaged dialog safeguard and execution boundaries |
| [macOS/Windows safeguard](validation/MACOS_WINDOWS_SAFEGUARD.md) | Candidate rebuild and native macOS regressions |
| [Room-ID release](validation/ROOM_ID_RELEASE.md) | Updated packages and room rename/filter/restart checks |
