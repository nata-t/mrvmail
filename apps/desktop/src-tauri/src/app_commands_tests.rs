//! `APP_COMMANDS` (Tauri's ACL), the commands in `bindings.ts` and the
//! grants in `capabilities/` must agree, or a command silently fails with
//! "not allowed" in one window.

use std::collections::BTreeSet;

use crate::app_commands::APP_COMMANDS;

fn read(path: &str) -> String {
    std::fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

/// `allow-get-message` → `get_message`, for each app grant in a capability.
fn granted(capability: &str) -> BTreeSet<String> {
    let json: serde_json::Value = serde_json::from_str(&read(capability)).unwrap();
    json["permissions"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|p| p.as_str()?.strip_prefix("allow-"))
        .map(|slug| slug.replace('-', "_"))
        .collect()
}

fn declared() -> BTreeSet<String> {
    APP_COMMANDS.iter().map(|c| (*c).to_owned()).collect()
}

#[test]
fn every_command_in_bindings_is_declared() {
    let bindings = read("../src/shared/core-client/bindings.ts");
    let invoked: BTreeSet<String> = bindings
        .split("__TAURI_INVOKE(\"")
        .skip(1)
        .filter_map(|rest| rest.split('"').next().map(str::to_owned))
        .collect();
    assert_eq!(invoked, declared());
}

#[test]
fn the_main_window_has_every_command() {
    assert_eq!(granted("capabilities/default.json"), declared());
}

#[test]
fn a_reader_window_has_only_the_readers_commands() {
    let reader = granted("capabilities/reader-window.json");
    assert!(reader.is_subset(&declared()), "{reader:?}");
    assert!(reader.contains("get_message") && reader.contains("open_attachment"));
    for forbidden in [
        "list_folders",
        "open_view",
        "start_import",
        "open_reader_window",
    ] {
        assert!(!reader.contains(forbidden), "{forbidden}");
    }
}
