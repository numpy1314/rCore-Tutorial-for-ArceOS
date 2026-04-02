#![no_std]
#![no_main]

#[macro_use]
#[path = "../runtime.rs"]
mod runtime;

#[no_mangle]
fn main() -> i32 {
    for step in 0..6 {
        println!("[bridge-user] yield step {}", step);
        runtime::yield_now();
        println!("[bridge-user] returned from yield step {}", step);
    }
    0
}
