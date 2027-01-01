const COMMANDS: &[&str] = &[
    "list",
    "read",
    "view",
    "picture",
    "save",
    "create_text",
    "create_file",
    "create_folder",
    "rename",
    "what_goes",
    "to_bin",
    "search",
    "cancel_search",
    "search_inside",
    "cancel_search_inside",
    "watch",
    "open_link",
    "about",
    "open_page",
    "how_opens",
    "open_file",
    "show_in_folder",
    "open_folder",
    "whole_path",
    "list_drafts",
    "read_draft",
    "write_draft",
    "remove_draft",
];

fn main() {
    tauri_plugin::Builder::new(COMMANDS).build();
}
