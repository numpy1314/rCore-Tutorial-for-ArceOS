//! Student TODO skeleton — Bridge Lab: HAL Semantic Model
//!
//! **目标**
//! 1. 把 rCore 里已经存在的 CPU / IRQ / TIME / ADDR 能力整理成最小桥接接口。
//! 2. 理解为什么这一步先做“语义桥接”，而不是直接引入完整 `axhal`。

pub fn cpu_id() -> usize {
    // TODO H1:
    // 当前 bridge lab 运行在单核 QEMU 上，可先返回 0。
    todo!("H1: return the current CPU id")
}

pub fn irqs_enabled() -> bool {
    // TODO H2:
    // 读取 sstatus.SIE 位并返回 bool。
    todo!("H2: read sstatus.SIE")
}

pub fn monotonic_time_us() -> u64 {
    // TODO H3:
    // 使用 crate::timer::get_time_us() 返回单调微秒计数。
    todo!("H3: bridge monotonic time")
}

pub fn phys_to_virt(pa: usize) -> usize {
    // TODO H4:
    // 当前阶段仍是恒等映射，先直接返回 pa。
    let _ = pa;
    todo!("H4: identity phys_to_virt for the current bridge stage")
}

pub fn virt_to_phys(va: usize) -> usize {
    // TODO H5:
    // 参考 virtio_blk.rs，从 kernel page table 做地址翻译。
    let _ = va;
    todo!("H5: translate virtual address to physical address")
}
