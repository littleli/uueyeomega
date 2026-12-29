# UuEyeOmega: Wails v3 → Rust + Rune

Migration record and acceptance baseline. See [current platform support](../SUPPORT.md) for the maintained status and the [documentation index](../INDEX.md) for current guides. Source paths and commands below are relative to the project root unless stated otherwise.

## Scope and baseline

Deliver a native desktop rewrite with parity on macOS, Windows and Linux. Preserve the existing Wails app in `../UuEyeOmega` as a runnable reference. This project is now a first native implementation, not yet a parity-certified replacement. Source hashes are recorded in `source-manifest.json`; refresh the analysis if that baseline changes.

Rune identity confirmed: Anomaly's native Rust UI framework, https://github.com/anomalyco/rune. Implementation pins revision `1363c42c1497a0cc8b4a48d333b6ef8428d38692` and Rust 1.99. See [PROGRESS.md](PROGRESS.md) for implementation status and [NATIVE_MACOS_TEST.md](../validation/NATIVE_MACOS_TEST.md) for native macOS verification. The checklist below remains the acceptance baseline; implemented does not mean cross-platform verified.

## Current implementation analysis

- `main.go`: native window (1180×790, minimum 850×620), initial foreground requirement, blur/minimize pause, close hides rather than exits, tray Open/Quit and click-to-open. Backend gate is independent of frontend polling.
- `lightservice.go`: discovery, `getSystemConfig` room enrichment, metadata validation/merge/save. Active private IPv4 interfaces with prefix ≥22 are probed, with an explicit subnet override. Discovery merges by MAC, sorts IP text, and skips failures during enrichment. The CLI scanner uses 64 workers.
- `internal/wiz/client.go`: IPv4 UDP port 38899, 700ms desktop timeout, JSON request/response matching, response validation, settings validation, explicit-power `setPilot`, implicit-power `getPilot` + `setState`, then read-back. No unsafe fallback if power is missing.
- `frontend/src/App.svelte`: room sidebar and counts, light list/detail, manual discovery and refresh, 10s polling, active-window and editing checks, stale-read generation counter, separate refresh/command loading states, light metadata drafts, error/status messages, settings and file transfer. Discovery selects All lights and keeps missing lights as unreachable for the current process only.
- `frontend/src/themes/palettes.css`: five full 53-token palettes; Classic uses 1px borders; others 2px. Light pastel is light; Classic, Dark pastel, Neon Retro and Cyberpunk 2077 are dark. Retro has static grid/glow; Cyberpunk has sharper geometry and monospaced headings. Preserve roles and effects, not CSS as a rendering dependency.
- `build/`: shared bulb PNG/SVG, simplified tray mark, Windows ICO, macOS ICNS. Desktop packaging has been prepared for all platforms, but only macOS has been built in the current workflow.

Current Rust package artifacts and platform verification are recorded in [PACKAGING.md](../development/PACKAGING.md). The implementation analysis above describes the original Wails baseline.

## Complete parity checklist

All rows below are acceptance requirements, not claims that they are already ported.

| Area | Required behavior | Verification |
|---|---|---|
| Desktop shell | Native Rune window; title/minimum size; macOS/Windows/Linux | Native smoke test on each OS |
| Tray | Bulb mark; open/focus; close hides; explicit Quit terminates | Tray, close, reopen and Quit tests per OS |
| Activity | No new bulb requests when unfocused, hidden or minimized; no background discovery | Fake transport records zero sends after deactivation; native events test |
| Discovery | Broadcast plus bounded automatic private IPv4 subnet probes, /22 or narrower override, max 64 concurrent probes | Simulated interfaces and UDP responders; /31 and /32 handling; cancellation |
| Device identity | Normalize MAC keys; recover IP changes; dedupe; retain missing lights as unreachable | Discovery fixtures and rediscovery merge tests |
| Rooms | Read `roomId`; local label override; All lights and per-room counts | Four simulated lights across three room IDs |
| List/detail | Stable selected light; room navigation; power/online status, brightness, IP and MAC | Headless interaction tests |
| Power | Explicit on/off | Fake UDP acknowledgment and read-back |
| Brightness | Integer 10–100 | Boundary and rejection tests |
| Temperature | Integer 1000–10000 K; mutually exclusive with RGB/scene | Boundary/mutual-exclusion tests |
| RGB | 0–255 per channel, clear warm/cool channels as current client does | Wire payload tests and color picker interaction |
| Scenes | Numeric ID 1–1000; no invented named catalogue | Input and packet tests |
| Speed | 10–200 | Input and packet tests |
| Safe settings | Read boolean power first; use setState and preserve state; refuse missing state | Off-light and failed-read regression tests |
| Verification | Match response method, validate result/error/success; read back; distinguish ack-only from verified | UDP malformed/mismatched/rejected/timeout tests |
| Refresh | ≥10s interval; separate loading; pause while editing/settings/write; generation guards; no stale overwrite | Fake clock, delayed reads and slider interaction |
| Controls | Sliders drag themselves, never the window; keyboard and focus support | Pointer/keyboard tests in all OS shells |
| Metadata | Names/rooms, UTF-8 byte limit 120, canonical MAC; persist locally | Round-trip, limits, atomic replacement failure tests |
| Transfer | Existing version-1 JSON, max 1MiB and 4096 entries; merge, imported labels win; no light writes | Import existing exports; USB/local-file workflow |
| Themes | All five stable IDs, defaults, remembered choice, exact palette source and native control styling | Screenshots per theme, restart preference, contrast checks |
| Assets | Bulb app/tray marks on all platforms, sidebar mark, scalable/multi-size icons | Package resource inspection and visual native checks |
| Feedback | Empty state, discover progress, unreachable state, errors and verification result | Headless states and fault injection |
| Packaging | macOS app, Windows package/executable, Linux launcher/package assets | Build matrix and installed-app smoke tests |
| Offline operation | No cloud/account/external sync; only user-triggered LAN discovery and gated polling | Network trace; no app telemetry/update service introduced |

## Architecture

Rust workspace: `core` contains state, typed commands, validation, canonical identity, metadata model and scheduling policy; `wiz` will contain UDP, interface discovery and response parsing; `desktop` will contain Rune views, native lifecycle/tray integration, worker ownership and file dialogs. A future `storage` module owns platform paths and transactional writes. Rust owns application state; no Go subprocess, Svelte, JavaScript bridge or WebView at runtime.

Keep network operations off the UI thread. Workers receive typed commands and emit typed events. The UI controller alone mutates selected device/drafts. Serialize writes per light and tag read responses with activity/device generations. Invalidate generations on edits, selection changes, writes and lifecycle changes. Use cancelable bounded scan queues; check activity before every request, not just at scan start. A request already in the OS socket may complete; its result must not overwrite an invalidated draft.

Retain current semantics where interacting with the detail panel pauses polling. Expose that pause accurately. Use native dialogs for JSON import/export. Keep preferences in a Rust-specific config location and import old metadata explicitly; never concurrently write the Wails `library.json`. WebView localStorage themes need an explicit migration choice because Rust cannot assume access to that store. Stable theme IDs and copied palettes enable manual selection parity.

## Migration phases and exit gates

1. **Foundation (this preparation):** inventory, hashes, icons, five palette exports, workspace and tested pure policies. Confirm Rune identity. Exit: core tests and fmt/clippy clean; all future parity requirements tracked.
2. **Framework feasibility:** pin Rune git revision; build a minimal native list/detail screen; validate sliders, focus/minimize/close hooks, timer/worker wakeups, image loading, dialogs, file handling and tray integration. Rune support for these must be established from actual APIs; use a compatible native adapter only where needed. Exit: macOS/Windows/Linux spike builds and native tray lifecycle evidence. Do not promise platform parity based solely on a successful macOS build.
3. **Protocol:** implement typed JSON transport, validation, safe writes/read-back, scanner/interface policy and fake responders. Port meaningful Go tests. Exit: wire-level parity, including read failures and acknowledgment-only outcomes, with no physical writes required.
4. **Application state/storage:** controller, refresh cancellation/revisions, canonical merge, metadata persistence and compatibility. Exit: old export imports losslessly; fault tests preserve previous files; inactive transport sends zero new packets.
5. **Rune UI:** native list/detail and all controls; rooms/settings; metadata dialogs; five themes and effects; icon/header/tray. Exit: deterministic headless rendering and interaction evidence for every visible state and theme; no slider/window drag regression.
6. **Integration and packaging:** connect lifecycle, tray and workers; build/install all OS packages, document prerequisites and Linux tray support. Exit: real read-only four-light/three-room check, separately authorized write smoke test, imports, restart and installed-package checks on each OS.
7. **Parity review:** trace every row to tests or evidence, record remaining limitations, compare with Wails side-by-side. Only then call the rewrite a replacement. Preserve Wails and export backups throughout.

## Improvements required by analysis

- Normalize compact, hyphenated and colon MAC forms before validation AND merging; the old backend's parser and frontend canonicalization accept different formats. Keep compatibility for ordinary old exports, reject ambiguous IDs explicitly.
- Enforce the 4096 limit on the merged library, not just the incoming file. Preserve existing metadata on errors. Use atomic replace semantics tested on Windows as well as Unix.
- Surface scan/enrichment errors instead of collapsing failures into an apparently successful empty scan. Keep discovered/total/unreachable counts separate; the old success message counts retained unreachable lights as discovered.
- Sort IPv4 numerically, not lexicographically. Do not turn a failed system-config enrichment into a loss of a valid pilot reading.
- Separate acknowledged-but-unverified from command rejection. Current `Execute` discards useful acknowledgment data when verification returns exit code 2.
- Treat a selected device disappearing from the filtered room list explicitly; clear or show the selection consistently.
- Do not persist a newly introduced remembered-device registry or automatic cross-computer sync without making that a separate product decision. Current missing-device retention lasts only for the process.

## Validation and release limitations

Core tests do not establish GUI/protocol/platform completeness. No physical lights are changed by preparation. Rune dependency and native platform prerequisites must be checked at the pinned revision. Packaging/signing/distribution credentials are separate from parity: existing macOS ad-hoc signing can be reproduced; notarization and Windows signing require release setup. Linux tray availability depends on the environment. No named scene catalogue or model capability database exists in the source app; these are not silently included in parity scope.

## Sources

Local owning files are listed above and hashed in `source-manifest.json`.
Rune framework reference: https://github.com/anomalyco/rune and its README, examples/hello and crates/rune/README.md. Consult the pinned checkout rather than assuming APIs from other Rust toolkits.
