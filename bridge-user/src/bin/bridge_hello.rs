#![no_std]
#![no_main]

#[macro_use]
#[path = "../runtime.rs"]
mod runtime;

#[no_mangle]
fn main() -> i32 {
    println!("[bridge-user] hello from rcore bridge app");
    // Write one line to stderr (fd=2) so the kernel-side fd-breakdown
    // shows both stdout and stderr counters > 0.
    let _ = runtime::write(2, b"[bridge-user] hello on stderr\n");
    println!("[bridge-user] extra stdout line");
    0
}
