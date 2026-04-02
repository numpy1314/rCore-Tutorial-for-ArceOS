# Bridge Lab 03: ELF Loader With ArceOS elf Crate — 学生作业

## 考察点

| 编号 | 考察内容 | 难度 |
|------|----------|------|
| L1 | 实现 check_elf_magic()，验证 ELF 文件头 | ★☆☆ |
| L2 | 实现 elf_flags_string()，将 PF_ 标志格式化为 "R-X" 形式 | ★☆☆ |
| L4 | 用 ArceOS elf crate 解析完整段表并打印 | ★★☆ |
| L5 | 过滤 PT_LOAD 段，计算 BSS 大小，检测 entry point 归属 | ★★★ |
| L6 | 断言 entry point 在 PT_LOAD 内，解释违反时的后果 | ★★☆ |
| L7 | 从 ELF 数据手动推导 user_stack_base（对齐 + guard page） | ★★★ |
| L8 | 与 MemorySet::from_elf 做 assert 交叉验证 | ★★★ |
| L9 | 对比 ELF 段权限与 rCore MapPermission 的语义映射 | ★★☆ |

## 建议工作流

1. 先运行参考实现：
   ```
   cd /home/zyj/OS/OSCamp/rCore-Tutorial-Code/os
   make run BRIDGE=loader 2>&1 | tee /tmp/loader_ref.log
   ```

2. 阅读以下源码（按顺序）：
   - `bridge-user/src/linker.ld` — 用户程序段布局
   - `oscamp/arceos/modules/elf` — ElfBytes API（重点：segments(), p_type, p_vaddr, p_memsz, p_filesz, p_flags）
   - `os/src/mm/memory_set.rs::MemorySet::from_elf` — rCore 的实现逻辑
   - `os/src/bridge.rs::run_loader_demo` — 参考实现（做完 L7 前不要看）

3. 把 `bridge_loader_todo.rs` 的 TODO 补完，再把代码迁回：
   - `os/src/bridge.rs::run_loader_demo()`
   - `os/src/bridge.rs::check_elf_magic()`
   - `os/src/bridge.rs::elf_flags_string()`

## 关键 API

```rust
// ArceOS elf crate
use elf::endian::AnyEndian;
use elf::ElfBytes;

let file = ElfBytes::<AnyEndian>::minimal_parse(data).unwrap();
file.ehdr.e_entry          // entry point (u64)
file.ehdr.e_phnum          // program header count
file.segments()            // Option<SegmentTable>
// 每个 phdr 的字段：
//   p_type, p_vaddr, p_memsz, p_filesz, p_flags, p_offset, p_align
elf::abi::PT_LOAD          // 0x1
elf::abi::PF_R             // 0x4
elf::abi::PF_W             // 0x2
elf::abi::PF_X             // 0x1

// rCore
use crate::mm::{MemorySet, MapPermission};
let (ms, stack_base, entry) = MemorySet::from_elf(elf_data);
// ms.areas: Vec<MapArea>
// area.vpn_range.get_start() / get_end()
// area.map_perm: MapPermission (bitflags: R/W/X/U)
```

## 验收脚本

```bash
cd /home/zyj/OS/OSCamp/rCore-Tutorial-Code
make run BRIDGE=loader 2>&1 | tee /tmp/loader_out.log
./bridge-student/loader/check_output.sh /tmp/loader_out.log
```
