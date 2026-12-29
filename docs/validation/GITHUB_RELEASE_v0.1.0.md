# GitHub v0.1.0 release record

Repository: https://github.com/littleli/uueyeomega. Public source under the [MIT license](../../LICENSE), copyright Aleš Najmann. The Rust workspace is the repository root; the Wails reference, local build outputs, metadata and test artifacts were not imported.

## Publication follow-up

The owner subsequently authorized publication. [v0.1.0](https://github.com/littleli/uueyeomega/releases/tag/v0.1.0) is now published as a pre-release, with the original assets and tag unchanged. All 11 attachments were downloaded over fresh unauthenticated HTTP connections; all nine distributables matched SHA256SUMS and the release manifest. ZIP integrity and portable archive payload checks passed. Anonymous evidence is under `artifacts/public-v0.1.0/` (not committed). The draft-stage description below is historical; current public access has been established.

## Hosted results

[Release workflow run 52422620498](https://github.com/littleli/uueyeomega/actions/runs/52422620498) passed all required jobs and draft assembly at commit `f352b7fff2e5aef7c1dedabc226fb2a4073d96d3`. [Main-branch checks](https://github.com/littleli/uueyeomega/actions/runs/52422621426) also passed. All four platform jobs ran the 54 source tests; Linux jobs additionally enforced formatting, strict Clippy and local documentation links.

| Target | Hosted package evidence |
| --- | --- |
| Linux x64 | Native CPU build in Debian 12 container; Debian install/render/virtual X11/uninstall-preservation and actual AppImage smoke passed |
| Linux ARM64 | Same matching-architecture build and smoke checks passed |
| macOS ARM64 | Optimized native app build, ad-hoc signature verification and ZIP creation passed; downloaded executable rendered the offline demo successfully on the local Mac |
| Windows x64 MSVC | Native build/resources, installer, portable ZIP, installed offline render, reinstall/uninstall and locked-executable preservation checks passed |

Windows interactive desktop testing was explicitly disabled, so tray/dialog/native UI persistence acceptance remains pending. The heavy nested Linux desktop suites were opt-in and skipped in this release run; their prior local evidence is retained separately. No physical lights were changed. Public signing/notarization, x64 Linux full desktop acceptance, Intel macOS and broader HiDPI/multi-monitor cases remain separate work.

The initial readiness run found a workflow path error: ARM64 packages were built correctly but the old smoke command looked in the x64 output directory. Architecture-derived paths were fixed before this successful release run. The native Windows/macOS source and package jobs in the initial readiness run also passed.

## Draft and assets

[v0.1.0 draft pre-release](https://github.com/littleli/uueyeomega/releases/tag/v0.1.0) contains nine distributables:

- macOS ARM64 app ZIP.
- Windows x64 MSVC installer and portable ZIP.
- Linux x64 Debian, portable tar and AppImage.
- Linux ARM64 Debian, portable tar and AppImage.

SHA256SUMS and release-manifest.json accompany them. The manifest identifies the exact build commit and workflow run. The workflow created the lightweight tag only after successful package jobs and did not publish the release. Draft access requires repository write access; anonymous release-asset download verification is deferred until deliberate publication.

The [release procedure](../development/GITHUB_RELEASES.md) supports tag-triggered builds or a manual draft-preparation run. It refuses to modify a published release on retry. Only the release-assembly job has repository write permission. Build artifacts retain evidence separately from user-facing release assets.

After assembly, all nine actual draft attachments were downloaded with authenticated access. Their sizes and SHA256 hashes match release-manifest.json and SHA256SUMS, ZIP CRC checks pass, and the tag resolves to the same commit as the manifest. Windows PE/icon/version/DPI resources were rechecked from the downloaded portable ZIP. Local evidence is under `artifacts/github-release-v0.1.0/` and `artifacts/github-readiness/` (not committed).
