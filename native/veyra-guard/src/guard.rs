//! The guard's decision logic, independent of Windows. Exit codes match the C# guard:
//! 0 confirmed or reverted, 2 bad arguments, 3 snapshot refused, 4 display lock unavailable,
//! 5 unexpected failure, 6 a display could not be restored.

use crate::args::GuardOptions;
use crate::snapshot::{self, DisplayState};

pub const EXIT_OK: i32 = 0;
pub const EXIT_BAD_ARGS: i32 = 2;
pub const EXIT_SNAPSHOT_REFUSED: i32 = 3;
pub const EXIT_LOCK_UNAVAILABLE: i32 = 4;
pub const EXIT_UNEXPECTED: i32 = 5;
pub const EXIT_RESTORE_FAILED: i32 = 6;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaitOutcome {
    Confirmed,
    ProcessExited,
    TimedOut,
    /// The wait itself failed; treated as a reason to revert, never as a confirmation.
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestoreResult {
    pub success: bool,
    pub message: String,
}

pub trait Host {
    fn log(&mut self, message: &str);
    /// Opens the named confirmation event created by the app. False when it cannot be opened.
    fn open_confirm(&mut self, name: &str) -> bool;
    /// Opens the app process for waiting. False when it is gone or cannot be opened.
    fn open_process(&mut self, pid: u32) -> bool;
    fn wait(&mut self, timeout_ms: u32) -> WaitOutcome;
    /// Non-blocking re-check of the confirmation event.
    fn is_confirmed(&mut self) -> bool;
    fn acquire_display_lock(&mut self, timeout_ms: u32) -> Result<(), String>;
    fn release_display_lock(&mut self);
    fn restore(&mut self, state: &DisplayState) -> RestoreResult;
    fn read_snapshot(&mut self, path: &str) -> Result<snapshot::Snapshot, String> {
        snapshot::try_load(path)
    }
    fn delete_file(&mut self, path: &str) -> Result<(), String>;
}

pub fn run(host: &mut dyn Host, options: &GuardOptions) -> i32 {
    if !host.open_confirm(&options.confirm_event) {
        host.log("Confirmation event was not available; reverting immediately.");
        return revert(host, &options.snapshot_path);
    }

    if !host.open_process(options.process_id) {
        host.log("The main process had already exited; reverting.");
        return revert(host, &options.snapshot_path);
    }

    host.log(&format!(
        "Waiting up to {} ms for confirmation.",
        options.timeout_ms
    ));
    match host.wait(options.timeout_ms) {
        WaitOutcome::Confirmed => confirmed(host, &options.snapshot_path),
        outcome => {
            // If the confirmation landed at the same moment the app exited, honour it: the user
            // kept the change and must not be reverted.
            if outcome != WaitOutcome::Failed && host.is_confirmed() {
                return confirmed(host, &options.snapshot_path);
            }
            let reason = match outcome {
                WaitOutcome::TimedOut => "confirmation timed out",
                WaitOutcome::ProcessExited => "the main process exited",
                _ => "waiting for confirmation failed",
            };
            host.log(&format!("Reverting because {reason}."));
            revert(host, &options.snapshot_path)
        }
    }
}

fn confirmed(host: &mut dyn Host, snapshot_path: &str) -> i32 {
    host.log("Change confirmed by the main process; the display is left as it is.");
    cleanup(host, snapshot_path);
    EXIT_OK
}

fn revert(host: &mut dyn Host, snapshot_path: &str) -> i32 {
    let snapshot = match host.read_snapshot(snapshot_path) {
        Ok(s) => s,
        Err(error) => {
            host.log(&format!("Recovery refused: {error}"));
            return EXIT_SNAPSHOT_REFUSED;
        }
    };

    if let Err(error) = host.acquire_display_lock(3000) {
        host.log(&format!(
            "Recovery could not take the display-change lock: {error}"
        ));
        return EXIT_LOCK_UNAVAILABLE;
    }

    let mut failures = 0;
    for state in &snapshot.displays {
        let name = state.gdi_device_name.as_deref().unwrap_or("");
        let result = host.restore(state);
        if result.success {
            host.log(&format!(
                "Restored {name} to {}x{}@{}.",
                state.width, state.height, state.refresh_rate
            ));
        } else {
            host.log(&format!("Could not restore {name}: {}", result.message));
            failures += 1;
        }
    }

    let code = if failures > 0 {
        EXIT_RESTORE_FAILED
    } else {
        cleanup(host, snapshot_path);
        EXIT_OK
    };
    host.release_display_lock();
    code
}

fn cleanup(host: &mut dyn Host, snapshot_path: &str) {
    if let Err(error) = host.delete_file(snapshot_path) {
        host.log(&format!("Snapshot could not be removed: {error}"));
    }
}
