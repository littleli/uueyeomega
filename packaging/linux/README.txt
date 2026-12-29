UuEyeOmega — native local WiZ light control
For Debian/Ubuntu install the .deb with: sudo apt install ./UuEyeOmega-*.deb
The portable archive uses system libraries, not a bundled runtime. Run ./AppRun.
Required desktop libraries: libxkbcommon, libxkbcommon-x11, libwayland-client and the
linked libraries listed by ldd. Vulkan is optional (Rune supports CPU fallback).
Native file dialogs use the desktop's XDG portal and an appropriate portal backend.
GNOME 43 and KDE 6 dialog modality are tested; the KDE 5.27 portal may allow
focus to move behind its chooser. See docs/validation/WAYLAND_DESKTOP_TEST.md in the source.
Tray support depends on the desktop environment (GNOME may require an extension).
No service, autostart entry or firewall rule is installed.
Metadata/themes are stored in the user's configuration directory in UuEyeOmega-rust.
Removing the package preserves these user files.
AppImage: chmod +x UuEyeOmega-*.AppImage, then run that file directly.
Without FUSE, use: ./UuEyeOmega-...AppImage --appimage-extract-and-run
The AppImage bundles X11/Wayland/XKB client libraries and keyboard data, but uses
host glibc, optional GPU drivers, and the desktop's tray/portal services.
