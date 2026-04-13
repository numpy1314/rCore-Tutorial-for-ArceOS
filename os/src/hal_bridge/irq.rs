//! Interrupt-related bridge helpers.

use core::arch::asm;

/// Returns whether supervisor interrupts are currently enabled.
pub fn irqs_enabled() -> bool {
    let sstatus: usize;
    unsafe { asm!("csrr {}, sstatus", out(reg) sstatus) };
    ((sstatus >> 1) & 1) != 0
}

/// Enables supervisor interrupts.
pub fn enable_irqs() {
    unsafe {
        riscv::register::sstatus::set_sie();
    }
}

/// Disables supervisor interrupts.
pub fn disable_irqs() {
    unsafe {
        riscv::register::sstatus::clear_sie();
    }
}
