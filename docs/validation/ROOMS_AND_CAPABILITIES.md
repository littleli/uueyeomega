# Shared rooms and capability-aware controls

Validation record: results and follow-ups below retain their chronology. See [current platform support](../SUPPORT.md) and the [documentation index](../INDEX.md#validation-records). Commands and evidence paths are relative to the project root unless stated otherwise.

## Read-only investigation

Local `getSystemConfig`, `getModelConfig` and `getPilot` queries identified:

| IP | Module | WiZ room ID | Controls | Reported CCT range |
|---|---|---|---|---|
| 192.168.0.45 | ESP21_SHTW_01 | 18141289 | Dimming, tunable white | 2700–6500 K |
| 192.168.0.66 | ESP24_SHRGBC_01 | 18141875 | Dimming, RGB and tunable white | 2200–6500 K |
| 192.168.0.157 | ESP21_SHTW_01 | 18181611 | Dimming, tunable white | 2700–6500 K |
| 192.168.0.206 | ESP21_SHTW_01 | 18141875 | Dimming, tunable white | 2700–6500 K |

The RGB model-config query initially timed out; a separate read-only retry obtained its CCT range. No write probes were used. Classification is based on reported module/config data, with positive current-state evidence as a fallback for unidentified modules. It never uses an IP/MAC whitelist. Unknown devices do not receive guessed RGB controls. When a CCT query is unavailable, the current conservative fallback is 2700–6500 K; rediscovery refreshes the reported range.

Module parsing is consistent with the primary implementation at https://github.com/sbidy/pywizlight/blob/master/pywizlight/bulblibrary.py (RGB modules support color; TW modules support tunable white without RGB).

## Shared room labels

Room names now have shared local identity by WiZ `roomId`. Save details renames the room for all known members, preserving each light's individual name. A subsequent discovery of another light with that room ID resolves the same label. The metadata JSON keeps version 1 and adds an optional `rooms` map; old exports without it still import. Known members' per-light labels are also updated for older readers that ignore the optional map. Export/import retains shared labels.

Lights without a reported room ID fall back to shared existing labels. Renaming a room changes local application metadata, not WiZ cloud settings or physical room assignments.

Native offline verification renamed Room 2 to Shared test room through one light, selected the second member and confirmed the same field value, then filtered the room and saw both members. Regression tests also use the actual shared room ID 18141875 and cover transfer and future rediscovery.

## UI changes

- White lights show brightness and a range-limited white-tone slider plus Warm / Neutral / Cool presets. The RGB picker and exact Hex/RGB inputs only appear on the RGB-capable light.
- Raw scene and speed controls remain available under collapsed Advanced effects, since some white effects are supported but there is no verified complete scene catalogue. Unsupported effects may still be rejected/ignored by firmware.
- The switch is labelled Turn on/off, with separate On/Off text. Flat, contrasting track/thumb colors replace the low-contrast default treatment. Tests require at least 3:1 contrast for thumb/track and track/panel in both states across all five themes.
- The main header contains a title and one brief update status; light counts remain in the room sidebar. Discovery success no longer adds a duplicate count banner.

45 tests pass, along with formatting and strict Clippy checks. Native offline checks exercised shared-room renaming, RGB-versus-white controls, and both switch states in the light theme. Physical devices were inspected only; actual names/settings were not changed during verification.

## Room identity correction

The shared name map was already keyed by WiZ room ID, but navigation still grouped/filtered by editable label. It now uses a typed `RoomKey` (`All`, reported ID, or a legacy label only when no ID is available). Same-named reported rooms stay separate; duplicate labels are disambiguated in the sidebar. A rename changes the displayed label without replacing the selected room identity, including a room named “All lights.”

Rediscovery now retains a known room ID when enrichment returns no ID (for example after a lookup timeout), while a newly reported ID still takes precedence if a light moves rooms. Legacy-label renaming is restricted to known lights without IDs and cannot rewrite the metadata of an identified room merely because its label matches. Unknown/unseen memberships are not guessed.

New controller/rendered-view regressions cover duplicate labels, stable ID-based filtering after rename, All lights navigation, failed enrichment and confirmed membership changes. Native macOS fixture checks in `artifacts/room-identity/native-run/result.json` renamed shared room ID 2 through both of its lights, verified propagation in both directions, checked the unrelated room and confirmed restart persistence. The fixture never enabled physical light transport. This corrects concrete failure paths; the exact sequence that triggered the user's observation was not captured.

Room names remain local metadata, persisted/exported in the existing optional version-1 `rooms` map. Physical room assignment and WiZ account settings are unchanged. The source and macOS review bundle were updated; Windows/Linux packages from the previous release rebuild do not yet include this correction.

The subsequent [room-ID release rebuild](ROOM_ID_RELEASE.md) supersedes the earlier Windows/Linux package note: both Linux architectures' Debian/tar/AppImage artifacts and the Windows x64 GNU installer/portable/validation kit now include the correction. Packaged native ARM64 and x64-emulation checks are recorded there.
