# loader-mini 实验

## 目标

建立 "ArceOS 的 ELF 观察视角" 与 rCore `MemorySet` 之间的映射关系。

本实验是 `loader` 的精简版，保留核心观察点，移除过多段追踪细节。

## 背景

ArceOS 的 `elf` crate 提供了：

```rust
use elf::endian::AnyEndian;
use elf::ElfBytes;

let file = ElfBytes::<AnyEndian>::minimal_parse(data)?;
let entry = file.ehdr.e_entry;
for phdr in file.segments()?.iter().filter(|p| p.p_type == elf::abi::PT_LOAD) {
    // PT_LOAD 段: 需要加载到内存的程序段
}
```

关键概念：
- **Entry point**: 程序开始执行的地址
- **PT_LOAD**: 需要加载到内存的段（代码段、数据段等）
- **BSS**: `.bss` 段，文件中不占空间，内存中需要清零

## 学生任务

### 任务 1: 验证 ELF 文件头 (2分)

在 `os/src/bridge.rs` 中完成：

```rust
fn check_elf_magic(data: &[u8]) -> bool {
    // TODO: 检查 data[0..4] 是否等于 0x7f, 'E', 'L', 'F'
}
```

### 任务 2: 解析 ELF 并打印关键信息 (3分)

```rust
fn run_loader_demo() {
    let elf_data = /* 从文件系统读取 bridge_hello */;
    
    // TODO: 使用 ElfBytes 解析 ELF
    let file = ElfBytes::<AnyEndian>::minimal_parse(elf_data).expect("parse ELF");
    
    // TODO: 打印 entry point 和 program header 数量
    println!("[bridge:loader] entry={:#x} phnum={}", 
             file.ehdr.e_entry, file.ehdr.e_phnum);
}
```

### 任务 3: 过滤 PT_LOAD 段 (4分)

```rust
// TODO: 遍历 segments，只处理 PT_LOAD 类型
if let Some(segments) = file.segments() {
    for phdr in segments.iter().filter(|p| p.p_type == elf::abi::PT_LOAD) {
        let vstart = phdr.p_vaddr as usize;
        let vend = vstart + phdr.p_memsz as usize;
        let bss_bytes = phdr.p_memsz.saturating_sub(phdr.p_filesz);
        
        // TODO: 打印: vaddr范围, filesz, memsz, bss大小
        // TODO: 打印: flags (使用 elf_flags_string 转换)
    }
}
```

### 任务 4: 与 MemorySet 对比 (1分)

```rust
// 使用 rCore 的 MemorySet::from_elf 解析同一个 ELF
let (memory_set, rcore_stack_base, rcore_entry) = MemorySet::from_elf(elf_data);

// TODO: 断言 rcore_entry == file.ehdr.e_entry
// TODO: 遍历 memory_set.areas，对比 ELF 段和 rCore 映射的对应关系
```

回答：
1. ELF 的 `PT_LOAD` 段和 rCore 的 `MapArea` 是如何对应的？
2. `R-XU` 和 `RW-U` 分别代表什么权限？
3. 栈基地址是如何推导的？（提示: 最大 vaddr 对齐 + guard page）

## 验收标准

运行命令：
```bash
cd os && make run BRIDGE=loader-mini 2>&1 | tee /tmp/loader.log
../student/assignments/loader-mini/check_output.sh /tmp/loader.log
```

期望输出包含：
```
[OK] ELF magic valid
[OK] Entry point printed
[OK] PT_LOAD segments found
[OK] Segment info printed (vaddr, filesz, memsz, bss, flags)
[OK] Cross-validation with MemorySet passed
```

## 进阶思考

- 对比 ArceOS `elf` crate 和 rCore 的 `MemorySet::from_elf`：
  - `elf` crate 是纯解析，不做内存操作
  - `MemorySet` 负责实际的页表映射
  - 为什么这种分层是有意义的？

- 如果要支持动态链接（.so 文件），ELF 解析需要增加哪些步骤？

## 参考

- `os/src/bridge.rs` - 包含 run_loader_demo
- `os/src/mm/memory_set.rs` - rCore MemorySet 实现
- `oscamp/arceos/modules/elf` - ArceOS elf crate
- `bridge-user/src/linker.ld` - 用户程序链接脚本
