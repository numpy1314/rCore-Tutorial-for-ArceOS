use core::arch::{asm, global_asm};
use core::fmt::{self, Write};
use core::panic::PanicInfo;

global_asm!(
    r#"
    .section .text.entry
    .globl _start
_start:
    call main
    mv a0, a0
    li a7, 93
    ecall
1:
    j 1b
"#
);

pub const SYSCALL_WRITE: usize = 64;
pub const SYSCALL_EXIT: usize = 93;
#[allow(dead_code)]
pub const SYSCALL_YIELD: usize = 124;

pub fn syscall(id: usize, args: [usize; 3]) -> isize {
    let mut ret = args[0] as isize;
    unsafe {
        asm!(
            "ecall",
            inlateout("x10") ret,
            in("x11") args[1],
            in("x12") args[2],
            in("x17") id,
        );
    }
    ret
}

pub fn write(fd: usize, buf: &[u8]) -> isize {
    syscall(SYSCALL_WRITE, [fd, buf.as_ptr() as usize, buf.len()])
}

#[allow(dead_code)]
pub fn yield_now() {
    let _ = syscall(SYSCALL_YIELD, [0, 0, 0]);
}

pub fn exit(code: i32) -> ! {
    let _ = syscall(SYSCALL_EXIT, [code as usize, 0, 0]);
    loop {}
}

struct Console;

impl Write for Console {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        let _ = write(1, s.as_bytes());
        Ok(())
    }
}

pub fn print(args: fmt::Arguments<'_>) {
    let _ = Console.write_fmt(args);
}

#[macro_export]
macro_rules! print {
    ($($arg:tt)*) => {
        $crate::runtime::print(format_args!($($arg)*))
    };
}

#[macro_export]
macro_rules! println {
    () => {
        $crate::print!("\n")
    };
    ($fmt:literal $(, $($arg:tt)+)?) => {
        $crate::print!(concat!($fmt, "\n") $(, $($arg)+)?)
    };
}

#[panic_handler]
fn panic(info: &PanicInfo<'_>) -> ! {
    println!("[bridge-user] panic: {}", info);
    exit(1)
}
