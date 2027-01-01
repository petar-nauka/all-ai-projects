fn main() {
    // The names of the commands in src/lib.rs. A permission is written for each.
    tauri_plugin::Builder::new(&[
        "list",
        "keep",
        "remove",
        "show",
        "copy",
        "copied",
        "clear",
        "put_aside",
        "unlock",
        "unlock_by_hello",
        "set_hello",
        "lock_now",
        "lock_anew",
        "put_locked_aside",
    ])
    .build();
}
