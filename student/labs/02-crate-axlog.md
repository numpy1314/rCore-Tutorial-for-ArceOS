# Lab 02: crate-axlog

## 目标

- 理解 ArceOS crate 如何接入宿主内核。
- 理解 `LogIf` 这种适配接口的意义。

## 重点代码

- `os/src/arceos_crates.rs`
- `os/src/bridge.rs`
- `student/assignments/crate-axlog/`

## 建议命令

```bash
cd os
make check BRIDGE=crate-axlog OFFLINE=1
```

## 建议观察

1. `ax_println!` 为什么能在 rCore 内核中直接工作。
2. 哪一部分属于 ArceOS crate，哪一部分属于宿主适配。
3. 为什么日志组件适合作为第一批桥接组件。
