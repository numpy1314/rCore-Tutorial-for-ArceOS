//! CPU-related bridge helpers.

/// Returns the current CPU ID.
///
/// The bridge labs run on a single-core QEMU machine, so the current CPU is
/// always `0` in this stage.
pub fn cpu_id() -> usize {
    0
}
