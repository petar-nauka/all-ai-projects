//! See `client.rs`.
fn main() {
    std::process::exit(desk_secret_use::desk_secret(std::env::args_os().skip(1)));
}
