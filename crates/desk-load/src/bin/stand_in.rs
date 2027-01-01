//! What the tests measure. `stand-in <megabytes> [works]` holds so much memory and says `ready`;
//! with `works` it keeps one processor busy, too. It ends when its input is closed.

use std::io::Read;

fn main() {
    let mut given = std::env::args().skip(1);
    let megabytes: usize = given.next().and_then(|n| n.parse().ok()).unwrap_or(0);
    let held = std::hint::black_box(vec![1u8; megabytes << 20]);
    if given.next().as_deref() == Some("works") {
        std::thread::spawn(|| {
            let mut n = 0u64;
            loop {
                n = std::hint::black_box(n.wrapping_add(1));
            }
        });
    }
    println!("ready");
    let _ = std::io::stdin().read(&mut [0]);
    drop(held);
}
