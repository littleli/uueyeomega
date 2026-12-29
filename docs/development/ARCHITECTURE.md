# Architecture

UuEyeOmega is a native Rust/Rune desktop application. Rust owns the application state and rendering tree; there is no Go subprocess, Svelte bridge or WebView at runtime. The previous Wails project remains a separate reference implementation.

## Workspace

| Component | Responsibility |
| --- | --- |
| `crates/core` | Light/metadata types, validation, canonical MAC identity, theme/activity policies and local storage |
| `crates/wiz` | IPv4 UDP protocol, response matching, bounded discovery and transport activity gate |
| `crates/desktop` | Rune views/widgets, workers/events, drafts, room filters, refresh scheduling and lifecycle/tray integration |
| `assets` | Theme palettes and application/tray icons |
| `scripts` / `packaging` | Native/container builds and isolated validation runners |
| `vendor/rune-host` | Narrow pinned host compatibility patch; see [provenance](../../vendor/rune-host/UPSTREAM.md) |

## State and network behavior

The UI thread owns state. Background workers send typed events; generation/activity checks reject stale results after edits, selection changes, writes or lifecycle changes. Refresh runs at a minimum ten-second cadence without overlapping batches and pauses during editing, settings, writes and inactivity. Receive timeouts get one bounded refresh-only retry; writes are not automatically resent. The [stability report](../validation/REFRESH_STABILITY.md) records timing and fault evidence.

Commands preserve reported power when changing other settings and refuse writes if power cannot be read. Read-back distinguishes verified, acknowledged-but-unverified and rejected outcomes. Reads and writes are separate requests, so another controller can race them. Discovery combines broadcast and bounded private-subnet probes; missing known lights are retained for the session, and known IDs survive failed enrichment.

## Identity and storage

Device metadata uses canonical MAC keys. Shared room names are keyed by reported WiZ room IDs; typed room selection separates identity from display labels. Legacy labels are used only where no ID is available. The [room report](../validation/ROOMS_AND_CAPABILITIES.md) records capability and identity findings.

The version-1 JSON library supports an optional `rooms` map and validates UTF-8 byte lengths, canonical identity, file size and merged-entry limits. Storage uses atomic replacement. Imports merge matching labels, with imported entries winning, and never write physical light settings. Rust configuration is separate from Wails; users explicitly import metadata and choose their theme again. File locations and transfer steps are in the [user guide](../USER_GUIDE.md#local-data).

## Native shell

Focus and visibility jointly gate light transport. Closing hides only when a tray host is confirmed; otherwise it quits. Host loss restores an app previously closed to tray. Wayland activation tokens are forwarded when available. Native chooser requests have explicit titles and exported parent handles; the local host patch adds xdg-foreign v1 fallback while retaining v2 preference.

A pending chooser replaces the main controls with a waiting view, blocks application shortcuts and disables transport regardless of parent focus. This protects interaction on KDE 5.27 without modifying compositor policy. Native focus and geometry evidence is indexed under [validation](../INDEX.md#validation-records).

For implementation chronology and the feature-by-feature parity baseline, see [migration notes](../migration/IMPLEMENTATION_NOTES.md), [progress history](../migration/PROGRESS.md) and the [migration plan](../migration/MIGRATION_PLAN.md).
