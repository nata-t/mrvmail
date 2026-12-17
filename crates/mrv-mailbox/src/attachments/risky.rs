/// Extensions that run as programs when "opened" on Linux. Opening one asks
/// first; Thunderbird leaves this to the system, we don't.
const RISKY_EXTENSIONS: [&str; 4] = [".desktop", ".sh", ".appimage", ".exe"];

// ANCHOR: needs_open_confirmation
/// Whether opening `file_name` should ask the user first.
#[must_use]
pub fn needs_open_confirmation(file_name: &str) -> bool {
    let lower = file_name.to_lowercase();
    RISKY_EXTENSIONS.iter().any(|ext| lower.ends_with(ext))
}
// ANCHOR_END: needs_open_confirmation

#[cfg(test)]
mod tests {
    use super::needs_open_confirmation;

    #[test]
    fn programs_ask_first() {
        for name in ["setup.exe", "Run.SH", "app.AppImage", "evil.desktop"] {
            assert!(needs_open_confirmation(name), "{name}");
        }
        for name in ["report.pdf", "photo.png", "notes.sh.txt", "exe"] {
            assert!(!needs_open_confirmation(name), "{name}");
        }
    }
}
