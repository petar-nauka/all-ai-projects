//! The `rg.exe` of ours that OpenCode finds first: see `search.rs` of the library.

fn main() {
    let given: Vec<_> = std::env::args_os().skip(1).collect();
    std::process::exit(desk_opencode::search(&given));
}
