# runtime-model 实验

## 目标

理解为什么 `axtask/axruntime` 在当前阶段只能先做“运行时相位建模”，而不能像 `axlog/axalloc` 那样直接当普通 crate 链接进 rCore 启动路径。

本实验关注：

- 启动入口 `_start` 的冲突边界
- 运行时相位和 rCore 现有启动顺序的映射关系
- 调度 / trap / boot entry 为什么要单独评估

## 学生任务

### 任务 1: 阅读运行时建模输出

运行：

```bash
cd os && make run BRIDGE=runtime-model
```

回答：

1. `phase-map alloc=true fs=true multitask=model-only trap=model-only` 表示什么
2. 为什么 `satp_root != 0` 只说明内核地址空间已建立，不说明已经接入 `axruntime`
3. 为什么这里把 `multitask` 和 `trap` 标为 `model-only`

### 任务 2: 分析接入边界

说明：

1. 为什么直接链接带启动入口的运行时 crate 会和 rCore `_start` 冲突
2. 如果后续真的要接 `axtask`，最先要改的是哪些模块
3. 为什么这题适合作为“扩展实验”，不适合并入首轮 6 题主线

## 验收标准

```bash
cd os && make run BRIDGE=runtime-model 2>&1 | tee /tmp/runtime_model.log
../student/assignments/runtime-model/check_output.sh /tmp/runtime_model.log
```
