# Lab 07: hal-model

## 目标

- 理解为什么 `axhal` 当前阶段先做语义桥接。
- 观察 CPU、IRQ、TIME、ADDR、MEM 五类最小语义。

## 重点代码

- `os/src/hal_bridge/`
- `os/src/bridge.rs`
- `student/assignments/hal-model/`

## 建议命令

```bash
cd os
make check BRIDGE=hal-model OFFLINE=1
```

## 建议观察

1. 为什么 `cpu_id()` 在当前阶段固定为 0 仍然有意义。
2. 为什么 `memory_regions()` 适合作为只读快照先做出来。
3. 为什么这一步叫“语义桥接”，不是“完整移植 axhal”。
