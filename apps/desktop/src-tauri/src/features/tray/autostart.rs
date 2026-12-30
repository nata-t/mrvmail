//! Start at login, in the tray (10.5.4a): an XDG Autostart entry that runs
//! mrvmail with `--hidden`, written while `general.start_at_login` is on
//! and removed when it is turned off.
use std::io;
use std::path::{Path, PathBuf};

/// The flag that starts mrvmail with only its tray icon.
pub const HIDDEN_FLAG: &str = "--hidden";

/// `$XDG_CONFIG_HOME/autostart/app.mrvmail.desktop`.
#[must_use]
pub fn entry_path(config_dir: &Path) -> PathBuf {
    config_dir.join("autostart").join("app.mrvmail.desktop")
}

// ANCHOR: autostart_entry
/// The desktop entry that starts `exe` hidden at login.
#[must_use]
pub fn entry(exe: &Path) -> String {
    format!(
        "[Desktop Entry]\nType=Application\nName=mrvmail\nComment=Start mrvmail in the tray\n\
         Exec={} {HIDDEN_FLAG}\nIcon=mrvmail\nTerminal=false\nX-GNOME-Autostart-enabled=true\n",
        quote_exec(&exe.display().to_string())
    )
}
// ANCHOR_END: autostart_entry

/// The Desktop Entry spec's `Exec` quoting: inside double quotes, `"`,
/// `` ` ``, `$` and `\` take a backslash.
fn quote_exec(arg: &str) -> String {
    let mut quoted = String::from("\"");
    for c in arg.chars() {
        if matches!(c, '"' | '`' | '$' | '\\') {
            quoted.push('\\');
        }
        quoted.push(c);
    }
    quoted.push('"');
    quoted
}

/// Writes or removes the entry under `config_dir` to match `enabled`.
///
/// # Errors
///
/// When the file can't be written or removed.
pub fn apply(config_dir: &Path, enabled: bool, exe: &Path) -> io::Result<()> {
    let path = entry_path(config_dir);
    if enabled {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        return std::fs::write(&path, entry(exe));
    }
    match std::fs::remove_file(&path) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

/// Whether this run was started at login (`--hidden`).
#[must_use]
pub fn started_hidden() -> bool {
    std::env::args().any(|arg| arg == HIDDEN_FLAG)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_entry_is_written_and_removed_in_the_config_dir() {
        let config = tempfile::tempdir().unwrap();
        let exe = Path::new("/opt/mrv mail/mrvmail");
        apply(config.path(), true, exe).unwrap();
        let written = std::fs::read_to_string(entry_path(config.path())).unwrap();
        assert!(
            written.contains("Exec=\"/opt/mrv mail/mrvmail\" --hidden\n"),
            "{written}"
        );
        assert!(written.starts_with("[Desktop Entry]\n"));
        apply(config.path(), false, exe).unwrap();
        assert!(!entry_path(config.path()).exists());
        // Turning it off again is not an error.
        apply(config.path(), false, exe).unwrap();
    }

    #[test]
    fn exec_quoting_escapes_the_reserved_characters() {
        assert_eq!(quote_exec(r#"/a/$b"c\d`e"#), r#""/a/\$b\"c\\d\`e""#);
    }
}
