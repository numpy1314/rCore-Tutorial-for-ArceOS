# Bridge Lab 06: First User ELF With ArceOS Trace — 学生作业

## 考察点

| 编号 | 考察内容 | 难度 |
|------|----------|------|
| H1 | 在 BridgeUserEvent 中加入 timestamp_us 字段 | ★☆☆ |
| H2 | 在 BridgeUserTrace 中加入 write_stdout/stderr/mem_at_create/exit 字段 | ★★☆ |
| H3 | note_process_created 中记录 mem_at_create 快照，理解为何需在 IrqSave 内 | ★★☆ |
| H4 | note_user_write 中更新 fd 分类计数器并记录时间戳 | ★★☆ |
| H5 | note_user_exit 中记录 mem_at_exit 快照并推送带时间戳的 Exit 事件 | ★★☆ |
| H6-H10 | print_user_trace_summary：fd-breakdown、mem-delta、事件间隔、跨验证 Write 计数 | ★★★ |
| H12-H13 | 用户程序：新增 stderr 输出（直接调用 write syscall）和额外 stdout 行 | ★★☆ |
| H14 | 在 ELF 加载前调用 check_elf_magic，解释其必要性 | ★★☆ |

## 建议工作流

1. 先运行参考实现：
   ```
   cd /home/zyj/OS/OSCamp/rCore-Tutorial-Code/os
   make run BRIDGE=user-hello 2>&1 | tee /tmp/user_hello_ref.log
   ```

2. 阅读（按顺序）：
   - `os/src/bridge.rs`（BridgeUserTrace / 所有 note_* 函数 / print_user_trace_summary）
   - `os/src/syscall/fs.rs`（sys_write 如何调用 bridge::note_user_write）
   - `os/src/timer.rs`（get_time_us 的实现）
   - `bridge-user/src/bin/bridge_hello.rs`（用户程序结构）
   - `bridge-user/src/runtime.rs`（write syscall 的底层实现，fd=2 的用法）

3. 修改以下文件：
   - `os/src/bridge.rs`（结构体扩展 + note_* + print_user_trace_summary）
   - `bridge-user/src/bin/bridge_hello.rs`（新增 stderr 和额外 stdout 输出）

## 关键提示

- `get_time_us()` 在 `crate::timer` 里，返回 `usize`，转成 `u64` 即可。
- stderr 写法：`let _ = runtime::write(2, b"...\n");`（在用户态直接调用 write）。
- 跨验证逻辑：`events.iter().filter(|e| matches!(e.kind, Write{..})).count()` 应等于 `write_calls`。
- mem_delta 可能为正（进程期间分配了内存，exit 后尚未完全回收）。

## 验收脚本

```bash
cd /home/zyj/OS/OSCamp/rCore-Tutorial-Code
make run BRIDGE=user-hello 2>&1 | tee /tmp/user_hello_out.log
./bridge-student/user-hello/check_output.sh /tmp/user_hello_out.log
```
