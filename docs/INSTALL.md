# Install UuEyeOmega

Download [v0.1.0 pre-release](https://github.com/littleli/uueyeomega/releases/tag/v0.1.0) from GitHub Releases. It is a preview release; check [platform support](SUPPORT.md) for validation limits. A fresh source checkout does not include binaries. To create your own build, see [building from source](development/BUILDING.md).

| Platform | Downloads |
| --- | --- |
| macOS Apple Silicon | [App ZIP](https://github.com/littleli/uueyeomega/releases/download/v0.1.0/UuEyeOmega-0.1.0-macos-arm64.zip) |
| Windows x64 | [Installer](https://github.com/littleli/uueyeomega/releases/download/v0.1.0/UuEyeOmega-0.1.0-x86_64-pc-windows-msvc-setup.exe) · [Portable ZIP](https://github.com/littleli/uueyeomega/releases/download/v0.1.0/UuEyeOmega-0.1.0-x86_64-pc-windows-msvc.zip) |
| Linux x64 | [AppImage](https://github.com/littleli/uueyeomega/releases/download/v0.1.0/UuEyeOmega-0.1.0-x86_64.AppImage) · [Debian](https://github.com/littleli/uueyeomega/releases/download/v0.1.0/UuEyeOmega-0.1.0-amd64.deb) · [Portable tar](https://github.com/littleli/uueyeomega/releases/download/v0.1.0/UuEyeOmega-0.1.0-x86_64-unknown-linux-gnu.tar.gz) |
| Linux ARM64 | [AppImage](https://github.com/littleli/uueyeomega/releases/download/v0.1.0/UuEyeOmega-0.1.0-aarch64.AppImage) · [Debian](https://github.com/littleli/uueyeomega/releases/download/v0.1.0/UuEyeOmega-0.1.0-arm64.deb) · [Portable tar](https://github.com/littleli/uueyeomega/releases/download/v0.1.0/UuEyeOmega-0.1.0-aarch64-unknown-linux-gnu.tar.gz) |

All files are covered by [SHA256SUMS](https://github.com/littleli/uueyeomega/releases/download/v0.1.0/SHA256SUMS). The [release manifest](https://github.com/littleli/uueyeomega/releases/download/v0.1.0/release-manifest.json) records file sizes, hashes and build provenance. On Linux, download SHA256SUMS beside your chosen file and run `sha256sum --ignore-missing -c SHA256SUMS`; on macOS, `shasum -a 256 filename` prints a digest to compare with the matching entry. On Windows, use `Get-FileHash filename -Algorithm SHA256` in PowerShell.

Choose the package matching your processor: **x64 / x86_64** for 64-bit Intel/AMD, or **ARM64 / aarch64** for ARM processors. The current macOS build is Apple Silicon only. Check [platform support](SUPPORT.md) before choosing an experimental build.

## macOS

1. Extract the macOS ARM64 ZIP if needed.
2. Move **UuEyeOmega.app** into **Applications**.
3. Open it and allow local-network access when macOS asks.

The current release app is ad-hoc signed and is not notarized. macOS may require approval through its normal application-opening controls. Only approve a build from a source you trust; no system-wide security setting needs to be disabled.

If discovery fails, check **System Settings → Privacy & Security → Local Network** and confirm UuEyeOmega is allowed. See [discovery troubleshooting](TROUBLESHOOTING.md#lights-are-not-found).

## Windows

Windows x64 builds remain experimental. Native hosted installer/offline-render checks have passed; interactive desktop validation is still pending.

For the installer, run the supplied `*-setup.exe` and follow its prompts. It installs for your user account, adds a Start Menu entry, and does not request administrator access. The current development package is unsigned, so Windows may display an unknown-publisher prompt.

For the portable ZIP, extract it to a writable folder and run **UuEyeOmega.exe**. Keep the extracted files together.

Quit the running app through its tray menu before replacing an installation. The portable app also stores preferences in your user configuration directory, rather than alongside the executable.

## Linux

### AppImage

AppImage is the simplest supplied standalone format. Make the file executable, then run it. For example, on x64:

```sh
chmod +x UuEyeOmega-0.1.0-x86_64.AppImage
./UuEyeOmega-0.1.0-x86_64.AppImage
```

On ARM64, use the file ending in `aarch64.AppImage`. No administrator access is required. If FUSE mounting is unavailable:

```sh
./UuEyeOmega-0.1.0-x86_64.AppImage --appimage-extract-and-run
```

The desktop still provides file-dialog portals and tray support. The builds target Debian 12-compatible environments; compatibility with older glibc or musl-based distributions is not established.

### Debian package

On a compatible Debian/Ubuntu desktop, install the matching `.deb` with APT so dependencies can be resolved:

```sh
sudo apt install ./UuEyeOmega-0.1.0-amd64.deb
```

Use the `arm64.deb` package on ARM64. Open UuEyeOmega from the application launcher, or run `uueyeomega`.

### Portable archive

Extract the `.tar.gz` and run **UuEyeOmega/AppRun**. Keep the directory together. This format needs system display/font libraries; choose AppImage if you want the supplied bundled client libraries.

## Update or remove

Quit UuEyeOmega, including its tray process, before replacing it. Replace the macOS app, AppImage or extracted portable folder; on Windows rerun the installer, or on Debian install the newer `.deb` with APT.

Back up names and rooms through **Library & connection → Export metadata** before updating. Supported package removal preserves the app’s user configuration. Moving a portable executable or AppImage does not move that configuration; use export/import for another computer. See [data and transfers](USER_GUIDE.md#names-rooms-and-transfers).

The app does not install a background service, automatic startup entry or automatic update service.
