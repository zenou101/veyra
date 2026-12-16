//! Behavioural parity with the C# guard: golden snapshots sealed by `DisplaySnapshotStore`,
//! argument quirks, and every decision path of `guard::run` against a simulated host.
//! These are simulated tests: no real display is touched.

use std::fs;
use std::path::PathBuf;
use veyra_guard::args::{self, GuardOptions};
use veyra_guard::checksum;
use veyra_guard::guard::*;
use veyra_guard::logfmt;
use veyra_guard::snapshot::{self, DisplayState, Snapshot};

fn golden(name: &str) -> String {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/golden")
        .join(format!("{name}.json"));
    fs::read_to_string(p).unwrap()
}

const CASES: [&str; 4] = [
    "two-displays",
    "negative-position",
    "unicode-and-empty",
    "negative-swedish-culture",
];

#[test]
fn every_csharp_sealed_snapshot_is_accepted() {
    for name in CASES {
        let snap =
            snapshot::parse_and_verify(&golden(name)).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert!(!snap.displays.is_empty());
    }
}

#[test]
fn ascii_sign_checksum_matches_csharp_for_invariant_cases() {
    for name in ["two-displays", "negative-position", "unicode-and-empty"] {
        let snap: Snapshot = serde_json::from_str(&golden(name)).unwrap();
        assert_eq!(
            checksum::compute(&snap),
            snap.checksum.clone().unwrap(),
            "{name}"
        );
    }
}

#[test]
fn swedish_culture_checksum_uses_unicode_minus() {
    let snap: Snapshot = serde_json::from_str(&golden("negative-swedish-culture")).unwrap();
    assert_ne!(checksum::compute(&snap), snap.checksum.clone().unwrap());
    assert_eq!(
        checksum::compute_with_sign(&snap, "\u{2212}"),
        snap.checksum.unwrap()
    );
}

#[test]
fn tampered_snapshot_is_refused() {
    let text = golden("two-displays").replace("165", "60");
    let err = snapshot::parse_and_verify(&text).unwrap_err();
    assert!(err.contains("integrity"), "{err}");
}

#[test]
fn every_single_field_edit_is_detected() {
    let base = golden("negative-position");
    for (from, to) in [
        ("2560", "2561"),
        ("144", "145"),
        ("-120", "-121"),
        ("270", "90"),
        ("\"token\"", "\"x\""),
        ("d-left", "d-lefT"),
    ] {
        if base.contains(from) {
            let err = snapshot::parse_and_verify(&base.replace(from, to));
            assert!(err.is_err(), "edit {from}->{to} was accepted");
        }
    }
}

#[test]
fn empty_corrupt_and_missing_input_is_refused() {
    assert!(snapshot::parse_and_verify("").is_err());
    assert!(snapshot::parse_and_verify("{").is_err());
    assert!(snapshot::parse_and_verify("null").is_err());
    assert!(snapshot::parse_and_verify("{\"displays\":[]}")
        .unwrap_err()
        .contains("empty"));
    assert!(snapshot::parse_and_verify("{\"displays\":[{}]}")
        .unwrap_err()
        .contains("integrity"));
    assert!(snapshot::try_load("Z:\\definitely\\missing.json")
        .unwrap_err()
        .contains("could not be read"));
    assert!(snapshot::parse_and_verify("{\"displays\":[{\"width\":1.5}]}").is_err());
    assert!(snapshot::parse_and_verify("{\"displays\":[{\"width\":99999999999}]}").is_err());
}

#[test]
fn checksum_comparison_ignores_case_and_bom_is_stripped() {
    let text = golden("two-displays");
    let lower = text.replace(
        &serde_json::from_str::<Snapshot>(&text)
            .unwrap()
            .checksum
            .unwrap(),
        &serde_json::from_str::<Snapshot>(&text)
            .unwrap()
            .checksum
            .unwrap()
            .to_lowercase(),
    );
    assert!(snapshot::parse_and_verify(&lower).is_ok());
    assert!(snapshot::parse_and_verify(&format!("\u{feff}{text}")).is_ok());
}

fn s(v: &[&str]) -> Vec<String> {
    v.iter().map(|x| x.to_string()).collect()
}

#[test]
fn args_match_csharp_parser() {
    let ok = args::parse(&s(&[
        "--snapshot",
        "a.json",
        "--pid",
        "42",
        "--confirm",
        "Local\\c",
        "--timeout",
        "20000",
    ]))
    .unwrap();
    assert_eq!(
        ok,
        GuardOptions {
            snapshot_path: "a.json".into(),
            process_id: 42,
            confirm_event: "Local\\c".into(),
            timeout_ms: 20000
        }
    );
    // default timeout, clamping, unparsable timeout becomes 0 then clamps to the 3000 minimum
    let base = ["--snapshot", "a", "--pid", "1", "--confirm", "c"];
    let with = |t: &[&str]| {
        args::parse(&s(&[&base[..], t].concat()))
            .unwrap()
            .timeout_ms
    };
    assert_eq!(with(&[]), 15000);
    assert_eq!(with(&["--timeout", "10"]), 3000);
    assert_eq!(with(&["--timeout", "999999"]), 120000);
    assert_eq!(with(&["--timeout", "abc"]), 3000);
    assert_eq!(with(&["--timeout", " 7000 "]), 7000);
    // missing or invalid required values, blank strings, odd trailing argument, unknown switches
    assert!(args::parse(&s(&[])).is_none());
    assert!(args::parse(&s(&["--snapshot", "a", "--pid", "0", "--confirm", "c"])).is_none());
    assert!(args::parse(&s(&["--snapshot", "a", "--pid", "-3", "--confirm", "c"])).is_none());
    assert!(args::parse(&s(&["--snapshot", "a", "--pid", "x", "--confirm", "c"])).is_none());
    assert!(args::parse(&s(&["--snapshot", "  ", "--pid", "1", "--confirm", "c"])).is_none());
    assert!(args::parse(&s(&["--snapshot", "a", "--pid", "1", "--confirm"])).is_none());
    assert!(args::parse(&s(&[
        "--other",
        "x",
        "--snapshot",
        "a",
        "--pid",
        "1",
        "--confirm",
        "c"
    ]))
    .is_some());
}

#[test]
fn log_line_uses_round_trip_format() {
    assert_eq!(
        logfmt::format_line((2026, 12, 5, 9, 4, 3, 7), 60, "hi"),
        "2026-12-05T09:04:03.0070000+01:00 hi"
    );
    assert_eq!(
        logfmt::format_line((2026, 1, 1, 0, 0, 0, 0), -330, "x"),
        "2026-01-01T00:00:00.0000000-05:30 x"
    );
}

#[cfg(windows)]
#[test]
fn devmode_layout_matches_the_csharp_struct() {
    // C# DevMode marshals to 220 bytes; DEVMODEW must be the same size for dmSize to be accepted.
    assert_eq!(
        std::mem::size_of::<windows_sys::Win32::Graphics::Gdi::DEVMODEW>(),
        220
    );
}

// ---- simulated host -------------------------------------------------------------------------

struct Sim {
    confirm_ok: bool,
    process_ok: bool,
    outcome: WaitOutcome,
    confirmed_after: bool,
    lock: Result<(), String>,
    snapshot: Result<Snapshot, String>,
    restore_ok: Vec<bool>,
    logs: Vec<String>,
    deleted: Vec<String>,
    restored: Vec<String>,
    lock_held: bool,
    lock_released: bool,
}

impl Sim {
    fn new() -> Sim {
        Sim {
            confirm_ok: true,
            process_ok: true,
            outcome: WaitOutcome::TimedOut,
            confirmed_after: false,
            lock: Ok(()),
            snapshot: snapshot::parse_and_verify(&golden("two-displays")),
            restore_ok: vec![true, true],
            logs: vec![],
            deleted: vec![],
            restored: vec![],
            lock_held: false,
            lock_released: false,
        }
    }
}

impl Host for Sim {
    fn log(&mut self, m: &str) {
        self.logs.push(m.to_string());
    }
    fn open_confirm(&mut self, _: &str) -> bool {
        self.confirm_ok
    }
    fn open_process(&mut self, _: u32) -> bool {
        self.process_ok
    }
    fn wait(&mut self, _: u32) -> WaitOutcome {
        self.outcome
    }
    fn is_confirmed(&mut self) -> bool {
        self.confirmed_after
    }
    fn acquire_display_lock(&mut self, _: u32) -> Result<(), String> {
        self.lock.clone().map(|_| {
            self.lock_held = true;
        })
    }
    fn release_display_lock(&mut self) {
        self.lock_held = false;
        self.lock_released = true;
    }
    fn restore(&mut self, st: &DisplayState) -> RestoreResult {
        assert!(
            self.lock_held,
            "restore must run under the display-change lock"
        );
        let i = self.restored.len();
        self.restored.push(st.gdi_device_name.clone().unwrap());
        let ok = self.restore_ok.get(i).copied().unwrap_or(true);
        RestoreResult {
            success: ok,
            message: if ok { "ok".into() } else { "boom".into() },
        }
    }
    fn read_snapshot(&mut self, _: &str) -> Result<Snapshot, String> {
        self.snapshot.clone()
    }
    fn delete_file(&mut self, p: &str) -> Result<(), String> {
        self.deleted.push(p.into());
        Ok(())
    }
}

fn opts() -> GuardOptions {
    GuardOptions {
        snapshot_path: "snap.json".into(),
        process_id: 7,
        confirm_event: "Local\\Veyra.Confirm.t".into(),
        timeout_ms: 5000,
    }
}

#[test]
fn confirmed_leaves_display_alone_and_removes_snapshot() {
    let mut h = Sim::new();
    h.outcome = WaitOutcome::Confirmed;
    assert_eq!(run(&mut h, &opts()), EXIT_OK);
    assert!(h.restored.is_empty());
    assert_eq!(h.deleted, ["snap.json"]);
}

#[test]
fn timeout_reverts_every_display_and_cleans_up() {
    let mut h = Sim::new();
    assert_eq!(run(&mut h, &opts()), EXIT_OK);
    assert_eq!(h.restored.len(), 2);
    assert_eq!(h.deleted, ["snap.json"]);
    assert!(h.lock_released);
    assert!(h
        .logs
        .iter()
        .any(|l| l == "Reverting because confirmation timed out."));
}

#[test]
fn app_exit_reverts_but_a_simultaneous_confirmation_is_honoured() {
    let mut h = Sim::new();
    h.outcome = WaitOutcome::ProcessExited;
    assert_eq!(run(&mut h, &opts()), EXIT_OK);
    assert_eq!(h.restored.len(), 2);

    let mut h = Sim::new();
    h.outcome = WaitOutcome::ProcessExited;
    h.confirmed_after = true;
    assert_eq!(run(&mut h, &opts()), EXIT_OK);
    assert!(h.restored.is_empty());
}

#[test]
fn failed_wait_never_counts_as_confirmation() {
    let mut h = Sim::new();
    h.outcome = WaitOutcome::Failed;
    h.confirmed_after = true;
    assert_eq!(run(&mut h, &opts()), EXIT_OK);
    assert_eq!(h.restored.len(), 2);
}

#[test]
fn missing_event_or_dead_process_reverts_immediately() {
    let mut h = Sim::new();
    h.confirm_ok = false;
    assert_eq!(run(&mut h, &opts()), EXIT_OK);
    assert_eq!(h.restored.len(), 2);

    let mut h = Sim::new();
    h.process_ok = false;
    assert_eq!(run(&mut h, &opts()), EXIT_OK);
    assert_eq!(h.restored.len(), 2);
}

#[test]
fn bad_snapshot_is_refused_and_nothing_is_changed() {
    let mut h = Sim::new();
    h.snapshot = Err("The recovery snapshot failed its integrity check.".into());
    assert_eq!(run(&mut h, &opts()), EXIT_SNAPSHOT_REFUSED);
    assert!(h.restored.is_empty() && h.deleted.is_empty());
}

#[test]
fn lock_unavailable_changes_nothing_and_keeps_snapshot() {
    let mut h = Sim::new();
    h.lock = Err("busy".into());
    assert_eq!(run(&mut h, &opts()), EXIT_LOCK_UNAVAILABLE);
    assert!(h.restored.is_empty() && h.deleted.is_empty());
}

#[test]
fn partial_restore_failure_reports_six_keeps_snapshot_and_releases_lock() {
    let mut h = Sim::new();
    h.restore_ok = vec![true, false];
    assert_eq!(run(&mut h, &opts()), EXIT_RESTORE_FAILED);
    assert_eq!(
        h.restored.len(),
        2,
        "a failure must not stop the remaining displays"
    );
    assert!(
        h.deleted.is_empty(),
        "snapshot must survive a failed restore"
    );
    assert!(h.lock_released);
}
