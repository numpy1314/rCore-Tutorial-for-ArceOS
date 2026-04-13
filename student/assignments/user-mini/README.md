# user-mini 实验

## 目标

用一个最小用户程序把 "ELF 装载 -> write -> yield -> 退出" 串起来，
理解 syscall 路径和事件追踪。

这是 user-hello 和 user-yield 的合并简化版。

## 背景

ArceOS crate (`axlog`, `kernel_guard`, `axalloc`, `elf`) 已经在内核中工作，
现在通过一个最小用户态程序观察它们如何协同。

## 学生任务

### 任务 1: 补全事件追踪字段 (4分)

在 `os/src/bridge.rs` 中找到 `note_user_write` 和 `note_user_yield` 函数：

```rust
pub fn note_user_write(pid: usize, fd: usize, len: usize) {
    let _guard = kernel_guard::IrqSave::new();
    let mut trace = BRIDGE_USER_TRACE.exclusive_access();
    if trace.initproc_pid == Some(pid) {
        let seq = trace.events.len();
        trace.write_calls += 1;
        trace.write_bytes += len;
        // TODO: 更新 write_stdout 或 write_stderr 计数
        // TODO: 获取当前时间戳并创建 BridgeUserEvent::Write 事件
        todo!()
    }
}

pub fn note_user_yield(pid: usize) {
    let _guard = kernel_guard::IrqSave::new();
    let mut trace = BRIDGE_USER_TRACE.exclusive_access();
    if trace.initproc_pid == Some(pid) {
        let seq = trace.events.len();
        trace.yield_calls += 1;
        // TODO: 获取当前时间戳并创建 BridgeUserEvent::Yield 事件
        // TODO: 如果 yield_calls > YIELD_BUDGET，打印警告
        todo!()
    }
}
```

完成上述 TODO。

### 任务 2: 解释 syscall 路径 (3分)

回答以下问题：

1. `sys_write` -> `note_user_write` 的调用链是怎么建立的？
2. `sys_yield` -> `note_user_yield` 的调用链是怎么建立的？
3. 为什么 `note_user_*` 函数内部要使用 `IrqSave` guard？

### 任务 3: 观察用户程序行为 (3分)

运行以下两个用户程序，对比输出差异：

```bash
# 使用 bridge_hello (只 write，不 yield)
cd os && make run BRIDGE=user-mini

# 使用 bridge_yield (write + yield)
cd os && make run BRIDGE=user-mini BRIDGE_PROC=yield
```

回答：
1. `bridge_hello` 的事件列表包含哪些类型的事件？
2. `bridge_yield` 的事件列表比前者多了什么？
3. 从事件时间戳能观察到什么规律？

## 验收标准

运行命令：
```bash
cd os && make run BRIDGE=user-mini 2>&1 | tee /tmp/user_mini.log
../student/assignments/user-mini/check_output.sh /tmp/user_mini.log
```

期望输出包含：
```
[OK] Bridge user-mini started
[OK] Write event recorded
[OK] Yield event recorded (if applicable)
[OK] Exit event recorded
[OK] Summary printed
[OK] Event cross-validation passed
```

## 进阶思考

- 对比 `user-mini` 和完整 `axtask` 的区别：
  - 这里为什么没有真正的多任务调度？
  - 如果要接入 `axtask`，需要替换哪些部分？

## 参考

- `os/src/bridge.rs` - 事件追踪实现
- `os/src/syscall/fs.rs` - sys_write 实现
- `os/src/syscall/process.rs` - sys_yield 实现
- `student/assignments/user-mini/bridge_user_mini_todo.rs` - 学生版 TODO 骨架
- `bridge-user/src/bin/bridge_hello.rs` - 最小用户程序
- `bridge-user/src/bin/bridge_yield.rs` - yield 用户程序
