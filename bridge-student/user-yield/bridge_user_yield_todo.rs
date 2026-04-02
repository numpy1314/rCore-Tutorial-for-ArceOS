//! Student TODO skeleton — Bridge Lab 07: User Yield With ArceOS Trace
//!
//! **目标**
//! 1. 在 Yield 事件中加入微秒时间戳（get_time_us），计算 yield 间隔。
//! 2. 实现 yield budget 机制：超过 YIELD_BUDGET 次时打印告警。
//! 3. 在 print_user_trace_summary 中做跨验证：events 中的 Yield 数 == yield_calls。
//! 4. 修改用户程序：每次 yield 前后各打印一行，观察用户态消息与内核 yield 日志的交错顺序。
//! 5. 通过增大循环次数触发 yield-budget 告警，理解 budget 机制的意义。
//!
//! **建议工作流**
//! 1. `cd os && make run BRIDGE=user-yield` 观察参考输出。
//! 2. 阅读 `os/src/bridge.rs`（note_user_yield / print_user_trace_summary / YIELD_BUDGET）。
//! 3. 阅读 `os/src/syscall/process.rs`（sys_yield 调用路径）。
//! 4. 阅读 `bridge-user/src/bin/bridge_yield.rs`。
//! 5. 把本文件中的 TODO 补完，再迁回相应的内核文件。

// ====================================================================
// 需要修改的内核结构（在 os/src/bridge.rs 中）
// ====================================================================

/// 扩展后的事件结构体（学生版）。
#[derive(Clone, Copy)]
struct BridgeUserEvent {
    seq: usize,
    kind: BridgeUserEventKind,
    // TODO Y1:
    // 新增字段 timestamp_us: u64
    // 取值来源：crate::timer::get_time_us() as u64
}

#[derive(Clone, Copy)]
enum BridgeUserEventKind {
    Yield,
    Exit { code: i32 },
}

// ====================================================================
// 需要修改的内核函数（在 os/src/bridge.rs 中）
// ====================================================================

/// yield_calls 超过此值时打印 budget-exceeded 告警。
const YIELD_BUDGET: usize = 5;

/// 在 note_user_yield 中记录时间戳、实现 budget 检查。
pub fn note_user_yield_student(pid: usize) {
    let _guard = kernel_guard::IrqSave::new();
    let mut trace = BRIDGE_USER_TRACE.exclusive_access();
    if trace.initproc_pid == Some(pid) {
        let seq = trace.events.len();

        // TODO Y2:
        // 1. trace.yield_calls += 1
        // 2. 读时间戳：let ts = crate::timer::get_time_us() as u64;
        // 3. push 带时间戳的 Yield 事件：
        //      BridgeUserEvent { seq, kind: Yield, timestamp_us: ts }
        //
        // 打印（新增 ts_us= 字段）：
        //   [bridge:user] yield pid=... count=... ts_us=...
        let _ = seq;

        // TODO Y3 (yield budget):
        // 如果 trace.yield_calls > YIELD_BUDGET，打印告警：
        //   [bridge:user] yield-budget EXCEEDED: calls=... budget=...
        //
        // 在注释中回答：
        //   YIELD_BUDGET 设计成 5 有什么意义？
        //   如果一个进程 yield 了 1000 次，说明了什么？
        //
        // YOUR ANSWER:
        // ...
    }
}

/// 打印摘要，包含：时间戳与间隔、跨验证、budget 状态。
pub fn print_user_trace_summary_student(pid: usize) {
    // TODO Y4 (数据提取):
    // 从 BRIDGE_USER_TRACE 中提取：
    //   yield_calls, exit_code, events
    // （在 IrqSave guard 内完成）
    let (yield_calls, exit_code, events) = {
        todo!("Y4: extract trace fields under IrqSave")
    };

    // TODO Y5 (基础摘要):
    // 打印：
    //   [bridge:user] summary pid=... yields=... exit=...

    // TODO Y6 (allocator 信息):
    // 打印：
    //   [bridge:user] trace-buffer events=... allocator=...

    // TODO Y7 (跨验证 Yield 事件数):
    // 统计 events 中 BridgeUserEventKind::Yield 的个数。
    // 打印：
    //   [bridge:user] event-yield-count=... yield_calls=...
    // 用 bridge_assert! 验证（不要删掉，check 脚本依赖）：
    //   bridge_assert!(yield_event_count == yield_calls, "user/yield-event-count-matches");
    //
    // 在注释中回答：
    //   什么情况下 event_yield_count != yield_calls？（Hint: 并发/重入场景）
    //
    // YOUR ANSWER:
    // ...

    // TODO Y8 (budget 状态):
    // 打印一行说明是否超出 budget：
    //   [bridge:user] yield-budget: calls=... budget=... status=OK/EXCEEDED

    // TODO Y9 (事件日志 + 时间间隔):
    // 遍历 events，对每个 Yield 事件打印：
    //   [bridge:user] event#N yield ts=... dt=Some(...us)
    // 对 Exit 事件打印：
    //   [bridge:user] event#N exit code=... ts=...
    //
    // dt 是与上一条事件的时间差（第一条为 None）。
    //
    // 在注释中回答：
    //   两次 yield 之间的 dt 包含了哪些内核操作的开销？
    //   （Hint: trap 入内核、schedule_next、trap 返回用户态、用户代码执行到下一次 yield）
    //
    // YOUR ANSWER:
    // ...

    let _ = (yield_calls, exit_code, events);
}

// ====================================================================
// 需要修改的用户态程序（bridge-user/src/bin/bridge_yield.rs）
// ====================================================================

/// 学生版用户程序入口。
///
/// 要求：
/// 1. 保留原有的 `yield step N` 输出。
/// 2. 在每次 yield_now() **之后**新增一行输出：
///      `[bridge-user] returned from yield step N`
///    这样你可以观察用户态消息与内核 `[bridge:user] yield` 日志的交错顺序。
/// 3. 把循环次数从 3 改成 6，触发 yield-budget 告警（YIELD_BUDGET=5）。
/// 4. 观察并记录：
///    - 第几次 yield 后出现 "[bridge:user] yield-budget EXCEEDED"？
///    - 触发告警后程序是否继续运行？
pub fn yield_main_student() -> i32 {
    // TODO Y10 (修改循环):
    // 原始代码：
    //   for step in 0..3 {
    //       println!("[bridge-user] yield step {}", step);
    //       runtime::yield_now();
    //   }
    //
    // 修改为 6 次循环，并在 yield_now() 之后增加 "returned from yield" 打印。
    // 格式：
    //   [bridge-user] yield step N
    //   runtime::yield_now();
    //   [bridge-user] returned from yield step N
    //
    // 观察并在注释中回答：
    //   从串口输出来看，"[bridge-user] yield step N" 和
    //   "[bridge:user] yield pid=... count=..." 哪个先出现？为什么？
    //
    // YOUR ANSWER:
    // ...

    0
}
