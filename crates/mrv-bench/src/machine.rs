use std::fs;

use serde::Serialize;

/// Where a result was measured, so numbers from different machines aren't compared blindly.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Machine {
    pub cpu: String,
    pub cores: usize,
    pub memory_gib: u64,
    pub os: String,
    /// `Some(false)` on battery; `None` without a power supply to read.
    pub on_ac: Option<bool>,
}

fn first_line_with(path: &str, key: &str) -> Option<String> {
    let text = fs::read_to_string(path).ok()?;
    let line = text.lines().find(|line| line.starts_with(key))?;
    // /proc files say `key : value`, /etc/os-release says `KEY=value`.
    let value = line.split_once([':', '=']).map_or(line, |(_, v)| v);
    Some(value.trim().to_owned())
}

fn on_ac() -> Option<bool> {
    let supplies = fs::read_dir("/sys/class/power_supply").ok()?;
    let mut seen = None;
    for entry in supplies.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with("AC") || name.starts_with("ADP") {
            let online = fs::read_to_string(entry.path().join("online")).ok()?;
            seen = Some(seen.unwrap_or(false) || online.trim() == "1");
        }
    }
    seen
}

/// This machine, read from `/proc` and `/sys` (Linux).
#[must_use]
pub fn describe() -> Machine {
    let kib: u64 = first_line_with("/proc/meminfo", "MemTotal")
        .and_then(|v| v.split_whitespace().next().and_then(|n| n.parse().ok()))
        .unwrap_or(0);
    Machine {
        cpu: first_line_with("/proc/cpuinfo", "model name").unwrap_or_else(|| "unknown".into()),
        cores: std::thread::available_parallelism().map_or(1, std::num::NonZero::get),
        memory_gib: kib.div_ceil(1024 * 1024),
        os: first_line_with("/etc/os-release", "PRETTY_NAME").map_or_else(
            || std::env::consts::OS.into(),
            |v| v.trim_matches('"').to_owned(),
        ),
        on_ac: on_ac(),
    }
}
