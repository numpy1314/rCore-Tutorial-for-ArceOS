# crate-axlog 实验

## 目标

理解 ArceOS 的 `axlog` crate 是如何通过 `LogIf` trait 桥接到 rCore 内核的。

这是第一个显式桥接实验：学生需要亲手完成适配层，而不是被动使用现成的日志功能。

## 背景

ArceOS 的 `axlog` crate 通过 `LogIf` trait 把日志能力挂到宿主内核上，当前实验中需要关注的接口是：

```rust
pub trait LogIf {
    fn console_write_str(s: &str);
    fn current_time() -> Duration;
    fn current_cpu_id() -> Option<usize>;
    fn current_task_id() -> Option<u64>;
}
```

要让 `axlog` 在 rCore 内核中工作，需要：
1. 为 rCore 实现 `LogIf` trait
2. 让 `axlog::ax_println!` 最终能落到 rCore 的 `console::print`

## 当前状态

教师版完整实现位于 `os/src/arceos_crates.rs`，学生模板位于 `student/assignments/crate-axlog/bridge_axlog_todo.rs`。

## 学生任务

### 任务 1: 完成 `LogIf` 实现 (3分)

先阅读 `student/assignments/crate-axlog/bridge_axlog_todo.rs`，再对照教师版 `os/src/arceos_crates.rs`：

```rust
impl axlog::LogIf for AxLogIfImpl {
    fn console_write_str(s: &str) {
        // TODO: 使用 crate::console::print(format_args!("{}", s))
        todo!()
    }

    fn current_time() -> Duration {
        // TODO: 使用 crate::timer::get_time_us() 返回 Duration::from_micros(...)
        todo!()
    }

    fn current_cpu_id() -> Option<usize> {
        // TODO: 单核实验环境直接返回 Some(0)
        todo!()
    }

    fn current_task_id() -> Option<u64> {
        // TODO: 从 crate::task::current_task() 提取 tid
        todo!()
    }
}
```

完成上述四个函数。

### 任务 2: 解释桥接原理 (2分)

回答以下问题：

1. 为什么 `axlog::ax_println!` 最终能调用到 rCore 的 `print!`？
2. 如果去掉 `LogIf` 实现，`ax_println!` 会输出什么？为什么？
3. 为什么单核实验环境里 `current_cpu_id()` 可以先返回 `Some(0)`？

## 验收标准

运行命令：
```bash
cd os && make run BRIDGE=crate-axlog
```

期望输出包含：
```
[bridge:crate-axlog] ArceOS axlog crate bridging demo
[bridge:crate-axlog] This output goes through LogIf trait
[bridge] ASSERT crate-axlog/basic-output: PASSED
[bridge:crate-axlog] Bridge complete - axlog crate successfully integrated
```

## 进阶思考

- 对比 ArceOS 的日志宏 (`info!`, `warn!`, `error!`, `debug!`) 与 rCore 的 `println!`，
  思考为什么组件化设计倾向于使用带级别的日志而不是直接打印。

## 参考

- `student/assignments/crate-axlog/bridge_axlog_todo.rs` - 学生版 TODO 骨架
- `os/src/arceos_crates.rs` - 教师版 LogIf 实现
- `os/src/console.rs` - rCore 的 print! 实现
- `os/src/timer.rs` - 时间获取接口
