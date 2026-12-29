# Refresh stability investigation

Validation record: results and follow-ups below retain their chronology. See [current platform support](../SUPPORT.md) and the [documentation index](../INDEX.md#validation-records). Commands and evidence paths are relative to the project root unless stated otherwise.

## Reproduced failure and scope

A five-minute, single-attempt, read-only baseline reproduced two failed `getPilot` reads out of 93. Both were from `192.168.0.206`, at approximately 701 ms, with macOS error 35 (`Resource temporarily unavailable`). The successful requests had a median around 102 ms and 95th percentile around 307 ms.

This demonstrates transient receive timeouts, not a confirmed bulb disconnection. It does not establish whether a request, reply, Wi-Fi scheduling or firmware behavior caused the missing response. The application bug was treating one such missed response as immediate evidence that the light was unreachable. The original all-lights-offline episode did not have request diagnostics, so it cannot be conclusively assigned the same physical cause.

The fourth light (`.66`) returned during native observation. The baseline intentionally kept its original three target addresses; the post-fix and native tests include all four. Baseline/post-fix counts therefore describe these observed runs, not a controlled estimate of network packet-loss probability.

## Observed results

| Run | Read span | Reads | Unrecovered failures | Live retries | p95 latency |
|---|---:|---:|---:|---:|---:|
| Original single-attempt CLI baseline (3 lights) | 5.0 min | 93 | 2 | 0 | 307.1 ms |
| Bounded-refresh CLI (4 lights) | 10.5 min | 256 | 0 | 0 | 137.6 ms |
| Uninterrupted native soak (4 lights) | 15.3 min | 372 | 0 | 0 | 184.1 ms |

The native-only portion lasted 6.8 minutes and included 164 reads, all successful. The native run retained four reachable lights. No first-attempt timeout occurred in either post-fix live run, so no live retry recovery is claimed; recovery was exercised by deliberate dropped-reply UDP tests.

A subsequent native minimize/resume check produced no new refresh cycles during 37.2 seconds minimized. The first 8 reads after reactivation succeeded without changing reachability. This native pause happened between cycles; in-flight cancellation is covered by deterministic UDP tests.

The native single-attempt diagnostic baseline also recorded 80/80 successful reads over 3.2 minutes. Its clean result does not invalidate the independently reproduced CLI timeouts. The full post-fix native log includes additional lifecycle checks; `native-soak.jsonl` is the frozen uninterrupted subset used in the table, not a second independent run.

Resident memory was 174,928 KiB at process age 06:22 and 174,944 KiB at 13:53 (a 16 KiB difference); these two observations show no obvious growth but are not a leak proof.

All 38 automated tests, formatting and strict Clippy checks pass. The ordinary macOS review bundle was rebuilt, ad-hoc signature verified, and its temporary diagnostic environment removed. Original Wails source hashes are unchanged. No light-setting commands were sent.

Raw results and the machine-readable summary are in `artifacts/stability/summary.json`; interval metadata is in `phases.json`.

## Change

- Refresh reads retain the original 700 ms receive deadline.
- A receive timeout alone permits one more `getPilot` request, after a 150 ms backoff. Each light has at most two attempts per refresh.
- Both failed attempts still mark a light unreachable and surface the error. This is bounded recovery, not indefinite retention of stale online state.
- Device rejections and structurally invalid pilot payloads do not trigger recovery. Unrelated or unparseable datagrams are ignored under the original per-request deadline.
- On/off/settings writes, power-preservation reads and post-write verification are unchanged and are never automatically resent by this recovery path.
- Activity epochs invalidate in-flight reads and backoff when focus/visibility changes. Restoring focus cannot revive a previous interval's retry. Cancelled reads are excluded from reachability updates.
- Polling remains ten seconds, with no overlapping refresh batches.

## Diagnostics and reproducibility

Request observations record latency, local UDP source port, request phase, OS error code/kind, cancellation, and every retry attempt. Native logs also record activity transitions and accepted/discarded refresh results. Logging is opt-in and local; normal builds do not enable a diagnostic file.

```sh
# Five-minute baseline using the single-attempt protocol path:
cargo run -p uueyeomega-wiz --example soak -- artifacts/stability/baseline.jsonl 31 192.168.0.45 192.168.0.157 192.168.0.206

# Ten-minute refresh-policy test (all four current addresses):
cargo run -p uueyeomega-wiz --example soak -- artifacts/stability/post-fix.jsonl 61 --refresh 192.168.0.45 192.168.0.66 192.168.0.157 192.168.0.206

# Native run, kept foreground for automatic polling:
UUEYEOMEGA_DIAGNOSTICS="$PWD/artifacts/stability/native-post-fix.jsonl" ./scripts/package-macos.sh
open dist/UuEyeOmega.app

python3 scripts/analyze-stability.py artifacts/stability/baseline.jsonl artifacts/stability/post-fix.jsonl artifacts/stability/native-baseline.jsonl artifacts/stability/native-post-fix.jsonl
```

The recorded CLI post-fix run was initially requested for 91 cycles, then intentionally terminated after 64 complete cycles (256 reads, 10.5 minutes) to permit a native-only interval. Its signal exit is a test-phase transition, not an application crash. Every completed cycle was flushed to disk. The native app continues through that transition.

To restore the ordinary review bundle with logging disabled:

```sh
env -u UUEYEOMEGA_DIAGNOSTICS ./scripts/package-macos.sh
```

## Deterministic regressions

Fake UDP peers verify dropped-first-reply recovery, a two-timeout bound, rejection/invalid-payload behavior, activity cancellation including immediate reactivation, stale epochs sending no packets, and write timeouts issuing exactly one `setPilot`. Controller tests preserve reachability when a failure belongs to an old activity generation. No physical setting changes are needed for these tests.

## Limits

A finite LAN soak cannot prove packet loss will never occur. Fault-injection tests establish recovery behavior even if a later live run happens to have no misses. CLI/native tests initially overlap, so the final native-only interval is tracked separately in `artifacts/stability/phases.json`. Windows/Linux packaging remains paused; no work on those packages was included in this investigation.
