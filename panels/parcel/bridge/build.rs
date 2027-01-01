fn main() {
    // The names of the commands in src/lib.rs. A permission is written for each.
    tauri_plugin::Builder::new(&[
        "resumed",
        "resume_again",
        "heard",
        "forget",
        "count",
        "sized",
        "made_up",
        "good",
        "copy",
        "save",
        "choose",
        "check",
        "compare",
        "bring",
        "show",
        "replaced_before",
        "drafts_go",
        "stop",
        "close",
    ])
    .build();
}
