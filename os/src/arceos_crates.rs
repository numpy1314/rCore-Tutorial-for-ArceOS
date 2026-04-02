//! Adapters that let selected ArceOS crates run inside the rCore kernel.

use core::time::Duration;

struct AxLogIfImpl;

#[crate_interface::impl_interface]
impl axlog::LogIf for AxLogIfImpl {
    fn console_write_str(s: &str) {
        crate::console::print(format_args!("{}", s));
    }

    fn current_time() -> Duration {
        Duration::from_micros(crate::timer::get_time_us() as u64)
    }

    fn current_cpu_id() -> Option<usize> {
        Some(0)
    }

    fn current_task_id() -> Option<u64> {
        crate::task::current_task().and_then(|task| {
            task.inner_exclusive_access()
                .res
                .as_ref()
                .map(|res| res.tid as u64)
        })
    }
}
