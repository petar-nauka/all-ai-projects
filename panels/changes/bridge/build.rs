fn main() {
    // The names of the commands in src/lib.rs. A permission is written for each.
    tauri_plugin::Builder::new(&["look", "texts", "stop", "leave"]).build();
}
