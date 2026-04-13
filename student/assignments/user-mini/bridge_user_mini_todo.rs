//! Student TODO skeleton — Bridge Lab 06: User Mini Trace
//!
//! **目标**
//! 1. 把最小用户程序的 `write -> yield -> exit` 路径串起来看清楚。
//! 2. 理解为什么用户事件统计必须在内核里做，而不是只靠用户程序打印。
//! 3. 练习在不破坏主流程的前提下，为 trace 增加字段与断言。
//!
//! **建议工作流**
//! 1. `cd os && make run BRIDGE=user-mini` 看默认 `bridge_hello` 输出。
//! 2. `cd os && make run BRIDGE=user-mini BRIDGE_PROC=yield` 看 yield 版本输出。
//! 3. 对照 `os/src/syscall/fs.rs`、`os/src/syscall/process.rs` 和 `os/src/bridge.rs`。

use alloc::vec::Vec;

const YIELD_BUDGET: usize = 5;

#[derive(Clone, Copy)]
pub enum BridgeUserEventKind {
    Write { fd: usize, len: usize },
    Yield,
    Exit { code: i32 },
}

#[derive(Clone, Copy)]
pub struct BridgeUserEvent {
    pub seq: usize,
    pub kind: BridgeUserEventKind,
    pub timestamp_us: u64,
}

pub struct BridgeUserTrace {
    pub initproc_pid: Option<usize>,
    pub write_calls: usize,
    pub write_bytes: usize,
    pub write_stdout: usize,
    pub write_stderr: usize,
    pub yield_calls: usize,
    pub exit_code: Option<i32>,
    pub mem_at_create: usize,
    pub mem_at_exit: usize,
    pub events: Vec<BridgeUserEvent>,
}

pub fn note_user_write(trace: &mut BridgeUserTrace, pid: usize, fd: usize, len: usize) {
    if trace.initproc_pid == Some(pid) {
        let seq = trace.events.len();
        trace.write_calls += 1;
        trace.write_bytes += len;

        // TODO U1:
        // 按 fd 更新 stdout/stderr 计数。
        // fd == 1 => write_stdout += 1
        // fd == 2 => write_stderr += 1

        // TODO U2:
        // 记录当前时间戳，并 push 一个 Write 事件。
        // 提示：let ts = crate::timer::get_time_us() as u64;
        //      trace.events.push(BridgeUserEvent { ... })

        // TODO U3:
        // 打印一行内核侧 trace：
        // [bridge:user] write pid=<pid> fd=<fd> len=<len> total_calls=<n> total_bytes=<n> ts_us=<ts>
        let _ = seq;
        todo!("U1-U3: finish write event accounting and logging");
    }
}

pub fn note_user_yield(trace: &mut BridgeUserTrace, pid: usize) {
    if trace.initproc_pid == Some(pid) {
        let seq = trace.events.len();
        trace.yield_calls += 1;

        // TODO U4:
        // 记录 timestamp_us，并 push 一个 Yield 事件。

        // TODO U5:
        // 打印：
        // [bridge:user] yield pid=<pid> count=<n> ts_us=<ts>

        // TODO U6:
        // 如果 trace.yield_calls > YIELD_BUDGET，额外打印 budget warning。
        let _ = seq;
        todo!("U4-U6: finish yield event accounting and budget warning");
    }
}
