# Lab 05: loader-mini

## 目标

- 用 ArceOS 的 `elf` crate 建立 ELF 观察视角。
- 对照 rCore 的 `MemorySet` 理解用户程序装载。

## 重点代码

- `os/src/bridge.rs`
- `os/src/mm/memory_set.rs`
- `bridge-user/src/linker.ld`
- `student/assignments/loader-mini/`

## 建议命令

```bash
cd os
make check BRIDGE=loader-mini OFFLINE=1
```

## 建议观察

1. `PT_LOAD` 段和地址空间映射之间如何对应。
2. `entry` 和 `user_stack_base` 是如何推导出来的。
3. 为什么这里是“组件进入主路径”，但宿主系统仍然是 rCore。
