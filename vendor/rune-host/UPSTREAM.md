# Narrow downstream host compatibility patch

Source: https://github.com/anomalyco/rune/tree/1363c42c1497a0cc8b4a48d333b6ef8428d38692/crates/rune-host
License: upstream MIT; see LICENSE. All other Rune dependencies remain on the same git revision.

This crate is vendored because the pinned host binds only zxdg_exporter_v2, while Mutter 43 offers only v1. The source change in `src/platform/wayland/foreign/wire.rs` prefers v2 and falls back to v1, sharing the existing export lifetime, focus and teardown state machine. `foreign/v1.rs` was produced by the pinned Rune offline generator's `--external` mode from the upstream Wayland protocols 1.31 XML in `packaging/linux/protocols/xdg-foreign-unstable-v1.xml`; the generated FFI module explicitly permits the same unsafe descriptor bindings as upstream.

Protocol source: https://gitlab.freedesktop.org/wayland/wayland-protocols/-/raw/1.31/unstable/xdg-foreign/xdg-foreign-unstable-v1.xml
XML SHA256: bf5ea82077193a03b511e04f483a2a1bcf7f91e3e93bc550be4a69a74c0ad571

`Cargo.toml` normalizes workspace inheritance to explicit dependencies on the original pinned git source, with a private standalone workspace. It does not upgrade the framework or edit Cargo's shared checkout. Baseline upstream `hidden_glob_reexports` and `unused_imports` warnings are allowed here (the git dependency normally has dependency warning caps); other inherited lints remain intact.

The local source snapshot permits reproducible builds and a reviewable patch without mutating global Cargo caches. Remove the root `[patch]` entry and this crate once the pinned framework supports the required compositor protocol itself. The native GNOME v1 and KDE v2 integration evidence is tracked in the project's Wayland validation report.
