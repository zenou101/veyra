# veyra-guard (Rust port of Veyra.DisplayGuard)

An **opt-in** Rust build of the out-of-process display recovery guard. The C# `Veyra.DisplayGuard`
stays the default and is not removed. The Rust guard is used only when `VEYRA_GUARD=rust` is set and
`veyra-guard.exe` sits next to the app (`DisplayGuardSession.ResolveGuardPath`).

## Why this component

It is a separate process with a tiny, fixed contract, it must start fast at the riskiest moment, and it
should not depend on the .NET runtime being healthy. The release exe is about 200 KB with no runtime.
Nothing else in Veyra was found to benefit measurably from Rust (see the migration assessment).

## Contract preserved from the C# guard

- Command line: `--snapshot <path> --pid <n> --confirm <event> [--timeout <ms>]` (timeout clamped 3000-120000).
- Snapshot: camelCase JSON, SHA-256 checksum over the same payload string, upper-case hex, refused on mismatch.
- Named objects: event `Local\Veyra.Confirm.<token>`, mutex `Local\Veyra.DisplayChange` (3 s wait, abandoned = acquired).
- Exit codes: 0 ok, 2 bad args, 3 snapshot refused, 4 lock unavailable, 5 unexpected, 6 restore failed.
- Restore: `EnumDisplaySettingsExW(ENUM_CURRENT_SETTINGS)`, same DEVMODE fields, `CDS_UPDATEREGISTRY`.
  A missing display is never replaced by an invented mode. Log: `%LOCALAPPDATA%\Veyra\logs\display-guard.log`.

## Documented behavioural differences

1. **Negative-number culture.** C# appends ints with the current culture, so a user whose culture has a
   non-ASCII minus (for example sv-SE, U+2212) gets that sign in the checksum. Rust verifies with ASCII
   `-`, U+2212 and U+2011, so such users keep recovery. Covered by a golden file sealed under sv-SE.
2. **Simultaneous confirm and app exit.** If the app confirms and exits together, Rust honours the
   confirmation (it re-checks the event); a failed wait is never treated as a confirmation.
3. **Unopenable app process.** Any failure to open the app process reverts. C# reverts only when the
   process does not exist and otherwise crashes with exit 5 without reverting.
4. **Malformed JSON shapes** (for example `displays: null`) are refused (exit 3) instead of crashing (exit 5).
5. One extra log line, `Waiting up to N ms for confirmation.`

Faithfully kept quirks: an unparsable `--timeout` becomes 3000 ms; unknown switches are ignored;
`displayFlags` is part of the checksum but not applied on restore.

## Build and test

```
cd native/veyra-guard
cargo build --release          # target/release/veyra-guard.exe
cargo test                     # 18 tests: golden snapshots, args, every decision path (simulated host)
cargo clippy --all-targets -- -D warnings
powershell -File scripts/parity-smoke.ps1   # runs C# and Rust guards side by side on real events/mutex/processes
```

Golden snapshots in `tests/golden` are written by the C# store (`GuardGoldenSnapshotTests`,
regenerate with `VEYRA_WRITE_GOLDEN=1`). Both languages must accept the same files.

## Verification status (be precise)

| Check | Result |
| --- | --- |
| Rust unit/parity tests | 18 pass |
| C# suite incl. 2 new golden tests | 58 pass |
| C# vs Rust smoke, 6 scenarios on real Windows objects | identical exit codes |
| Real display revert with Rust guard | **Verified once, 2026-12-16**: RX 7800 XT, LS24AG32x 1920x1080, 165 -> 60 Hz via GuardHarness with VEYRA_GUARD=rust, unconfirmed; the Rust guard restored 165 Hz on its 25 s timeout (log: "Restored ... @165"). Single display, single run; portrait/multi-monitor and the Keep/Revert dialog not tested |
| Rust Anything | Not used for this unit: it is an exe, not a library, and Rust Anything's C# bridge needs `public static` pure methods (no `profile`/`shadow` for C#). The C# store served as the oracle through golden files instead |
| Memory/handle leaks | Handles are RAII (`Owned`); not measured with a leak tool |

### Open issue: first-launch stall with Norton

On the development machine (Norton active) `Process.Start` of **any** unsigned freshly built Rust exe
that keeps running (even a bare `sleep`) blocked the launcher for about the exe's run length, while the
C# guard did not. It is not caused by guard code (reproduced with a 1-line Rust program). Until the
binary is signed and tested through the real app, keep the Rust guard opt-in and verify
`DisplayGuardSession.Start` returns promptly on the target machine.

## Before making it the default

Hardware rollback test with `tools/Veyra.GuardHarness` and `VEYRA_GUARD=rust`, code signing, packaging
(`scripts/package.ps1` does not ship the Rust exe yet), and a launch-latency check with the user's antivirus.
