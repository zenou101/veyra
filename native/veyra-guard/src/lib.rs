//! Veyra display recovery guard.
//!
//! A faithful port of `Veyra.DisplayGuard` (C#). It is started before a display change and reverts
//! the exact captured configuration unless the main process confirms, dies, or the timeout expires.
//! It never invents a replacement mode. All Windows calls sit behind [`guard::Host`] so the decision
//! logic can be tested without a monitor.

pub mod args;
pub mod checksum;
pub mod guard;
pub mod logfmt;
pub mod snapshot;

#[cfg(windows)]
pub mod win;
