# Lab 03: crate-guard

## 目标

- 理解 `kernel_guard::IrqSave` 的 RAII 语义。
- 理解关中断临界区为什么适合先做组件接入。

## 重点代码

- `os/src/bridge.rs`
- `student/assignments/crate-guard/`

## 建议命令

```bash
cd os
make check BRIDGE=crate-guard OFFLINE=1
```

## 建议观察

1. `sie` 在进入、嵌套和退出临界区时怎么变化。
2. 为什么 `drop` 行为对这个实验很重要。
3. 为什么 guard 比调度器组件更适合先接入。
