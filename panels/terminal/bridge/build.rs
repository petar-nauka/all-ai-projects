fn main() {
    // The names of the commands in src/lib.rs. A permission is written for each.
    tauri_plugin::Builder::new(&[
        "open",
        "processed",
        "write",
        "resize",
        "interrupt",
        "end",
        "state",
        "close",
        "keep",
        "kept",
        "forget",
        "keep_picture",
        "forget_pictures",
        "find_in_folder",
    ])
    .build();
}
