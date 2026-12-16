//! Recovery snapshot model and loader. Property names are camelCase and case-sensitive, matching
//! the System.Text.Json options used by `DisplaySnapshotStore`. Unknown properties are ignored.

use crate::checksum;
use serde::Deserialize;

#[derive(Debug, Clone, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct DisplayState {
    pub id: Option<String>,
    pub gdi_device_name: Option<String>,
    pub width: i32,
    pub height: i32,
    pub refresh_rate: i32,
    pub bits_per_pixel: i32,
    pub orientation: i32,
    pub position_x: i32,
    pub position_y: i32,
    pub display_fixed_output: i32,
    pub display_flags: i32,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct Snapshot {
    pub schema_version: Option<String>,
    pub token: Option<String>,
    pub displays: Vec<DisplayState>,
    pub checksum: Option<String>,
}

impl Default for Snapshot {
    fn default() -> Self {
        Snapshot {
            schema_version: Some("1".to_string()),
            token: Some(String::new()),
            displays: Vec::new(),
            checksum: None,
        }
    }
}

/// Parses and verifies snapshot text. The error strings match the C# store.
pub fn parse_and_verify(text: &str) -> Result<Snapshot, String> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let parsed: Snapshot = serde_json::from_str(text)
        .map_err(|e| format!("The recovery snapshot is not valid JSON: {e}"))?;

    if parsed.displays.is_empty() {
        return Err("The recovery snapshot is empty.".to_string());
    }
    if !checksum::verify(&parsed) {
        return Err("The recovery snapshot failed its integrity check.".to_string());
    }
    Ok(parsed)
}

pub fn try_load(path: &str) -> Result<Snapshot, String> {
    let bytes =
        std::fs::read(path).map_err(|_| "The recovery snapshot could not be read.".to_string())?;
    let text = String::from_utf8(bytes)
        .map_err(|_| "The recovery snapshot is not valid JSON: invalid UTF-8".to_string())?;
    parse_and_verify(&text)
}
