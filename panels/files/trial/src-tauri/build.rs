fn main() {
    let commands = tauri_build::AppManifest::new().commands(&["choose_folder", "sample_folder"]);
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(commands))
        .expect("the Tauri build step failed");
}
