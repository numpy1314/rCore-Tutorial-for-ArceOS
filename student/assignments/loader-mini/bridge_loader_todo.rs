//! Student TODO skeleton — Bridge Lab 03: ELF Loader With ArceOS elf Crate
//!
//! **目标**
//! 1. 用 ArceOS `elf` crate 手工过滤 PT_LOAD 段，计算每段的 BSS 大小。
//! 2. 验证 ELF entry point 确实位于某个 PT_LOAD 段的虚拟地址范围内。
//! 3. 不借助 MemorySet::from_elf，从 ELF 数据手动推导 user_stack_base。
//! 4. 将手动推导结果与 rCore 的 MemorySet::from_elf 输出做 assert 交叉验证。
//! 5. 对比 ELF PF_R/PF_W/PF_X 标志与 rCore MapPermission R/W/X/U 的语义映射。
//!
//! **建议工作流**
//! 1. `cd os && make run BRIDGE=loader-mini` 观察参考输出。
//! 2. 阅读 `os/src/bridge.rs::run_loader_demo`（参考实现）。
//! 3. 阅读 `oscamp/arceos/modules/elf` 里的 ElfBytes API。
//! 4. 阅读 `os/src/mm/memory_set.rs::MemorySet::from_elf`（理解 rCore 的实现）。
//! 5. 阅读 `bridge-user/src/linker.ld`（理解段布局）。
//! 6. 把本文件的 TODO 补完，再迁回 `os/src/bridge.rs::run_loader_demo()`。

use elf::endian::AnyEndian;
use elf::ElfBytes;
use crate::fs::{open_file, OpenFlags, File};
use crate::mm::{MemorySet, VirtAddr};

// ====================================================================
// 辅助函数
// ====================================================================

/// 检查 ELF magic bytes（前 4 字节应为 \x7fELF）。
pub fn check_elf_magic(data: &[u8]) -> bool {
    // TODO L1:
    // 检查 data 长度 >= 4 且：
    //   data[0] == 0x7f
    //   data[1] == b'E'
    //   data[2] == b'L'
    //   data[3] == b'F'
    todo!("L1: check ELF magic bytes")
}

/// 将 ELF segment flags（PF_R/PF_W/PF_X）格式化为 "R-X" / "RW-" 等字符串。
pub fn elf_flags_string(flags: u32) -> &'static str {
    // TODO L2:
    // 使用 elf::abi::PF_R / PF_W / PF_X 常量。
    // 格式：三字符字符串，每位用字母或 '-' 表示：
    //   R（flags & PF_R != 0）、W（flags & PF_W != 0）、X（flags & PF_X != 0）
    // 示例：PF_R|PF_X => "R-X", PF_R|PF_W => "RW-"
    todo!("L2: format ELF segment flags")
}

// ====================================================================
// 主演示函数
// ====================================================================

pub fn run_loader_demo_student() {
    let inode = open_file("bridge_hello", OpenFlags::RDONLY).unwrap();
    let elf_data = inode.read_all();
    let elf_slice = elf_data.as_slice();

    // ---- L3: ELF magic 验证 ----
    // TODO L3:
    // 调用 check_elf_magic(elf_slice)，用 bridge_assert! 断言（不要删掉）：
    //   bridge_assert!(check_elf_magic(elf_slice), "loader/elf-magic");
    // 打印：
    //   [bridge:loader] ELF magic OK: [7f, 45, 4c, 46]

    // ---- L4: ArceOS elf crate 解析完整段表 ----
    // TODO L4:
    // 用 ElfBytes::<AnyEndian>::minimal_parse(elf_slice) 解析。
    // 打印 ELF 头部信息：
    //   [bridge:loader:elf] app=bridge_hello entry=0x... phnum=N
    // 遍历所有 segment，打印（不限 PT_LOAD）：
    //   [bridge:loader:elf] phdr#N type=PT_LOAD/OTHER vaddr=0x... memsz=N filesz=N flags=R-X

    // ---- L5: 手工 PT_LOAD 分析 ----
    // TODO L5:
    // 从解析结果中过滤 PT_LOAD 段（phdr.p_type == elf::abi::PT_LOAD）。
    // 对每个 PT_LOAD 段：
    //   1. 计算 vstart = phdr.p_vaddr as usize, vend = vstart + phdr.p_memsz as usize
    //   2. 计算 bss_bytes = phdr.p_memsz.saturating_sub(phdr.p_filesz) as usize
    //   3. 打印（含关键词 PT_LOAD / bss= / flags=）：
    //        [bridge:loader] PT_LOAD vaddr=0x...0x... filesz=N memsz=N bss=N flags=...
    //   4. 检查 entry point 是否在这个段的 [vstart, vend) 内，若是则打印：
    //        [bridge:loader] entry 0x... is inside this PT_LOAD segment
    //   5. 更新 max_vaddr_end = max(max_vaddr_end, vend)
    //
    // 在注释中回答：
    //   bridge_hello 有几个 PT_LOAD 段？分别是代码段还是数据段？
    //   bss_bytes > 0 的段是哪个？BSS 为什么不占 ELF 文件空间？
    //
    // YOUR ANSWER:
    // ...

    // ---- L6: entry point 验证 ----
    // TODO L6:
    // 用 bridge_assert! 验证（不要删掉）：
    //   bridge_assert!(entry_in_load, "loader/entry-in-PT_LOAD");
    // 成功时打印：
    //   [bridge:loader] entry-in-PT_LOAD invariant OK
    //
    // 在注释中回答：
    //   如果 entry point 不在任何 PT_LOAD 段内，内核执行它会发生什么？
    //
    // YOUR ANSWER:
    // ...

    // ---- L7: 手动推导 user_stack_base ----
    // TODO L7:
    // 算法（与 rCore MemorySet::from_elf 相同）：
    //   1. 将 max_vaddr_end 向上对齐到 PAGE_SIZE：
    //        let page_size: usize = 0x1000;
    //        let max_aligned = (max_vaddr_end + page_size - 1) & !(page_size - 1);
    //   2. manual_stack_base = max_aligned + page_size  （一个 guard page）
    //
    // 打印（含关键词 manual stack_base / max_vend / aligned / stack_base）：
    //   [bridge:loader] manual stack_base: max_vend=0x... aligned=0x... stack_base=0x...
    //
    // 在注释中回答：
    //   为什么要在最高段末尾和栈之间留一个 guard page？
    //   如果不留 guard page，溢出的栈会覆盖什么？
    //
    // YOUR ANSWER:
    // ...

    // ---- L8: 与 MemorySet::from_elf 交叉验证 ----
    // TODO L8:
    // 调用 MemorySet::from_elf(elf_slice)，得到 (memory_set, rcore_stack_base, rcore_entry)。
    //
    // 1. 打印 rCore 的输出：
    //      [bridge:loader] rCore from_elf: entry=0x... user_stack_base=0x...
    //
    // 2. 用 bridge_assert! 验证 entry 一致（不要删掉，check 脚本依赖）：
    //      bridge_assert!(rcore_entry == entry_point, "loader/cross-entry");
    //
    // 3. 用 bridge_assert! 验证 stack_base 一致（不要删掉）：
    //      bridge_assert!(rcore_stack_base == manual_stack_base, "loader/cross-stack_base");
    //
    // 4. 打印：
    //      [bridge:loader] cross-validation: entry OK, stack_base OK
    //
    // 在注释中回答（如果断言失败）：
    //   最可能的原因是什么？检查你的对齐计算是否与 rCore 一致。

    // ---- L9: MemorySet area 权限映射分析 ----
    // TODO L9:
    // 遍历 memory_set.areas，对每个 area 打印：
    //   [bridge:loader] area#N: 0x...0x... <MapType> <perm>
    //
    // 对比每个 area 的 MapPermission 与对应 PT_LOAD 段的 ELF 标志，填写下表：
    //
    //   ELF flags  | rCore MapPermission
    //   -----------|--------------------
    //   PF_R|PF_X  | R | X | U  （代码段，用户可执行）
    //   PF_R|PF_W  | R | W | U  （数据段，用户可读写）
    //   PF_R       | R | U      （只读数据，如 rodata）
    //
    // 在注释中回答：
    //   为什么所有用户段都需要 U 位（MapPermission::U）？
    //   如果数据段缺少 W 位，用户程序写全局变量时会发生什么？
    //
    // YOUR ANSWER:
    // 表格（补完实际观察到的映射）：
    // area#0 ELF=... rCore=...
    // area#1 ELF=... rCore=...
    // ...
    //
    // 回答：
    // ...
}
