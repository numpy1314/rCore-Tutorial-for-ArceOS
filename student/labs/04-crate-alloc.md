# Lab 04: crate-alloc

## 目标

- 理解 ArceOS 分配接口如何进入 rCore。
- 观察字节分配、页分配和统计信息。

## 重点代码

- `os/src/bridge.rs`
- `os/src/mm/heap_allocator.rs`
- `student/assignments/crate-alloc/`

## 建议命令

```bash
cd os
make check BRIDGE=crate-alloc OFFLINE=1
```

## 建议观察

1. `GlobalPage` 和 `Box/Vec` 的观察视角有什么差异。
2. 为什么这里强调接口复用，而不是让学生重写分配器。
3. 统计信息为什么是教学上很有价值的输出。
