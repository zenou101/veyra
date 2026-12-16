//! Command line parsing. Mirrors the C# parser quirks on purpose: pairs are read two at a time, an
//! unparsable number becomes 0 (so a bad `--timeout` clamps to the 3000 ms minimum), unknown
//! switches are ignored and the timeout is clamped to 3000..=120000 ms.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuardOptions {
    pub snapshot_path: String,
    pub process_id: u32,
    pub confirm_event: String,
    pub timeout_ms: u32,
}

/// .NET `int.TryParse` with the default `NumberStyles.Integer`: surrounding whitespace and a
/// leading sign are allowed; a failure leaves 0.
fn try_parse_int(text: &str) -> i32 {
    text.trim().parse::<i32>().unwrap_or(0)
}

fn blank(value: &Option<String>) -> bool {
    value.as_deref().is_none_or(|v| v.trim().is_empty())
}

pub fn parse(args: &[String]) -> Option<GuardOptions> {
    let mut snapshot: Option<String> = None;
    let mut confirm: Option<String> = None;
    let mut pid: i32 = 0;
    let mut timeout: i32 = 15000;

    let mut i = 0;
    while i + 1 < args.len() {
        match args[i].as_str() {
            "--snapshot" => snapshot = Some(args[i + 1].clone()),
            "--pid" => pid = try_parse_int(&args[i + 1]),
            "--confirm" => confirm = Some(args[i + 1].clone()),
            "--timeout" => timeout = try_parse_int(&args[i + 1]),
            _ => {}
        }
        i += 2;
    }

    if blank(&snapshot) || blank(&confirm) || pid <= 0 {
        return None;
    }

    Some(GuardOptions {
        snapshot_path: snapshot?,
        process_id: pid as u32,
        confirm_event: confirm?,
        timeout_ms: timeout.clamp(3000, 120000) as u32,
    })
}
