# Using UuEyeOmega

## Discover and select lights

Connect to the same local network as your WiZ lights, then choose **Discover lights**. Choose **All lights** or a room in the sidebar, then select a light to edit it. A known light that stops responding stays listed as unreachable during the current session; try discovery again if its address changes.

If discovery needs an explicit network range, open **Library & connection**. See [troubleshooting](TROUBLESHOOTING.md#lights-are-not-found) before changing that field.

## Adjust lighting

**Power** switches the selected light on or off. Brightness and white-temperature controls appear for supported lights. Choose **Warm**, **Neutral** or **Cool**, or move the temperature slider for another value.

Color-capable lights also show a color picker and exact color entry. White-only lights do not show RGB controls. Available controls and temperature ranges depend on the light’s reported capabilities.

Expand **Advanced effects** for numeric scene and effect-speed controls. Enter a scene ID and choose **Apply scene**. Effect support depends on the light’s firmware; the app does not provide a named catalogue of guaranteed effects.

Changing a setting preserves the light’s current on/off state. Failed commands or failed read-back checks appear in the app. Avoid making simultaneous changes from another controller if you need to verify a particular result.

## Names, rooms and transfers

Edit **Light name** and **Room name**, then choose **Save details**. Light names belong to individual lights. Room names belong to their reported room IDs, so renaming through either member updates all lights in that room. Renaming does not move lights between physical WiZ rooms or change WiZ account settings. Same-named rooms with different IDs remain separate.

Use **Library & connection → Export metadata** to save light and room names to a JSON file. Transfer it using a USB drive or local share, then choose **Import metadata** on the other computer. Matching imported entries take precedence. Importing metadata does not change light settings. Theme selection is a separate local preference.

Exports from the previous Wails version can be imported here. The app keeps its configuration separate and does not modify the old application’s library; select your preferred theme again after switching applications.

### Local data

Default configuration locations are:

| Platform | Directory |
| --- | --- |
| macOS | `~/Library/Application Support/UuEyeOmega-rust/` |
| Windows | `%APPDATA%\UuEyeOmega-rust\` |
| Linux | `$XDG_CONFIG_HOME/UuEyeOmega-rust/`, or `~/.config/UuEyeOmega-rust/` |

Names and room labels are stored in `library.json`; the selected theme is stored in `theme.txt`. Use the app’s export/import controls for transferring metadata. Back up files before editing them manually.

## Themes

Use the sidebar’s **Theme** combobox to choose Classic, Light pastel, Dark pastel, Neon Retro or Cyberpunk 2077. The app remembers the selection on that computer. Dark pastel is the default.

## Background behavior and tray

Status refresh runs automatically at a ten-second cadence while the app is active. Editing controls pauses refresh, and light communication pauses when the app is inactive or hidden. An already-started response may finish arriving after the app loses focus.

When a tray host is available, closing the window leaves the app in the tray. Choose **Open UuEyeOmega** or activate its tray icon to return, and **Quit** to exit. If no host is available, closing quits. If the tray host disappears while the window is closed to tray, the app restores its window.

## File dialogs and keyboard access

While a metadata chooser is open, the main window shows a waiting view. Finish or cancel in the chooser to return to the controls. This also blocks edits on desktops whose chooser does not enforce native modality.

Use Tab and Shift-Tab to move between controls. Focusing a lower control scrolls it into view, including **Save details** below the RGB controls. See [scroll and focus troubleshooting](TROUBLESHOOTING.md#save-details-is-below-the-visible-area) if wheel input does not reveal it.
