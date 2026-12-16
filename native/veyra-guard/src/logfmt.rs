//! Log line formatting, matching `{DateTimeOffset.Now:O} {message}` from the C# guard.

/// `yyyy-MM-ddTHH:mm:ss.fffffffzzz`; the 7-digit fraction carries millisecond precision.
pub fn format_line(
    (y, mo, d, h, mi, s, ms): (u16, u16, u16, u16, u16, u16, u16),
    offset_minutes: i32,
    message: &str,
) -> String {
    let sign = if offset_minutes < 0 { '-' } else { '+' };
    let off = offset_minutes.abs();
    format!(
        "{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{s:02}.{ms:03}0000{sign}{:02}:{:02} {message}",
        off / 60,
        off % 60
    )
}
