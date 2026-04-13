# Lab 06: user-mini

## 目标

- 用一个最小用户程序把 `ELF -> syscall -> trace` 串起来。
- 观察 `write / yield / exit` 在内核中的记录方式。

## 重点代码

- `os/src/bridge.rs`
- `os/src/syscall/fs.rs`
- `os/src/syscall/process.rs`
- `bridge-user/src/bin/`
- `student/assignments/user-mini/`

## 建议命令

```bash
cd os
make check BRIDGE=user-mini OFFLINE=1
make check BRIDGE=user-mini BRIDGE_PROC=yield OFFLINE=1
```

## 建议观察

1. `bridge_hello` 和 `bridge_yield` 的事件差异。
2. 用户态行为是怎样返回到内核追踪逻辑里的。
3. 为什么这个实验最能体现“组件已经进入真实路径”。
