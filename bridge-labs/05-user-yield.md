# Bridge Lab 07: User Yield With ArceOS Trace

## 目标

- 在最小用户程序上感受一次完整的 `yield -> trap -> schedule -> return`。
- 用 ArceOS 的 `elf`、`kernel_guard`、`axlog` 和 `axalloc` 记录 `yield` 轨迹，建立“组件复用”的直觉。

## 重点代码

- `os/src/syscall/process.rs`
- `os/src/task/processor.rs`
- `os/src/bridge.rs`
- `oscamp/arceos/modules/elf/src/elf_bytes.rs`
- `bridge-user/src/bin/bridge_yield.rs`
- `bridge-user/src/runtime.rs`

## 任务

1. 运行 `make run BRIDGE=user-yield`。
2. 记录 `[bridge:user-elf]` 里 `bridge_yield` 的 entry 和 `PT_LOAD` 段。
3. 记录每一次 `yield step` 输出。
4. 阅读 `sys_yield()`、`suspend_current_and_run_next()` 和 `bridge::note_user_yield()` 的调用链。
5. 说明为什么这里用 `kernel_guard::IrqSave` 包住追踪更新，比直接裸写静态状态更稳妥。
6. 说明 `yield` 与阻塞等待的区别。

## 思考题

- 为什么 `yield` 不会修改进程地址空间？
- 为什么这题没有直接复用 `axtask`，而是先只接 `kernel_guard`、`axlog` 和 `axalloc`？
- 如果把 `yield_now()` 删掉，现象会怎样变化？
