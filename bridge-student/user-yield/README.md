# Bridge Lab 07: User Yield With ArceOS Trace — 学生作业

## 考察点

| 编号 | 考察内容 | 难度 |
|------|----------|------|
| Y1 | 在 BridgeUserEvent 中加入 timestamp_us 字段 | ★☆☆ |
| Y2 | note_user_yield 中记录时间戳、更新计数、推送事件 | ★★☆ |
| Y3 | 实现 yield budget 机制：超过 YIELD_BUDGET 次打印告警 | ★★☆ |
| Y4-Y5 | print_user_trace_summary：提取数据并打印基础摘要 | ★★☆ |
| Y7 | 跨验证：events 中 Yield 数 == yield_calls | ★★★ |
| Y8 | 打印 budget 状态（OK/EXCEEDED） | ★☆☆ |
| Y9 | 遍历事件，打印每个 Yield 的时间戳和与上条的间隔 | ★★★ |
| Y10 | 修改用户程序：6 次循环 + "returned from yield" 输出，触发 budget 告警 | ★★☆ |

## 建议工作流

1. 先运行参考实现：
   ```
   cd /home/zyj/OS/OSCamp/rCore-Tutorial-Code/os
   make run BRIDGE=user-yield 2>&1 | tee /tmp/user_yield_ref.log
   ```

2. 阅读（按顺序）：
   - `os/src/bridge.rs`（note_user_yield / print_user_trace_summary / YIELD_BUDGET）
   - `os/src/syscall/process.rs`（sys_yield 调用路径）
   - `os/src/task/processor.rs`（schedule 函数）
   - `os/src/timer.rs`（get_time_us 实现）
   - `bridge-user/src/bin/bridge_yield.rs`（用户程序）

3. 修改以下文件：
   - `os/src/bridge.rs`（结构体扩展 + note_user_yield + print_user_trace_summary）
   - `bridge-user/src/bin/bridge_yield.rs`（循环改 6 次 + "returned from yield"）

## 关键提示

- `YIELD_BUDGET = 5`：第 6 次 yield（count=6）时触发告警。
- yield budget 不阻止 yield 继续执行，只打印警告。
- 事件时间间隔计算：`event.timestamp_us.wrapping_sub(prev_ts)`。
- 跨验证：`events.iter().filter(|e| matches!(e.kind, Yield)).count()` 应等于 `yield_calls`。

## 验收脚本

```bash
cd /home/zyj/OS/OSCamp/rCore-Tutorial-Code
make run BRIDGE=user-yield 2>&1 | tee /tmp/user_yield_out.log
./bridge-student/user-yield/check_output.sh /tmp/user_yield_out.log
```
