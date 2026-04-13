//! Student TODO skeleton — Bridge Lab 04: ArceOS Crates In rCore (guard)
//!
//! **目标**
//! 本 Lab 不只是观察 SIE 位变化，而是要求你：
//! 1. 实现 `read_cycle()` 函数，测量 IrqSave 进入/退出的 CPU 周期开销。
//! 2. 验证嵌套 IrqSave 的 RAII 语义：每一层 drop 后 SIE 的变化规律。
//! 3. 在 guard 保护下执行一段非平凡计算，对比有/无 guard 的开销差异。
//! 4. 通过代码阅读任务，找到 ArceOS 中 IrqSave 的真实使用点并解释原因。
//!
//! **建议工作流**
//! 1. `cd os && make run BRIDGE=crate-guard` 观察参考输出。
//! 2. 阅读 `os/src/bridge.rs::run_guard_demo`（参考实现）。
//! 3. 阅读 `oscamp/crates/kernel_guard/src/lib.rs`（IrqSave 的 new/drop 路径）。
//! 4. 阅读 `oscamp/arceos/modules/axlog/src/lib.rs`（ax_println! 的接线方式）。
//! 5. 把本文件的 TODO 补完，再迁回 `os/src/bridge.rs::run_guard_demo()`。

use core::arch::asm;

// ====================================================================
// Part G1 — 读取 rdcycle CSR
// ====================================================================

/// 读取 RISC-V `cycle` CSR（RV64 上为 64 位）。
///
/// cycle 计数器随已提交的指令周期自增，通常可从 S-mode 读取。
/// 注意：这不是挂钟时间——用 get_time_us() 获取微秒时间。
pub fn read_cycle() -> u64 {
    // TODO G1:
    // 用内联汇编读取 cycle CSR：
    //   let c: u64;
    //   unsafe { asm!("rdcycle {}", out(reg) c) };
    //   c
    //
    // rdcycle 是 RISC-V 伪指令，等价于 csrr rd, cycle。
    // 在 QEMU 的 virt 机器上，cycle 近似等于 CPU 周期计数。
    todo!("G1: read cycle CSR via rdcycle pseudoinstruction")
}

// ====================================================================
// Part G2 — 读取 sstatus.SIE 位
// ====================================================================

/// 返回 sstatus 寄存器的 SIE 位（第 1 位）。
/// 1 = 中断已启用，0 = 中断已关闭。
pub fn sie_enabled() -> usize {
    // TODO G2:
    // 用内联汇编读取 sstatus：
    //   let sstatus: usize;
    //   unsafe { asm!("csrr {}, sstatus", out(reg) sstatus) };
    //   (sstatus >> 1) & 1
    todo!("G2: read sstatus.SIE bit")
}

// ====================================================================
// Part G3 — 完整 guard 演示函数
// ====================================================================

pub fn run_guard_demo_student() {

    axlog::ax_println!("[bridge:guard] using ArceOS crates inside rCore");

    // ---- G3-a: 单次 IrqSave 的 SIE 状态验证 ----
    // TODO G3-a:
    // 1. 读 sie_enabled()，打印：
    //      [bridge:guard] SIE before guard: <N>
    // 2. 用 bridge_assert! 验证进入前为 1（不要删掉，check 脚本依赖这个输出）：
    //      bridge_assert!(sie_before == 1, "guard/sie-before-is-1");
    // 3. 创建 IrqSave guard（let _g = kernel_guard::IrqSave::new()）
    // 4. 在 guard 内读 sie_enabled()，打印，再验证为 0：
    //      bridge_assert!(sie_inside == 0, "guard/sie-inside-is-0");
    // 5. drop guard（结束大括号或 drop(_g)）
    // 6. 读 sie_enabled()，打印，再验证恢复为 1：
    //      bridge_assert!(sie_after == 1, "guard/sie-after-is-1");
    // 7. 打印：
    //      [bridge:guard] SIE invariant OK: 1 -> 0 -> 1
    //
    // 在注释中回答：
    //   为什么内核在修改全局数据结构时必须先关中断？
    //   如果 IrqSave::drop 忘记恢复 SIE 会发生什么？
    //
    // YOUR ANSWER:
    // ...

    // ---- G3-b: 嵌套 IrqSave ----
    // TODO G3-b:
    // 打印嵌套过程中每个层级的 SIE 值，并用 bridge_assert! 在每个关键点验证。
    // 必须包含以下四个 bridge_assert! 调用（check 脚本依赖）：
    //   bridge_assert!(sie_n1 == 0, "guard/nested-sie-n1-is-0");
    //   bridge_assert!(sie_n2 == 0, "guard/nested-sie-n2-is-0");
    //   bridge_assert!(sie_after_g2 == 0, "guard/nested-sie-after-g2-still-0");
    //   bridge_assert!(sie_after_g1 == 1, "guard/nested-sie-after-g1-restored");
    //
    // 输出结构：
    //   [bridge:guard] nest[0] SIE=1   （guard 外层）
    //   创建 _g1 = IrqSave::new()
    //   [bridge:guard] nest[1] SIE=0
    //   创建 _g2 = IrqSave::new()
    //   [bridge:guard] nest[2] SIE=0
    //   drop _g2（结束内层大括号）
    //   [bridge:guard] nest[1] after drop g2 SIE=0  （_g1 还在，SIE 应仍为 0）
    //   drop _g1
    //   [bridge:guard] nest[0] after drop g1 SIE=1
    //   [bridge:guard] nested IrqSave RAII semantics verified
    //
    // 在注释中回答：
    //   为什么 drop _g2 之后 SIE 仍然是 0？
    //   IrqSave 是否维护了嵌套计数器，还是依赖保存的 sstatus 快照？
    //   （Hint: 阅读 kernel_guard/src/lib.rs 的 IrqSave 实现）
    //
    // YOUR ANSWER:
    // ...

    // ---- G3-c: rdcycle 测量 IrqSave 开销 ----
    // TODO G3-c:
    // 1. 读 c_start = read_cycle()
    // 2. 创建并立即 drop 一个空的 IrqSave
    // 3. 读 c_end = read_cycle()
    // 4. 计算 overhead_cycles = c_end.wrapping_sub(c_start)
    // 5. 打印：
    //      [bridge:guard] IrqSave overhead: <N> cycles (rdcycle before=... after=...)
    //
    // 在注释中回答：
    //   overhead_cycles 的数量级是多少（个位、十位、百位、千位）？
    //   为什么在 QEMU 下测量的周期数可能比真实硬件高？
    //   （Hint: QEMU 是软件模拟，不精确模拟流水线）
    //
    // YOUR ANSWER:
    // ...

    // ---- G3-d: guard 内执行非平凡计算 ----
    // TODO G3-d:
    // 1. 读 c_work_start = read_cycle()
    // 2. 在 IrqSave 保护下计算：
    //      (0u64..1024).fold(0u64, |acc, x| acc.wrapping_add(x * x))
    // 3. 读 c_work_end = read_cycle()
    // 4. 打印：
    //      [bridge:guard] work under guard: result=<N> cycles=<N>
    //
    // 在注释中回答：
    //   work_cycles - overhead_cycles 约等于"纯计算周期"。
    //   在真实内核里，应该尽量减少临界区内的计算量还是可以随意放？
    //
    // YOUR ANSWER:
    // ...

    axlog::ax_println!(
        "[bridge:guard] compare with ArceOS: axhal::cpu uses IrqSave, axtask::wait_queue uses SpinNoIrq"
    );
}

// ====================================================================
// Part G4 — 代码阅读任务（在注释中回答，不需要写代码）
// ====================================================================

// TODO G4-a (代码阅读):
// 在 oscamp/arceos/ 下搜索 IrqSave 的使用点：
//   grep -r "IrqSave" oscamp/arceos/
//
// 找到至少两处使用，解释：
//   1. 在哪个模块/函数里使用？
//   2. 保护的是什么数据结构或操作？
//   3. 为什么这里需要关中断而不是只用普通的 SpinLock？
//
// YOUR ANSWER:
// 使用点 1:
//   模块/函数: ...
//   保护对象: ...
//   原因: ...
//
// 使用点 2:
//   模块/函数: ...
//   保护对象: ...
//   原因: ...

// TODO G4-b (代码阅读):
// 阅读 kernel_guard/src/lib.rs 的 IrqSave 实现：
//   1. new() 时保存了什么？在哪里保存？
//   2. drop() 时做了什么？
//   3. 为什么需要 PhantomData<*mut ()>？（非 Send + 非 Sync）
//
// YOUR ANSWER:
// 1. ...
// 2. ...
// 3. ...

// TODO G4-c (设计问题):
// axlog::ax_println! 在 no_std 内核里是如何接起来的？
// 阅读 os/src/arceos_crates.rs 中的 LogIf 实现。
//
// 回答：
//   LogIf 需要实现哪些方法？
//   rCore 是把哪个函数注册为实际的输出后端？
//
// YOUR ANSWER:
// ...
