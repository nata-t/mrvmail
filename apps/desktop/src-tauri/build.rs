include!("src/app_commands.rs");

fn main() {
    let manifest = tauri_build::AppManifest::new().commands(APP_COMMANDS);
    let attributes = tauri_build::Attributes::new().app_manifest(manifest);
    if let Err(error) = tauri_build::try_build(attributes) {
        // A build script reports failure by panicking.
        #[allow(clippy::panic, reason = "the only way a build script can fail")]
        {
            panic!("tauri-build failed: {error:#}");
        }
    }
}
