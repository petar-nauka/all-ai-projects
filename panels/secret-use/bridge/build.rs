fn main() {
    // The names of the commands in src/lib.rs. A permission is written for each.
    tauri_plugin::Builder::new(&[
        "watch",
        "answer",
        "stop",
        "take_back",
        "let_ask_again",
        "dismiss",
        "uses",
        "helpers",
        "keep_helpers",
        "keep_helper_day",
        "helpers_go_on",
        "take_helper_back",
        "helped",
        "look_at_task",
        "ask_helper",
        "stop_own_task",
        "servers",
        "server_short",
        "look_at_server",
        "keep_server",
        "remove_server",
        "running_servers",
    ])
    .build();
}
