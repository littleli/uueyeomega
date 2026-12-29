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

Download the [v0.1.0 pre-release](https://github.com/littleli/uueyeomega/releases/tag/v0.1.0) for your operating system and processor. These are preview builds.

| Platform | Recommended download | Installation |
| --- | --- | --- |
| macOS, Apple Silicon | [App ZIP](https://github.com/littleli/uueyeomega/releases/download/v0.1.0/UuEyeOmega-0.1.0-macos-arm64.zip) | [macOS guide](docs/INSTALL.md#macos) |
| Windows, x64 | [Installer](https://github.com/littleli/uueyeomega/releases/download/v0.1.0/UuEyeOmega-0.1.0-x86_64-pc-windows-msvc-setup.exe) | [Windows guide](docs/INSTALL.md#windows) |
| Linux, x64 | [AppImage](https://github.com/littleli/uueyeomega/releases/download/v0.1.0/UuEyeOmega-0.1.0-x86_64.AppImage) | [Linux guide](docs/INSTALL.md#linux) |
| Linux, ARM64 | [AppImage](https://github.com/littleli/uueyeomega/releases/download/v0.1.0/UuEyeOmega-0.1.0-aarch64.AppImage) | [Linux guide](docs/INSTALL.md#linux) |

Portable archives, Debian packages and [SHA256 checksums](https://github.com/littleli/uueyeomega/releases/download/v0.1.0/SHA256SUMS) are also available on the release page.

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
