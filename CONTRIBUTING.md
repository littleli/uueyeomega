# Contributing to UuEyeOmega

The project is a Rust workspace using Anomaly's Rune native UI toolkit. Start with [building and running](docs/development/BUILDING.md), then [architecture](docs/development/ARCHITECTURE.md). Package generation and platform prerequisites are covered in [packaging](docs/development/PACKAGING.md).

Run commands from the project root:

```sh
cargo test --locked --workspace
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
```

Transport tests use local UDP fixtures, not physical lights. Native GUI regressions require an appropriate desktop and the isolated fixture setup described in the [validation index](docs/INDEX.md#validation-records). Do not run installer/uninstaller smoke scripts on a normal workstation; use their disposable environments. The offline demo is suitable for UI exploration, but does not establish native tray, dialog or focus behavior.

Preserve foreground-only communication, power-preserving light writes, ID-based room identity, metadata compatibility and isolated test configuration. Physical-light write tests require a deliberate acceptance session; normal UI/regression work uses simulated devices.

## Documentation conventions

- Keep the root [README](README.md) for users: purpose, installation, first use, two essential Cargo commands and help links.
- Put usage and recovery instructions in the [user guide](docs/USER_GUIDE.md), [installation guide](docs/INSTALL.md) and [troubleshooting](docs/TROUBLESHOOTING.md).
- Maintain current availability/verification boundaries in [platform support](docs/SUPPORT.md).
- Put architecture/build/packaging detail under `docs/development/`, chronological migration material under `docs/migration/`, and test evidence under `docs/validation/`.
- Preserve historical reports and their limitations. New evidence can supersede an earlier result explicitly; do not turn prepared scripts, cross-builds or headless renders into native-execution claims.
- Use repository-relative Markdown links. After moving a document, check inbound links, relative outbound links and any script that reads it by path.

Run `python3 scripts/check-doc-links.py` to check local documentation links, images and heading anchors after edits. External URLs are outside that offline check.

The [documentation index](docs/INDEX.md) lists all guides and reports. The [migration plan](docs/migration/MIGRATION_PLAN.md) remains the parity acceptance checklist.
