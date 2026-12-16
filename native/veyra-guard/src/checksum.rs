//! Snapshot integrity checksum, byte-compatible with `DisplaySnapshotStore.ComputeChecksum`.
//!
//! payload = "{schema}|{token}|" then per display
//! "{id};{gdi};{w};{h};{refresh};{bpp};{orientation};{x};{y};{fixedOutput};{flags}|", SHA-256, upper-case hex.
//!
//! The C# code appends `int` values using the current culture, so a negative number uses that
//! culture's negative sign. The guard runs under the same user as the app, so the C# guard always
//! agreed with itself. This port computes with ASCII '-' and also accepts U+2212 and U+2011 (the
//! signs used by some CLDR cultures such as sv-SE) so such a user is never left without recovery.

use crate::snapshot::{DisplayState, Snapshot};
use sha2::{Digest, Sha256};
use std::fmt::Write;

const NEGATIVE_SIGNS: [&str; 3] = ["-", "\u{2212}", "\u{2011}"];

pub fn compute_with_sign(snapshot: &Snapshot, minus: &str) -> String {
    let mut payload = String::new();
    let _ = write!(
        payload,
        "{}|{}|",
        snapshot.schema_version.as_deref().unwrap_or(""),
        snapshot.token.as_deref().unwrap_or("")
    );
    for d in &snapshot.displays {
        append_display(&mut payload, d, minus);
    }
    let digest = Sha256::digest(payload.as_bytes());
    let mut out = String::with_capacity(64);
    for b in digest {
        let _ = write!(out, "{:02X}", b);
    }
    out
}

pub fn compute(snapshot: &Snapshot) -> String {
    compute_with_sign(snapshot, "-")
}

fn int(out: &mut String, value: i32, minus: &str) {
    if value < 0 {
        out.push_str(minus);
        let _ = write!(out, "{}", (value as i64).unsigned_abs());
    } else {
        let _ = write!(out, "{}", value);
    }
}

fn append_display(out: &mut String, d: &DisplayState, minus: &str) {
    out.push_str(d.id.as_deref().unwrap_or(""));
    out.push(';');
    out.push_str(d.gdi_device_name.as_deref().unwrap_or(""));
    out.push(';');
    for v in [
        d.width,
        d.height,
        d.refresh_rate,
        d.bits_per_pixel,
        d.orientation,
        d.position_x,
        d.position_y,
        d.display_fixed_output,
        d.display_flags,
    ]
    .into_iter()
    {
        int(out, v, minus);
        out.push(';');
    }
    // The last field ends with '|' rather than ';'.
    out.pop();
    out.push('|');
}

/// True when the stored checksum matches under any accepted negative-sign form.
pub fn verify(snapshot: &Snapshot) -> bool {
    let Some(stored) = snapshot.checksum.as_deref() else {
        return false;
    };
    NEGATIVE_SIGNS
        .iter()
        .any(|minus| compute_with_sign(snapshot, minus).eq_ignore_ascii_case(stored))
}
