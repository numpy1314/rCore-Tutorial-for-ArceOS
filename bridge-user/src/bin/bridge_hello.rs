#![no_std]
#![no_main]

#[macro_use]
#[path = "../runtime.rs"]
mod runtime;

#[no_mangle]
fn main() -> i32 {
    println!("[bridge-user] hello from rcore bridge app");
    0
}
