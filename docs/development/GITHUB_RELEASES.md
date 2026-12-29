# GitHub builds and draft releases

Repository: https://github.com/littleli/uueyeomega. The Rust workspace is the repository root. The application is MIT-licensed, copyright Aleš Najmann; vendored and bundled third-party licenses remain separate.

## Checks

`Checks` runs on pushes to main and pull requests: formatting, strict Clippy, workspace tests and local documentation links. Pull-request jobs have read-only repository permissions.

`Desktop packages` supports manual execution and version-tag pushes. It builds optimized packages for macOS ARM64, Windows x64 MSVC, Linux x64 and Linux ARM64. Linux builds run in Debian 12 containers on matching hosted CPU architectures. Heavy Linux desktop suites are opt-in manual jobs. Hosted build/render/installer success is not a claim that interactive tray/dialog behavior has passed on that runner.

## Draft release procedure

1. Update the Cargo workspace version and release notes under `docs/releases/vVERSION.md`. Keep native platform version fields valid.
2. Push and verify source checks. A manual packaging run can validate all four targets before tagging.
3. Create and push a matching `vVERSION` tag pointing to the intended source commit.
4. Tag-triggered packaging runs all required builds and verification. Alternatively, manually run Desktop packages with prepare_release=true and a matching release_tag; after successful builds it creates the tag at the exact tested commit before drafting the release. The assembly script requires the tag to match Cargo's version and exactly nine expected distributables.
5. The release job creates a **draft pre-release** with all nine assets, SHA256SUMS and release-manifest.json. It does not publish it. Reruns may replace assets only while the release is still a draft; published releases are not modified by that path.
6. Review artifacts, release notes and actual platform validation boundaries. Publish deliberately through GitHub when ready. After publication, verify anonymous downloads and update the user-facing installation links.

Only release assembly receives repository write permission. Build artifacts retain diagnostic evidence and the prepared Windows kit separately from the end-user release assets. `target/`, `dist/` and local `artifacts/` do not belong in source control.

## Initial v0.1.0

The first release is intentionally a pre-release: public signing/notarization, Windows interactive desktop acceptance and broader native desktop/hardware validation are independent of packaging. See [platform support](../SUPPORT.md) and [release notes](../releases/v0.1.0.md). The [initial proposal](GITHUB_RELEASE_PLAN.md) records the planning context; public visibility, MIT licensing and Aleš Najmann's copyright attribution were subsequently approved.
