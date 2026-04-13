# Lab 01: model

## 目标

- 建立对当前 rCore 宿主内核的整体认识。
- 理解静态区、栈地址和页表 token 的含义。

## 重点代码

- `os/src/main.rs`
- `os/src/bridge.rs`
- `os/src/mm/mod.rs`

## 建议命令

```bash
cd os
make run BRIDGE=model
```

## 建议观察

1. 静态变量地址和栈变量地址为什么都在内核地址空间。
2. `kernel satp token` 为什么能代表当前内核页表。
3. 这个实验为什么仍然是在观察 rCore，而不是 ArceOS。
