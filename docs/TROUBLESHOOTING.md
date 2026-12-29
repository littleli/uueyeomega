# Troubleshooting

## Lights are not found

- Confirm the lights have power and the computer is on the same local network.
- Check whether a guest network, Wi-Fi client isolation or a VPN prevents local device communication.
- On macOS, check UuEyeOmega under **System Settings → Privacy & Security → Local Network**.
- Choose **Discover lights** again. If automatic discovery misses your network, **Library & connection** accepts an explicit IPv4 subnet such as `192.168.1.0/24`; use the actual subnet of your lights. Supported scan ranges are `/22` or narrower.

A device may answer discovery but time out during its room/capability lookup. Rediscovery can fill in missing information; previously known room IDs are retained when a lookup fails. Check any error shown by the app before changing network settings.

## A light is unreachable or a setting did not apply

Allow the light to reconnect, then discover again. The app retains unreachable lights for the session and can update their addresses when rediscovered. Check the light’s supported controls and any displayed error. Some effects are firmware-specific, and another controller can change a light during verification.

## The tray icon is missing

Tray support depends on the desktop. GNOME may need an AppIndicator-compatible extension; the app can also be used without one. Closing quits when no tray host is available. If a previously available host disappears while the window is closed to tray, the window is restored.

## A Linux file chooser does not open

The desktop needs `xdg-desktop-portal` and an appropriate backend, such as the GNOME, KDE or GTK backend supplied by the distribution. AppImage bundles client libraries, not these desktop services. Check your desktop’s portal installation rather than forcing another desktop’s backend through global environment settings.

KDE 5.27 may allow focus to move to the parent while a chooser is open. UuEyeOmega keeps its main controls blocked until selection or cancellation completes. Finish or cancel in the native chooser to continue.

## Save details is below the visible area

Scroll the main area, or use Tab/Shift-Tab to reach **Save details**. Keyboard focus scrolls lower controls into view. In a tested nested GNOME 43 session, simulated wheel input supplied no scroll delta, while normal Tab traversal revealed the button correctly. That finding does not establish a general physical-mouse problem on GNOME.

## AppImage reports a FUSE error

Use the AppImage’s `--appimage-extract-and-run` option described in [installation](INSTALL.md#appimage). This does not require mounting the image through FUSE.

## Reporting a problem

Record the operating system, processor architecture, package/version, desktop environment on Linux, and the steps leading to the issue. Include the exact displayed error and whether the same action works after restarting. Avoid sharing your complete metadata export or local network addresses unless needed; exports contain names and device identifiers.

See [platform support](SUPPORT.md) for current testing boundaries and the [documentation index](INDEX.md) for development and validation references.
