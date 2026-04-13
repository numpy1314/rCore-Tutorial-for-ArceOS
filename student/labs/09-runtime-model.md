# Lab 09: runtime-model

## 目标

- 理解为什么 `axtask/axruntime` 当前只能先建模。
- 看清启动入口、trap、调度三者与运行时的耦合关系。

## 重点代码

- `os/src/bridge.rs`
- `student/assignments/runtime-model/`

## 建议命令

```bash
cd os
make check BRIDGE=runtime-model OFFLINE=1
```

## 建议观察

1. `phase-map` 为什么只到 model 层而没有直接替换调度。
2. `_start` 冲突为什么会阻止直接接入完整运行时。
3. 为什么“先建模”不是退步，而是控制复杂度。
