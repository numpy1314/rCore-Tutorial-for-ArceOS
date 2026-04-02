# Bridge Lab 06: First User ELF With ArceOS Trace

## 目标

- 从“内核里分析 ELF”走到“真的把 ELF 当成进程跑起来”。
- 在运行最小用户程序时，顺手接触 ArceOS 的 `elf`、`axlog`、`kernel_guard` 与 `axalloc`。

## 重点代码

- `os/src/task/mod.rs`
- `os/src/task/process.rs`
- `os/src/syscall/fs.rs`
- `os/src/bridge.rs`
- `oscamp/arceos/modules/elf/src/elf_bytes.rs`
- `bridge-user/src/bin/bridge_hello.rs`
- `bridge-user/src/runtime.rs`

## 任务

1. 运行 `make run BRIDGE=user-hello`。
2. 找出 `bridge_hello` 是如何变成 `initproc` 的。
3. 阅读 `[bridge:user-elf]` 输出，说明 ArceOS `elf` crate 在这里解析了什么。
4. 找出用户态打印最终调用的 syscall。
5. 阅读 `os/src/bridge.rs` 里的追踪逻辑，说明 `kernel_guard::IrqSave` 和事件 `Vec` 分别起什么作用。
6. 解释用户程序退出后，QEMU 为什么也退出。

## 思考题

- `ProcessControlBlock::new()` 和 `MemorySet::from_elf()` 分工是什么？
- `axlog::ax_println!` 和 rCore 自带 `println!` 在这个实验里分别承担什么角色？
- 为什么这里的事件缓冲区虽然只是 `Vec`，但已经在走 ArceOS 的 `axalloc`？
- 为什么在 `user-hello` 里提前打印 ELF program header，有助于理解后面的进程启动？
- 这个实验对应到 oscamp 的哪一类内容？
