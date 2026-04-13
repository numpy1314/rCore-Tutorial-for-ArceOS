//! Minimal ArceOS-style hardware semantic bridge for the rCore kernel.

pub mod cpu;
pub mod irq;
pub mod mem;
pub mod time;

/// Returns the current CPU ID.
pub use cpu::cpu_id;
/// Disables supervisor interrupts.
pub use irq::disable_irqs;
/// Enables supervisor interrupts.
pub use irq::enable_irqs;
/// Returns whether supervisor interrupts are enabled.
pub use irq::irqs_enabled;
/// Returns a snapshot of the kernel-visible memory regions.
pub use mem::memory_regions;
/// Converts a physical address to a virtual address.
pub use mem::phys_to_virt;
/// Converts a virtual address to a physical address.
pub use mem::virt_to_phys;
/// Describes one memory region in the semantic bridge.
pub use mem::MemRegion;
/// The flags attached to a memory region.
pub use mem::MemRegionFlags;
/// Busy-waits for a small microsecond duration.
pub use time::busy_wait_us;
/// Returns a monotonic clock reading in nanoseconds.
pub use time::monotonic_time_nanos;
/// Returns a monotonic clock reading in microseconds.
pub use time::monotonic_time_us;
/// Programs a one-shot timer with a microsecond deadline.
pub use time::set_oneshot_timer_us;
