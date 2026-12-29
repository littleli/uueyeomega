# Proposed GitHub repository and releases

This records the approved plan. Public repository creation, MIT licensing (Aleš Najmann) and a draft v0.1.0 pre-release were authorized; see workflow results for execution status. At the readiness check the local project was not yet a Git repository. The public repository and initial import have since been created; [current release procedure](GITHUB_RELEASES.md) documents the implemented workflow. The authenticated GitHub account is `littleli`; `littleli/uueyeomega` returned 404 during the readiness check. No remote repository, branch, tag or release was created.

## Repository

Recommended name: `littleli/uueyeomega`. Put this Rust workspace at the repository root, preserving the Wails project separately. The public title remains UuEyeOmega; toolkit names do not need to be part of the repository name.

Before importing, choose repository visibility and an application license. Public with MIT is the proposed default, subject to the owner's choice. The vendored Rune license is a third-party notice and is not an application license. Preserve its license and patch provenance. Replace machine-specific examples with generic examples suitable for a public checkout; keep source, assets and documentation, while excluding build outputs, local evidence and caches using the existing ignore rules.

The first import should include Cargo.lock, the pinned toolchain/dependencies, vendored host patch, user-facing README and the reorganized guides. Add repository metadata and a support/issue path once the repository exists. Do not invent signing identities, support addresses or published download links.

## Workflow split

1. `ci.yml`: push/PR checks for formatting, strict Clippy, tests and local documentation links. Keep PR jobs read-only and offline with respect to physical lights.
2. Packaging: manually runnable plus tag-triggered builds from the exact selected ref. Retain the existing package verification scripts and add the missing platform/architecture jobs.
3. Desktop integration: manual expensive Linux desktop tests and optional appropriate interactive/self-hosted Windows/macOS tests. A hosted build or offline rendering job does not substitute for unlocked-desktop tray/dialog acceptance.
4. Release assembly: depends on all required package/verification jobs, downloads their exact outputs, generates a single release manifest/checksum list, and attaches only distributables to a draft release. Keep evidence as Actions artifacts rather than user download assets.

Proposed initial build matrix:

| Target | Hosted environment | Deliverables |
| --- | --- | --- |
| macOS ARM64 | macOS ARM64 runner | Optimized app ZIP and checksums; ad-hoc signing until proper signing/notarization is arranged |
| Windows x64 MSVC | Windows x64 runner | NSIS installer, portable ZIP and checksums; installer/resource/offline tests |
| Linux x64 | x64 Ubuntu host with Debian 12 build container | Debian, portable tar, AppImage and checksums |
| Linux ARM64 | ARM64 Ubuntu host with Debian 12 build container | Same native-architecture package formats and checksums |

Use explicit supported runner labels and pinned action revisions. The existing project Rust 1.99.0 download endpoint was reachable in the readiness check. Run the workflows remotely before claiming CI is established; clean hosted environments may reveal requirements absent from warmed local caches. macOS packaging currently defaults to a debug review app; release CI must explicitly request the optimized build.

GitHub's [hosted runner reference](https://docs.github.com/en/actions/reference/runners/github-hosted-runners) currently lists ARM64 Linux and macOS standard runners, alongside x64 Linux/Windows. Public/private runner usage and allowances differ, so choose visibility before enabling a large matrix.

## First release

Recommend tag `v0.1.0`, matching the current workspace version, with the GitHub release marked as a **pre-release**. Build a draft with all required assets before publication. This avoids inventing a beta version string that the existing native version-resource scripts have not yet been adapted to accept.

Release automation should verify that the tag matches Cargo's version and remove hard-coded package-version assumptions where necessary. Test from clean builds, not the current local dist directory. Stage checksums, smoke results and short release notes containing actual platform verification limits. Native Windows acceptance, public signing/notarization and native x64 Linux desktop validation remain separate gates.

After review, publish the pre-release, verify anonymous asset downloads, then update README/installation links to the real release location. Future public releases can be driven by version tags through the same draft-first process. Avoid automatic public publication on every push.

GitHub supports draft and pre-release workflows with attached assets; see [release management](https://docs.github.com/en/repositories/releasing-projects-on-github/managing-releases-in-a-repository). Event/manual triggers are described in [workflow triggering](https://docs.github.com/en/actions/how-tos/write-workflows/choose-when-workflows-run/trigger-a-workflow).

## Decisions before execution

- Public or private repository?
- Application license and copyright attribution?
- Confirm draft `v0.1.0` pre-release as the first publication target.

Repository creation, initial push, hosted CI runs and release publication have not been performed by preparing this plan.
