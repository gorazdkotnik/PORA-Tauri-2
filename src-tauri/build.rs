fn main() {
    let manifest = tauri_build::AppManifest::new().commands(&["inspect_text"]);
    let attributes = tauri_build::Attributes::new().app_manifest(manifest);
    tauri_build::try_build(attributes).expect("failed to configure the Tauri application");
}
