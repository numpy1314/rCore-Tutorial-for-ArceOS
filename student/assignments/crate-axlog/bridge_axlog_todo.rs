//! Student TODO skeleton — Bridge Lab 02: Axlog Adapter In rCore
//!
//! **目标**
//! 1. 理解 ArceOS `axlog` 为什么不直接依赖某个具体内核。
//! 2. 为 rCore 提供 `LogIf` 适配层，让 `ax_println!` 能真正落到控制台。
//! 3. 搞清楚时间、CPU id、task id 这些上下文信息是如何被桥进去的。
//!
//! **建议工作流**
//! 1. `cd os && make run BRIDGE=crate-axlog` 先看教师版输出。
//! 2. 阅读本文件，先补 TODO。
//! 3. 再对照 `os/src/arceos_crates.rs` 的教师版实现。

use core::time::Duration;

pub struct AxLogIfImpl;

#[crate_interface::impl_interface]
impl axlog::LogIf for AxLogIfImpl {
    fn console_write_str(s: &str) {
        // TODO A1:
        // 把 axlog 给出的字符串转交给 rCore 控制台输出。
        // 提示：crate::console::print(format_args!("{}", s));
        todo!("A1: bridge console_write_str to crate::console::print")
    }

    fn current_time() -> Duration {
        // TODO A2:
        // 使用 crate::timer::get_time_us() 获取微秒，再转成 Duration。
        // 提示：Duration::from_micros(...)
        todo!("A2: bridge current_time to get_time_us")
    }

    fn current_cpu_id() -> Option<usize> {
        // TODO A3:
        // 当前 bridge lab 运行在单核 QEMU 上，可以先固定返回 Some(0)。
        todo!("A3: return the single-core CPU id")
    }

    fn current_task_id() -> Option<u64> {
        // TODO A4:
        // 从 crate::task::current_task() 取当前任务，再取 tid。
        // 提示：task.inner_exclusive_access().res.as_ref().map(|res| res.tid as u64)
        todo!("A4: derive current task id from current_task()")
    }
}
