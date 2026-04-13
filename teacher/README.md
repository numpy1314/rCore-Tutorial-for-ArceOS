# Teacher Materials

这里收拢了授课教师需要的教学材料。

## 使用顺序

1. 先读 `README.md` 了解课程结构与代码入口。
2. 再读 `outline.md` 选择 `4 次课版本` 或 `6 次课版本`。
3. 上课时配合 `../student/guide.md` 和 `../student/labs/` 使用。

## 教学目标

这套实验要讲清三件事：

1. 什么是 `libOS`。
2. 为什么组件化设计在操作系统里重要。
3. 如何把一个已有教学内核渐进改造成能够承载 ArceOS 组件的宿主系统。

## 教学主线

| 阶段 | 实验 | 关键思想 |
|------|------|---------|
| 宿主内核视角 | `model` | 先确认当前系统仍然是 rCore 主骨架 |
| 低耦合组件接入 | `crate-axlog` / `crate-guard` / `crate-alloc` | trait 适配、RAII、分配接口复用 |
| 组件进入主路径 | `loader-mini` / `user-mini` | ELF 解析、用户装载、syscall 事件链 |
| 语义桥接与迁移 | `hal-model` / `fs-axfs` / `runtime-model` | HAL 语义桥、FAT 数据路径、运行时建模 |

## 学生材料入口

- 学生总入口：[`../student/README.md`](../student/README.md)
- 学生讲义：[`../student/guide.md`](../student/guide.md)
- 学生实验说明：[`../student/labs/`](../student/labs)
- 学生作业骨架：[`../student/assignments/`](../student/assignments)

## 代码结构建议讲法

建议老师把代码分成五块给学生解释：

- `os/src/bridge.rs`: 所有 bridge 实验的统一入口。
- `os/src/arceos_crates.rs`: `axlog` 等低耦合组件的宿主适配层。
- `os/src/hal_bridge/`: `axhal` 风格的最小语义桥接层。
- `os/src/fs/`: 双后端文件系统实现与块设备适配层。
- `bridge-user/src/bin/`: 最小用户态样例程序。

## 建议课堂演示命令

```bash
cd os
make check-main OFFLINE=1
make check-axfs OFFLINE=1
```

这两个命令适合老师做“整套实验已经跑通”的课堂演示，但上课时最好不要只放命令名，要明确告诉学生它们各自覆盖哪些实验。

### `check-main` 的教师讲法

| 命令项 | 课堂上应强调什么 |
|------|----------------|
| `crate-axlog` | 第一类低耦合组件接入：日志能力如何通过适配接口挂到宿主内核 |
| `crate-guard` | RAII 与临界区语义为什么适合先桥接 |
| `crate-alloc` | 接口复用、页分配和统计信息如何成为教学观察点 |
| `hal-model` | 高耦合平台能力为什么要先做语义桥接 |
| `loader-mini` | ELF 观察视角如何进入真实装载路径 |
| `user-mini` | 最小用户程序如何把 `write -> exit` 串回内核事件链 |
| `user-mini BRIDGE_PROC=yield` | `yield` 事件如何暴露“让出 CPU”这一运行时现象 |
| `runtime-model` | 为什么 `axtask/axruntime` 当前只能先建模，不能直接替换启动路径 |

因此，`check-main` 更适合老师作为“主线课程总回归”来讲。

### `check-axfs` 的教师讲法

| 命令项 | 课堂上应强调什么 |
|------|----------------|
| `fs-axfs FS_BACKEND=axfs` | `FS_BACKEND=axfs` 当前是迁移口径，不是已经整包替换完成 |
| `loader-mini FS_BACKEND=axfs` | 切换文件系统口径后，ELF 读取链路仍要保持稳定 |
| `user-mini FS_BACKEND=axfs` | 文件系统迁移不能破坏最小用户程序装载与执行 |
| `user-mini BRIDGE_PROC=yield FS_BACKEND=axfs` | 文件系统切换后，运行路径和事件追踪仍要稳定可观察 |

因此，`check-axfs` 更适合老师作为“文件系统迁移专项回归”来讲。

### 老师上课时建议直接说清楚

- `check-main` 通过，表示主线桥接实验全部通过。
- `check-axfs` 通过，表示文件系统迁移原型路径通过。
- 二者都不等于“整个 rCore 已被 ArceOS 完整替换”。
