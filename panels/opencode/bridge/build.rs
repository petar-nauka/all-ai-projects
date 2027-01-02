fn main() {
    // The names of the commands in src/lib.rs. A permission is written for each.
    tauri_plugin::Builder::new(&[
        "open",
        "leave",
        "start",
        "say",
        "outcome",
        "decide",
        "take_back",
        "stop",
        "end",
        "close",
        "standing",
        "watch",
        "open_link",
        "find_files",
        "name_file",
        "project_picture",
        "typed",
        "keep",
        "forget",
        "watch_drops",
        "take_dropped",
    ])
    .build();
}
