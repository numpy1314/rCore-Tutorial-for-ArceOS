//! Student TODO skeleton — Bridge Lab 06: First User ELF With ArceOS Trace
//!
//! **目标**
//! 1. 在进程创建/退出时记录 allocator 内存快照，计算进程净内存消耗。
//! 2. 在事件结构中加入时间戳（get_time_us），在摘要中打印事件间隔。
//! 3. 扩展 fd 统计：区分 stdout / stderr write 次数。
//! 4. 在 print_user_trace_summary 中做跨验证：events 里的 Write 计数 == write_calls。
//! 5. 在用户态程序中增加 stderr 输出，观察内核 fd-breakdown 的变化。
//! 6. 在 ELF 加载前验证 magic bytes，理解为什么内核要做这个检查。
//!
//! **建议工作流**
//! 1. `cd os && make run BRIDGE=user-hello` 观察参考输出。
//! 2. 阅读 `os/src/bridge.rs`（BridgeUserTrace / note_user_write / note_user_exit /
//!    print_user_trace_summary / check_elf_magic）。
//! 3. 阅读 `os/src/syscall/fs.rs`（sys_write 调用 note_user_write 的位置）。
//! 4. 阅读 `bridge-user/src/bin/bridge_hello.rs`（用户程序入口）。
//! 5. 把本文件中的 TODO 补完，再迁回相应的内核文件。

// ====================================================================
// 需要修改的内核结构（在 os/src/bridge.rs 中）
// ====================================================================

/// 扩展后的事件结构体（学生版）。
/// 相比原始版本新增了 timestamp_us 字段。
#[derive(Clone, Copy)]
struct BridgeUserEvent {
    seq: usize,
    kind: BridgeUserEventKind,
    // TODO H1:
    // 新增字段 timestamp_us: u64
    // 取值来源：crate::timer::get_time_us() as u64
    // （在每条事件 push 之前读取）
}

#[derive(Clone, Copy)]
enum BridgeUserEventKind {
    Write { fd: usize, len: usize },
    Exit { code: i32 },
}

/// 扩展后的 trace 结构体（学生版）。
/// 新增字段：write_stdout, write_stderr, mem_at_create, mem_at_exit。
#[derive(Clone)]
struct BridgeUserTrace {
    initproc_pid: Option<usize>,
    write_calls: usize,
    write_bytes: usize,
    // TODO H2:
    // 新增字段：
    //   write_stdout: usize   — fd==1 的 write 次数
    //   write_stderr: usize   — fd==2 的 write 次数
    //   mem_at_create: usize  — 进程创建时的 axalloc used_bytes 快照
    //   mem_at_exit: usize    — 进程退出时的 axalloc used_bytes 快照
    exit_code: Option<i32>,
    events: alloc::vec::Vec<BridgeUserEvent>,
}

// ====================================================================
// 需要修改的内核函数（在 os/src/bridge.rs 中）
// ====================================================================

/// 在 note_process_created 中记录 mem_at_create。
pub fn note_process_created_student(pid: usize) {
    // TODO H3:
    // 在新建 BridgeUserTrace 之后，立即读取
    //   axalloc::global_allocator().used_bytes()
    // 存入 trace.mem_at_create。
    //
    // 打印（新增 mem_at_create= 字段）：
    //   [bridge:user] initproc pid=<N> app=<name> mem_at_create=<N>
    //
    // 思考：为什么要在 IrqSave guard 内部读取快照？
    // YOUR ANSWER:
    // ...
    let _ = pid;
}

/// 在 note_user_write 中区分 fd，并记录时间戳。
pub fn note_user_write_student(pid: usize, fd: usize, len: usize) {
    let _guard = kernel_guard::IrqSave::new();
    let mut trace = BRIDGE_USER_TRACE.exclusive_access();
    if trace.initproc_pid == Some(pid) {
        let seq = trace.events.len();

        // TODO H4:
        // 1. trace.write_calls += 1
        // 2. trace.write_bytes += len
        // 3. 根据 fd 更新 write_stdout 或 write_stderr：
        //      if fd == 1 { trace.write_stdout += 1; }
        //      else if fd == 2 { trace.write_stderr += 1; }
        // 4. 读取时间戳：
        //      let ts = crate::timer::get_time_us() as u64;
        // 5. push 带时间戳的事件：
        //      BridgeUserEvent { seq, kind: Write { fd, len }, timestamp_us: ts }
        //
        // 打印（新增 ts_us= 字段）：
        //   [bridge:user] write pid=... fd=... len=... total_calls=... total_bytes=... ts_us=...

        let _ = seq;
    }
}

/// 在 note_user_exit 中记录 mem_at_exit 并推送带时间戳的 Exit 事件。
pub fn note_user_exit_student(pid: usize, exit_code: i32) {
    let _guard = kernel_guard::IrqSave::new();
    let mut trace = BRIDGE_USER_TRACE.exclusive_access();
    if trace.initproc_pid == Some(pid) {
        let seq = trace.events.len();

        // TODO H5:
        // 1. trace.exit_code = Some(exit_code)
        // 2. 读 axalloc::global_allocator().used_bytes() 存入 trace.mem_at_exit
        // 3. 读时间戳，push Exit 事件（含 timestamp_us）
        //
        // 打印（新增 mem_at_exit= 字段）：
        //   [bridge:user] exit pid=... code=... writes=... bytes=... yields=... mem_at_exit=...

        let _ = seq;
    }
}

/// 打印摘要，包含：fd-breakdown、mem-delta、事件时间戳与间隔、跨验证。
pub fn print_user_trace_summary_student(pid: usize) {
    // TODO H6 (数据提取部分):
    // 从 BRIDGE_USER_TRACE 中提取所有需要的字段（在 IrqSave guard 内）：
    //   write_calls, write_bytes, write_stdout, write_stderr,
    //   exit_code, mem_at_create, mem_at_exit, events
    let (write_calls, write_bytes, write_stdout, write_stderr,
         exit_code, mem_at_create, mem_at_exit, events) = {
        // TODO: implement
        todo!("H6: extract trace fields under IrqSave")
    };

    // TODO H7 (基础摘要):
    // 打印：
    //   [bridge:user] summary pid=... writes=... bytes=... exit=...

    // TODO H8 (fd breakdown):
    // 打印：
    //   [bridge:user] fd-breakdown stdout=... stderr=... other=...
    //   （other = write_calls - write_stdout - write_stderr）

    // TODO H9 (内存增量):
    // 计算 mem_delta = mem_at_exit.wrapping_sub(mem_at_create)
    // 打印：
    //   [bridge:user] mem-delta create=... exit=... delta=...
    //
    // 在注释中回答：
    //   mem_delta 是正数还是负数？为什么进程退出后内存没有完全回到 create 时的水平？
    //   （Hint: process struct、页表等在进程 exit 时才被回收，而回收发生在 wait 之后）
    //
    // YOUR ANSWER:
    // ...

    // TODO H10 (跨验证 Write 事件数):
    // 统计 events 中 BridgeUserEventKind::Write 的个数。
    // 打印：
    //   [bridge:user] event-write-count=... write_calls=...
    // 用 bridge_assert! 验证（不要删掉，check 脚本依赖）：
    //   bridge_assert!(write_event_count == write_calls, "user/write-event-count-matches");
    //
    // 同样验证 Yield 事件数（yield_calls 在 user-hello 中应为 0）：
    //   bridge_assert!(yield_event_count == yield_calls, "user/yield-event-count-matches");

    // TODO H11 (事件日志 + 时间间隔):
    // 遍历 events，对每个事件打印：
    //   [bridge:user] event#N write fd=... len=... ts=... dt=Some(...)
    //   [bridge:user] event#N exit code=... ts=... dt=Some(...)
    //   （dt = 与上一条事件的时间差，第一条为 None）
    //
    // 在注释中回答：
    //   Write 事件之间的 dt 稳定吗？exit 事件的 dt 比 write 事件的 dt 大多少？
    //
    // YOUR ANSWER:
    // ...

    let _ = (write_calls, write_bytes, write_stdout, write_stderr,
             exit_code, mem_at_create, mem_at_exit, events);
}

// ====================================================================
// 需要修改的用户态程序（bridge-user/src/bin/bridge_hello.rs）
// ====================================================================

/// 学生版用户程序入口。
///
/// 要求：
/// 1. 保留原有的 `println!("[bridge-user] hello from rcore bridge app")` 输出。
/// 2. 新增一行写向 stderr（fd=2）的输出：
///      runtime::write(2, b"[bridge-user] hello on stderr\n");
///    （直接调用底层 write syscall，不经过 println! 宏）
/// 3. 再新增一行普通 println! 输出（任意内容）。
/// 4. 观察内核侧的 fd-breakdown 变化：
///    - stdout 次数应增加 1（step 3）
///    - stderr 次数应增加 1（step 2）
pub fn hello_main_student() -> i32 {
    println!("[bridge-user] hello from rcore bridge app");

    // TODO H12 (stderr 输出):
    // runtime::write(2, b"[bridge-user] hello on stderr\n");
    // 注意：write 返回 isize，需要用 let _ = ... 丢弃返回值。

    // TODO H13 (额外 stdout 输出):
    // println!("[bridge-user] extra stdout line");

    // TODO H14 (ELF magic 检查，内核侧，非用户态):
    // 回到 os/src/bridge.rs 的 run_loader_demo 或 note_process_created，
    // 调用 check_elf_magic(elf_data)，断言 magic 正确后再继续加载。
    //
    // 在注释中回答：
    //   如果 ELF magic 检查不通过，最安全的处理方式是 panic 还是返回错误？
    //   在真实内核里，这个检查通常在哪个系统调用入口执行？
    //
    // YOUR ANSWER:
    // ...

    0
}
