//! Timer-related bridge helpers.

use crate::config::CLOCK_FREQ;

const MICROS_PER_SEC: u64 = 1_000_000;
const NANOS_PER_SEC: u64 = 1_000_000_000;

/// Returns a monotonic clock reading in microseconds.
pub fn monotonic_time_us() -> u64 {
    crate::timer::get_time_us() as u64
}

/// Returns a monotonic clock reading in nanoseconds.
pub fn monotonic_time_nanos() -> u64 {
    crate::timer::get_time() as u64 * NANOS_PER_SEC / CLOCK_FREQ as u64
}

/// Busy-waits for the given number of microseconds.
pub fn busy_wait_us(duration_us: u64) {
    let deadline = monotonic_time_us().saturating_add(duration_us);
    while monotonic_time_us() < deadline {
        core::hint::spin_loop();
    }
}

/// Programs a one-shot timer using a microsecond deadline.
pub fn set_oneshot_timer_us(deadline_us: u64) {
    let ticks = deadline_us.saturating_mul(CLOCK_FREQ as u64) / MICROS_PER_SEC;
    crate::sbi::set_timer(ticks as usize);
}
