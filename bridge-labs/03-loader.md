# Bridge Lab 03: Minimal Loader

## 目标

- 先用 ArceOS 的 `elf` crate 看清 ELF 本身，再看 rCore 如何把它映射进地址空间。

## 重点代码

- `oscamp/arceos/modules/elf/src/elf_bytes.rs`
- `os/src/mm/memory_set.rs`
- `os/src/bridge.rs`
- `bridge-user/src/linker.ld`

## 任务

1. 运行 `make run BRIDGE=loader`。
2. 记录 `elf::ElfBytes` 打印出的 ELF entry 和 program headers。
3. 记录每个映射段的地址范围和权限。
4. 对照说明 `PT_LOAD` 段和 `MemorySet` 映射之间的关系。
5. 解释 `user_stack_base` 是怎么来的。

## 思考题

- `MapType::Framed` 在这里意味着什么？
- 为什么用户段权限需要带 `U`？
- 为什么这里先引入 ArceOS 的 `elf` crate，而不是只看 `xmas-elf`？
