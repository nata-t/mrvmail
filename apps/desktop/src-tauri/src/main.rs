// Prevents an extra console window on Windows in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

/// `--export-bindings` writes `bindings.ts` and exits without opening a window
/// (used by `just bindings` and the CI freshness check).
fn main() {
    let result = if std::env::args().any(|arg| arg == "--export-bindings") {
        mrvmail_desktop_lib::export_bindings()
    } else {
        mrvmail_desktop_lib::run()
    };
    if let Err(error) = result {
        eprintln!("mrvmail could not start: {error}");
        std::process::exit(1);
    }
}
