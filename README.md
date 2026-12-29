# UuEyeOmega

A desktop app for controlling WiZ lights on your local network. Adjust your lighting, organize lights by room, and keep your names and preferences locally—without a cloud account.

- Switch lights on or off and adjust brightness.
- Change white temperature or color using controls suited to each light.
- Rename lights and rooms; a room rename applies to all lights in that room.
- Transfer light and room names between computers using local export/import files.
- Choose from five themes and keep the app in the system tray.

![UuEyeOmega showing sample lights, room navigation and light controls](docs/images/main-window.png)

*Preview with sample lights.*

## Install

UuEyeOmega currently has **development builds**; public releases have not been published yet. If you have a build, choose the package for your operating system and processor:

| Platform | Package | Installation |
| --- | --- | --- |
| macOS, Apple Silicon | App bundle or ZIP | [Move the app to Applications](docs/INSTALL.md#macos) |
| Windows, x64 | Installer or portable ZIP | [Install or run the portable app](docs/INSTALL.md#windows) |
| Linux, x64 or ARM64 | AppImage, Debian package or portable archive | [Choose a Linux package](docs/INSTALL.md#linux) |

Windows builds are experimental; interactive desktop validation is still pending. See [platform support](docs/SUPPORT.md) for availability and compatibility notes.

## First use

1. Connect your computer to the same local network as your WiZ lights.
2. Open UuEyeOmega and choose **Discover lights**.
3. Select a light to see its available controls.
4. Edit its light or room name and choose **Save details**.

The app updates light status automatically while active and pauses light communication in the background. Closing the window keeps it running when a tray is available; use the tray’s **Quit** action to exit.

To move your light and room names to another computer, use **Library & connection → Export metadata**, transfer the file using a USB drive or local share, then choose **Import metadata** on the other computer.

## Run from source

UuEyeOmega is built with Rust and Rune. Install Rust and your platform’s [build prerequisites](docs/development/BUILDING.md#prerequisites); the project selects its required Rust toolchain automatically.

```sh
cargo run --locked -p uueyeomega-desktop
cargo build --locked --release -p uueyeomega-desktop
```

## Help

[User guide](docs/USER_GUIDE.md) · [Troubleshooting](docs/TROUBLESHOOTING.md) · [Contributing](CONTRIBUTING.md)

## License

[MIT](LICENSE) © Aleš Najmann. Third-party components retain their own licenses.
