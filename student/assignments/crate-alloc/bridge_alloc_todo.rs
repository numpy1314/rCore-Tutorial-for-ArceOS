//! Student TODO skeleton — Bridge Lab 05: Axalloc In rCore
//!
//! **目标**
//! 本 Lab 不只是打印统计数字，而是要求你：
//! 1. 在 GlobalPage 之上亲手实现一个 bump allocator（BumpArena）。
//! 2. 通过分配/释放循环观察 TLSF 字节分配器的碎片行为。
//! 3. 分配跨页的连续内存并验证页边界处的数据连续性。
//! 4. 在分配前后对比 used_bytes / used_pages，解释增量来源。
//!
//! **建议工作流**
//! 1. `cd os && make run BRIDGE=crate-alloc` 观察参考输出。
//! 2. 阅读 `os/src/bridge.rs::run_alloc_demo`（参考实现）。
//! 3. 阅读 `oscamp/arceos/modules/axalloc/src/{lib,page}.rs`。
//! 4. 把本文件中的 TODO 补完，再迁回 `run_alloc_demo`。

use alloc::boxed::Box;
use alloc::vec::Vec;
use axalloc::{global_allocator, GlobalPage};

// ============================================================
// Part A — 实现 BumpArena
// ============================================================

/// 在单个 GlobalPage（4 KiB）上实现的 bump allocator。
///
/// 特性：
/// - 分配是 O(1)（只移动一个 `offset` 指针）。
/// - **不支持**单次 free；整个 arena 在 drop 时一次性释放。
/// - 分配时必须满足调用方给定的对齐要求。
pub struct BumpArena {
    page: GlobalPage,
    offset: usize,
}

impl BumpArena {
    /// 分配一个零初始化的 GlobalPage，返回 offset=0 的 BumpArena。
    pub fn new() -> Self {
        // TODO A1:
        // 调用 GlobalPage::alloc_zero()，把结果包进 BumpArena。
        // offset 初始化为 0。
        //
        // Hint: GlobalPage::alloc_zero().expect("BumpArena: out of pages")
        todo!("A1: allocate GlobalPage and return BumpArena")
    }

    /// 分配 `size` 字节，起始地址满足 `align` 对齐。
    ///
    /// 返回 `None` 说明剩余空间不足。
    pub fn alloc(&mut self, size: usize, align: usize) -> Option<*mut u8> {
        // TODO A2:
        // 步骤：
        // 1. 将 self.offset 向上对齐到 align：
        //       let aligned = (self.offset + align - 1) & !(align - 1);
        // 2. 检查 aligned + size <= self.page.size()，不够则返回 None。
        // 3. 令 self.offset = aligned + size。
        // 4. 返回 self.page 内偏移 aligned 处的可变指针：
        //       Some(unsafe { self.page.as_mut_ptr().add(aligned) })
        todo!("A2: bump-allocate with alignment")
    }

    /// 当前已消耗的字节数（含对齐填充）。
    pub fn used(&self) -> usize {
        // TODO A3: return self.offset
        todo!("A3: return offset")
    }

    /// 当前剩余的字节数。
    pub fn remaining(&self) -> usize {
        // TODO A3: return self.page.size() - self.offset
        todo!("A3: return remaining")
    }
}

// ============================================================
// Part B — 把所有部分串联起来
// ============================================================

pub fn run_alloc_demo_student() {

    // ---- B1: 基线快照 ----
    // TODO B1:
    // 在做任何分配之前，读取并打印分配器状态。
    //
    // 需要输出（关键词，顺序不限）：
    //   [bridge:alloc] before: allocator=<name> used=<N> avail=<N> pages_used=<N> pages_avail=<N>
    //
    // 保存 before_used 和 before_pages 供 B5 使用。
    let before_used = global_allocator().used_bytes(); // 先读，再补打印
    let before_pages = global_allocator().used_pages();
    // TODO B1: add ax_println! here

    // ---- B2: BumpArena 功能验证 ----
    let mut arena = BumpArena::new();

    // TODO B2:
    // 依次从 arena 分配三块内存：
    //   chunk_a: 24 bytes, align 8
    //   chunk_b:  1 byte,  align 1
    //   chunk_c: 64 bytes, align 16
    //
    // 打印每块（含关键词 chunk_a / chunk_b / chunk_c）：
    //   [bridge:alloc] arena chunk_a: addr=0x...
    //   [bridge:alloc] arena chunk_b: addr=0x...
    //   [bridge:alloc] arena chunk_c: addr=0x...
    //
    // 打印 arena 使用量：
    //   [bridge:alloc] arena: used=<N> remaining=<N>
    //
    // 用 bridge_assert! 验证对齐和不变量（不要删掉，check 脚本依赖这些输出）：
    //
    //   bridge_assert!(ptr_a as usize % 8 == 0, "alloc/chunk_a_align8");
    //   bridge_assert!(ptr_c as usize % 16 == 0, "alloc/chunk_c_align16");
    //   bridge_assert!(arena.used() + arena.remaining() == 4096, "alloc/arena_invariant");
    //
    // 最后打印确认消息：
    //   [bridge:alloc] arena invariant: used+remaining=4096 OK
    //
    // 注意：bridge_assert! 宏在 os/src/bridge.rs 顶部定义，成功时打印
    //   [bridge] ASSERT <name>: PASSED
    // 这是 check_output.sh 用来确认逻辑正确性的依据。

    // ---- B3: 碎片观察 ----
    // TODO B3:
    // 1. 读 global_allocator().used_bytes() 为 used_before_boxes。
    // 2. 创建 Vec<Box<u64>>，push 16 个 Box::new(i*i)。
    // 3. 打印：
    //      [bridge:alloc] boxes_after_alloc used=<N>
    // 4. drop 整个 Vec（let _ = boxes 或提前结束作用域）。
    // 5. 打印：
    //      [bridge:alloc] boxes_after_drop used=<N>
    // 6. 计算并打印：
    //      [bridge:alloc] fragmentation: delta=<N> (0 means full reclaim)
    //
    // 在注释中回答：
    //   TLSF 是 coalescing allocator。drop 后 delta 应该是 0 还是非 0？
    //   如果 delta != 0，最可能的原因是什么？
    //
    // YOUR ANSWER:
    // ...

    // ---- B4: 跨页连续分配 ----
    // TODO B4:
    // 1. 调用 GlobalPage::alloc_contiguous(3, 4096) 分配 3 个连续页（12 KiB）。
    // 2. 在跨页边界处写入特征字节：
    //      slice[4095] = 0xAA   // 第 1 页最后一字节
    //      slice[4096] = 0xBB   // 第 2 页第一字节
    //      slice[8192] = 0xCC   // 第 3 页第一字节
    // 3. 用 bridge_assert! 验证（不要删掉，check 脚本依赖这些）：
    //      bridge_assert!(big.as_slice()[4095] == 0xAA, "alloc/boundary_aa");
    //      bridge_assert!(big.as_slice()[4096] == 0xBB, "alloc/boundary_bb");
    //      bridge_assert!(big.as_slice()[8192] == 0xCC, "alloc/boundary_cc");
    // 4. 打印（含关键词）：
    //      [bridge:alloc] contiguous: start=0x... pages=3 size=<N>
    //      [bridge:alloc] boundary check: [4095]=0xaa [4096]=0xbb [8192]=0xcc OK
    //
    // 在注释中回答：
    //   为什么 alloc_contiguous 必须保证物理连续性？
    //   如果只是虚拟地址连续（物理不连续），写 slice[4096] 还安全吗？
    //
    // YOUR ANSWER:
    // ...

    // ---- B5: 最终快照 & 增量分析 ----
    // TODO B5:
    // arena 和 big 此时仍然存活（未 drop）。
    // 读 used_bytes / used_pages，计算与 B1 的差值并打印：
    //   [bridge:alloc] after: allocator=... used=... avail=... pages_used=... pages_avail=...
    //   [bridge:alloc] delta: bytes=+<N> pages=+<N>
    //
    // 在注释中回答：
    //   byte_delta 比 arena.used() + 3*4096 要大，多出来的部分来自哪里？
    //   （Hint: BumpArena struct 本身的字段也在堆上；TLSF metadata 有开销）
    //
    // YOUR ANSWER:
    // ...

    let _ = (before_used, before_pages);
}
