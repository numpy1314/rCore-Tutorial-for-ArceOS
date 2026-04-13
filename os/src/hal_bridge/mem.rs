//! Address-conversion bridge helpers and simplified memory-region metadata.

use crate::config::{MEMORY_END, MMIO, PAGE_SIZE};
use crate::mm::{kernel_token, PageTable, VirtAddr};
use alloc::vec::Vec;

bitflags::bitflags! {
    /// Simplified memory-region flags aligned with the axhal teaching model.
    pub struct MemRegionFlags: usize {
        /// Region is readable.
        const READ = 1 << 0;
        /// Region is writable.
        const WRITE = 1 << 1;
        /// Region is executable.
        const EXECUTE = 1 << 2;
        /// Region is device/MMIO memory.
        const DEVICE = 1 << 3;
        /// Region is reserved by the kernel or platform.
        const RESERVED = 1 << 4;
        /// Region is available for allocation.
        const FREE = 1 << 5;
    }
}

/// A lightweight snapshot of one physical memory region.
pub struct MemRegion {
    /// Region start address.
    pub start: usize,
    /// Region size in bytes.
    pub size: usize,
    /// Region attributes.
    pub flags: MemRegionFlags,
    /// Human-readable region name.
    pub name: &'static str,
}

/// Converts a physical address to a kernel virtual address.
///
/// The current bridge labs still use an identity-mapped kernel view, so this
/// function returns the input address unchanged.
pub fn phys_to_virt(pa: usize) -> usize {
    pa
}

/// Converts a kernel virtual address to a physical address.
pub fn virt_to_phys(va: usize) -> usize {
    PageTable::from_token(kernel_token())
        .translate_va(VirtAddr::from(va))
        .unwrap()
        .0
}

/// Returns a snapshot of the kernel-visible memory regions.
pub fn memory_regions() -> Vec<MemRegion> {
    let mut regions = Vec::new();
    regions.push(MemRegion {
        start: stext as usize,
        size: etext as usize - stext as usize,
        flags: MemRegionFlags::RESERVED | MemRegionFlags::READ | MemRegionFlags::EXECUTE,
        name: ".text",
    });
    regions.push(MemRegion {
        start: srodata as usize,
        size: erodata as usize - srodata as usize,
        flags: MemRegionFlags::RESERVED | MemRegionFlags::READ,
        name: ".rodata",
    });
    regions.push(MemRegion {
        start: sdata as usize,
        size: edata as usize - sdata as usize,
        flags: MemRegionFlags::RESERVED | MemRegionFlags::READ | MemRegionFlags::WRITE,
        name: ".data",
    });
    regions.push(MemRegion {
        start: sbss_with_stack as usize,
        size: ebss as usize - sbss_with_stack as usize,
        flags: MemRegionFlags::RESERVED | MemRegionFlags::READ | MemRegionFlags::WRITE,
        name: ".bss",
    });

    let free_start = align_up(ekernel as usize, PAGE_SIZE);
    if MEMORY_END > free_start {
        regions.push(MemRegion {
            start: free_start,
            size: MEMORY_END - free_start,
            flags: MemRegionFlags::FREE | MemRegionFlags::READ | MemRegionFlags::WRITE,
            name: "free",
        });
    }

    for &(start, size) in MMIO.iter() {
        regions.push(MemRegion {
            start,
            size,
            flags: MemRegionFlags::RESERVED
                | MemRegionFlags::DEVICE
                | MemRegionFlags::READ
                | MemRegionFlags::WRITE,
            name: "mmio",
        });
    }

    regions
}

const fn align_up(addr: usize, align: usize) -> usize {
    (addr + align - 1) & !(align - 1)
}

extern "C" {
    fn stext();
    fn etext();
    fn srodata();
    fn erodata();
    fn sdata();
    fn edata();
    fn sbss_with_stack();
    fn ebss();
    fn ekernel();
}
