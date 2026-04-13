# Student Materials

这里收拢了学生需要直接阅读和完成的全部材料。

## 学习顺序

建议按下面顺序推进：

1. `guide.md`
2. `labs/01-model.md`
3. `labs/02-crate-axlog.md`
4. `labs/03-crate-guard.md`
5. `labs/04-crate-alloc.md`
6. `labs/05-loader-mini.md`
7. `labs/06-user-mini.md`
8. `labs/07-hal-model.md`
9. `labs/08-fs-axfs.md`
10. `labs/09-runtime-model.md`

## 目录说明

- `guide.md`: 先解释什么是 libOS、什么是组件化设计、为什么要从 rCore 渐进走向 ArceOS。
- `labs/`: 每个实验的目标、观察点、建议命令。
- `assignments/`: 每个实验的学生作业骨架、TODO 文件和验收脚本。

## 正式实验主线

| 顺序 | 实验 | 命令 | 作业目录 |
|------|------|------|---------|
| 1 | `model` | `cd os && make run BRIDGE=model` | 纯观察，无单独骨架 |
| 2 | `crate-axlog` | `cd os && make check BRIDGE=crate-axlog OFFLINE=1` | `assignments/crate-axlog/` |
| 3 | `crate-guard` | `cd os && make check BRIDGE=crate-guard OFFLINE=1` | `assignments/crate-guard/` |
| 4 | `crate-alloc` | `cd os && make check BRIDGE=crate-alloc OFFLINE=1` | `assignments/crate-alloc/` |
| 5 | `loader-mini` | `cd os && make check BRIDGE=loader-mini OFFLINE=1` | `assignments/loader-mini/` |
| 6 | `user-mini` | `cd os && make check BRIDGE=user-mini OFFLINE=1` | `assignments/user-mini/` |

## 扩展实验

| 实验 | 命令 | 作业目录 |
|------|------|---------|
| `hal-model` | `cd os && make check BRIDGE=hal-model OFFLINE=1` | `assignments/hal-model/` |
| `fs-axfs` | `cd os && make check BRIDGE=fs-axfs FS_BACKEND=axfs OFFLINE=1` | `assignments/fs-axfs/` |
| `runtime-model` | `cd os && make check BRIDGE=runtime-model OFFLINE=1` | `assignments/runtime-model/` |

## 推荐回归命令

```bash
cd os
make check-main OFFLINE=1
make check-axfs OFFLINE=1
```

这两个命令不是新的单独实验，而是把若干实验按主题串起来批量验收。

### `check-main` 会依次检查什么

| 命令项 | 作用 | 对应材料 |
|------|------|---------|
| `crate-axlog` | 验证 `axlog` 是否已经通过 `LogIf` 正确桥接到 rCore 控制台输出 | `labs/02-crate-axlog.md` / `assignments/crate-axlog/` |
| `crate-guard` | 验证 `kernel_guard::IrqSave` 的关中断、恢复与嵌套语义 | `labs/03-crate-guard.md` / `assignments/crate-guard/` |
| `crate-alloc` | 验证 `axalloc` 的页分配、统计信息和跨页写读行为 | `labs/04-crate-alloc.md` / `assignments/crate-alloc/` |
| `hal-model` | 验证最小 HAL 语义桥接：CPU、IRQ、TIME、ADDR、MEM | `labs/07-hal-model.md` / `assignments/hal-model/` |
| `loader-mini` | 验证 ELF 解析、`PT_LOAD` 观察和与 `MemorySet::from_elf` 的对照 | `labs/05-loader-mini.md` / `assignments/loader-mini/` |
| `user-mini` | 验证最小用户程序的 `write -> exit` 路径和事件追踪 | `labs/06-user-mini.md` / `assignments/user-mini/` |
| `user-mini BRIDGE_PROC=yield` | 验证带 `yield` 的用户程序路径，重点观察调度让出事件 | `labs/06-user-mini.md` / `assignments/user-mini/` |
| `runtime-model` | 验证运行时相位建模，说明为什么 `axtask/axruntime` 还不能直接接管启动路径 | `labs/09-runtime-model.md` / `assignments/runtime-model/` |

也就是说，`check-main` 对应的是“主线教学实验全回归”。如果它全部通过，说明主课程路径基本正常。

### `check-axfs` 会依次检查什么

| 命令项 | 作用 | 对应材料 |
|------|------|---------|
| `fs-axfs FS_BACKEND=axfs` | 验证 `FS_BACKEND=axfs` 口径下的 FAT 数据路径、连续写回和 `TRUNC` 语义 | `labs/08-fs-axfs.md` / `assignments/fs-axfs/` |
| `loader-mini FS_BACKEND=axfs` | 验证切到 `axfs` 迁移口径后，用户程序 ELF 仍能从文件系统中正确读出 | `labs/05-loader-mini.md` / `assignments/loader-mini/` |
| `user-mini FS_BACKEND=axfs` | 验证文件系统后端切换后，最小用户程序仍能正常装载并执行 `write -> exit` | `labs/06-user-mini.md` / `assignments/user-mini/` |
| `user-mini BRIDGE_PROC=yield FS_BACKEND=axfs` | 验证在 `axfs` 迁移口径下，带 `yield` 的用户程序路径也仍然正确 | `labs/06-user-mini.md` / `assignments/user-mini/` |

也就是说，`check-axfs` 对应的是“文件系统迁移路径专项回归”。它不是在验证完整 ArceOS `axfs` 已经替换完成，而是在验证当前这条迁移原型是否稳定。

### 学生应如何使用这两个命令

- 刚开始做单个实验时，优先跑对应的 `make check BRIDGE=...`。
- 做完一轮主线实验后，跑一次 `make check-main OFFLINE=1`。
- 做文件系统扩展实验时，再跑 `make check-axfs OFFLINE=1`。
- 看到某一项最后打印 `ALL CHECKS PASSED`，就表示该项实验的“构建 + 启动 + 输出校验”已经全部通过。
