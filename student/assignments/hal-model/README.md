# hal-model 实验

## 目标

理解当前 rCore 内核中最小的 `axcpu/axhal` 语义桥接点，而不是直接替换完整运行时。

本实验关注四类语义：

- CPU ID
- 中断开关
- 单调时间
- 地址转换
- 内存区间快照

## 学生任务

### 任务 1: 阅读最小桥接层

阅读：

- `os/src/hal_bridge/cpu.rs`
- `os/src/hal_bridge/irq.rs`
- `os/src/hal_bridge/time.rs`
- `os/src/hal_bridge/mem.rs`

说明：

1. 为什么 `cpu_id()` 目前可以固定返回 `0`
2. 为什么 `phys_to_virt()` 在本阶段可以先做恒等映射
3. 为什么这一步叫“语义桥接”而不是“完整移植 axhal”
4. `memory_regions()` 为什么适合先做成只读快照

### 任务 2: 观察运行输出

运行：

```bash
cd os && make run BRIDGE=hal-model
```

回答：

1. `irq-transition before / enabled / after` 三个值分别表示什么
2. `t1 >= t0` 为什么只能验证“单调”，不能验证“真实时间精度”
3. `sentinel_va` 和 `sentinel_pa` 在当前内核中是什么关系
4. `mem-regions count / free / mmio` 分别在说明什么

## 验收标准

```bash
cd os && make run BRIDGE=hal-model 2>&1 | tee /tmp/hal_model.log
../student/assignments/hal-model/check_output.sh /tmp/hal_model.log
```
