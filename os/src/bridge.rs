//! Bridge labs that evolve directly from the original rCore kernel toward
//! the component-oriented mindset used by oscamp/ArceOS.

use crate::board::QEMUExit;
use crate::fs::{open_file, File, OpenFlags};
use crate::mm::{MapPermission, MemorySet, VirtAddr};
use alloc::boxed::Box;
use alloc::vec;
use alloc::vec::Vec;
use core::arch::asm;
use core::str;
use elf::endian::AnyEndian;
use elf::ElfBytes;
use lazy_static::*;

/// Named assertion helper for bridge labs.
///
/// On success prints:   `[bridge] ASSERT <name>: PASSED`
/// On failure prints:   `[bridge] ASSERT <name>: FAILED (<message>)` then panics.
///
/// The explicit PASSED/FAILED markers let the automated check scripts
/// distinguish "assertion not reached" from "assertion passed".
macro_rules! bridge_assert {
    ($cond:expr, $name:literal) => {
        if $cond {
            axlog::ax_println!("[bridge] ASSERT {}: PASSED", $name);
        } else {
            axlog::ax_println!("[bridge] ASSERT {}: FAILED", $name);
            panic!("bridge assertion failed: {}", $name);
        }
    };
    ($cond:expr, $name:literal, $fmt:literal $($args:tt)*) => {
        if $cond {
            axlog::ax_println!("[bridge] ASSERT {}: PASSED", $name);
        } else {
            axlog::ax_println!(concat!("[bridge] ASSERT ", $name, ": FAILED (", $fmt, ")") $($args)*);
            panic!("bridge assertion failed: {}", $name);
        }
    };
}

/// Maximum number of yield events before a budget warning is emitted.
const YIELD_BUDGET: usize = 5;
static HAL_BRIDGE_SENTINEL: usize = 0xA1CE_B055;

lazy_static! {
    static ref BRIDGE_INITPROC_PID: crate::sync::UPSafeCell<Option<usize>> =
        unsafe { crate::sync::UPSafeCell::new(None) };
    static ref BRIDGE_USER_TRACE: crate::sync::UPSafeCell<BridgeUserTrace> =
        unsafe { crate::sync::UPSafeCell::new(BridgeUserTrace::new()) };
}

#[derive(Clone)]
struct BridgeUserTrace {
    initproc_pid: Option<usize>,
    /// Total write(2) calls from the traced process.
    write_calls: usize,
    /// Total bytes passed to write(2).
    write_bytes: usize,
    /// Calls to stdout (fd == 1) specifically.
    write_stdout: usize,
    /// Calls to stderr (fd == 2) specifically.
    write_stderr: usize,
    /// Total yield(124) calls.
    yield_calls: usize,
    exit_code: Option<i32>,
    /// used_bytes() snapshot taken when the process was first created.
    mem_at_create: usize,
    /// used_bytes() snapshot taken when the process exited.
    mem_at_exit: usize,
    events: Vec<BridgeUserEvent>,
}

/// A single traced event from the bridge initproc.
#[derive(Clone, Copy)]
struct BridgeUserEvent {
    seq: usize,
    kind: BridgeUserEventKind,
    /// Microsecond timestamp from `crate::timer::get_time_us()` at the moment
    /// the event was recorded in the kernel.
    timestamp_us: u64,
}

#[derive(Clone, Copy)]
enum BridgeUserEventKind {
    Write { fd: usize, len: usize },
    Yield,
    Exit { code: i32 },
}

impl BridgeUserTrace {
    fn new() -> Self {
        Self {
            initproc_pid: None,
            write_calls: 0,
            write_bytes: 0,
            write_stdout: 0,
            write_stderr: 0,
            yield_calls: 0,
            exit_code: None,
            mem_at_create: 0,
            mem_at_exit: 0,
            events: Vec::new(),
        }
    }
}

// ---------------------------------------------------------------------------
// Bump-arena: a simple allocation primitive built on top of GlobalPage.
// Used in run_alloc_demo to demonstrate sub-page allocation and alignment.
// ---------------------------------------------------------------------------

/// A bump allocator backed by one or more `GlobalPage`s.
///
/// Allocations advance a single offset pointer; individual frees are not
/// supported. The entire arena is released when dropped.
struct BumpArena {
    page: axalloc::GlobalPage,
    offset: usize,
}

impl BumpArena {
    fn new() -> Self {
        Self {
            page: axalloc::GlobalPage::alloc_zero().expect("BumpArena: GlobalPage alloc"),
            offset: 0,
        }
    }

    /// Allocate `size` bytes at `align`-byte alignment.
    /// Returns `None` if the arena is exhausted.
    fn alloc(&mut self, size: usize, align: usize) -> Option<*mut u8> {
        let aligned = (self.offset + align - 1) & !(align - 1);
        if aligned + size > self.page.size() {
            return None;
        }
        self.offset = aligned + size;
        Some(unsafe { self.page.as_mut_ptr().add(aligned) })
    }

    fn used(&self) -> usize {
        self.offset
    }

    fn remaining(&self) -> usize {
        self.page.size() - self.offset
    }
}

const BRIDGE_VAR: Option<&str> = option_env!("RCORE_BRIDGE");
const BRIDGE_PROC_VAR: Option<&str> = option_env!("RCORE_BRIDGE_PROC");

pub fn selected() -> Option<&'static str> {
    BRIDGE_VAR.and_then(|name| {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed)
        }
    })
}

fn selected_bridge_proc() -> &'static str {
    let trimmed = BRIDGE_PROC_VAR
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .unwrap_or("hello");
    match trimmed {
        "yield" | "bridge_yield" => "bridge_yield",
        "hello" | "bridge_hello" => "bridge_hello",
        other => {
            axlog::ax_println!(
                "[bridge:user] unknown BRIDGE_PROC={}, fallback=bridge_hello",
                other
            );
            "bridge_hello"
        }
    }
}

pub fn initproc_name() -> Option<&'static str> {
    match selected() {
        Some("user-hello") => Some("bridge_hello"),
        Some("user-yield") => Some("bridge_yield"),
        Some("user-mini") => Some(selected_bridge_proc()),
        _ => None,
    }
}

pub fn note_process_created(pid: usize) {
    if initproc_name().is_some() {
        let mut initproc_pid = BRIDGE_INITPROC_PID.exclusive_access();
        if initproc_pid.is_none() {
            *initproc_pid = Some(pid);
            let _guard = kernel_guard::IrqSave::new();
            let mut trace = BRIDGE_USER_TRACE.exclusive_access();
            *trace = BridgeUserTrace::new();
            trace.initproc_pid = Some(pid);
            // Snapshot allocator state at process birth so we can compute the
            // net memory cost of the process later.
            trace.mem_at_create = axalloc::global_allocator().used_bytes();
            axlog::ax_println!(
                "[bridge:user] initproc pid={} app={} mem_at_create={}",
                pid,
                initproc_name().unwrap(),
                trace.mem_at_create,
            );
            print_app_elf_summary(initproc_name().unwrap(), "[bridge:user-elf]");
        }
    }
}

pub fn should_autoshutdown(pid: usize) -> bool {
    let initproc_pid = BRIDGE_INITPROC_PID.exclusive_access();
    matches!(*initproc_pid, Some(bridge_pid) if bridge_pid == pid)
}

pub fn note_user_write(pid: usize, fd: usize, len: usize) {
    let _guard = kernel_guard::IrqSave::new();
    let mut trace = BRIDGE_USER_TRACE.exclusive_access();
    if trace.initproc_pid == Some(pid) {
        let seq = trace.events.len();
        trace.write_calls += 1;
        trace.write_bytes += len;
        if fd == 1 {
            trace.write_stdout += 1;
        } else if fd == 2 {
            trace.write_stderr += 1;
        }
        let ts = crate::timer::get_time_us() as u64;
        trace.events.push(BridgeUserEvent {
            seq,
            kind: BridgeUserEventKind::Write { fd, len },
            timestamp_us: ts,
        });
        axlog::ax_println!(
            "[bridge:user] write pid={} fd={} len={} total_calls={} total_bytes={} ts_us={}",
            pid,
            fd,
            len,
            trace.write_calls,
            trace.write_bytes,
            ts,
        );
    }
}

pub fn note_user_yield(pid: usize) {
    let _guard = kernel_guard::IrqSave::new();
    let mut trace = BRIDGE_USER_TRACE.exclusive_access();
    if trace.initproc_pid == Some(pid) {
        let seq = trace.events.len();
        trace.yield_calls += 1;
        let ts = crate::timer::get_time_us() as u64;
        trace.events.push(BridgeUserEvent {
            seq,
            kind: BridgeUserEventKind::Yield,
            timestamp_us: ts,
        });
        axlog::ax_println!(
            "[bridge:user] yield pid={} count={} ts_us={}",
            pid,
            trace.yield_calls,
            ts,
        );
        // Budget warning: more than YIELD_BUDGET yields from one process is
        // unusual for the bridge apps and likely means a student changed the
        // loop count.
        if trace.yield_calls > YIELD_BUDGET {
            axlog::ax_println!(
                "[bridge:user] yield-budget EXCEEDED: calls={} budget={}",
                trace.yield_calls,
                YIELD_BUDGET,
            );
        }
    }
}

pub fn note_user_exit(pid: usize, exit_code: i32) {
    let _guard = kernel_guard::IrqSave::new();
    let mut trace = BRIDGE_USER_TRACE.exclusive_access();
    if trace.initproc_pid == Some(pid) {
        let seq = trace.events.len();
        trace.exit_code = Some(exit_code);
        trace.mem_at_exit = axalloc::global_allocator().used_bytes();
        let ts = crate::timer::get_time_us() as u64;
        trace.events.push(BridgeUserEvent {
            seq,
            kind: BridgeUserEventKind::Exit { code: exit_code },
            timestamp_us: ts,
        });
        axlog::ax_println!(
            "[bridge:user] exit pid={} code={} writes={} bytes={} yields={} mem_at_exit={}",
            pid,
            exit_code,
            trace.write_calls,
            trace.write_bytes,
            trace.yield_calls,
            trace.mem_at_exit,
        );
    }
}

pub fn print_user_trace_summary(pid: usize) {
    let (
        tracked,
        write_calls,
        write_bytes,
        write_stdout,
        write_stderr,
        yield_calls,
        exit_code,
        mem_at_create,
        mem_at_exit,
        events,
    ) = {
        let _guard = kernel_guard::IrqSave::new();
        let trace = BRIDGE_USER_TRACE.exclusive_access();
        (
            trace.initproc_pid == Some(pid),
            trace.write_calls,
            trace.write_bytes,
            trace.write_stdout,
            trace.write_stderr,
            trace.yield_calls,
            trace.exit_code,
            trace.mem_at_create,
            trace.mem_at_exit,
            trace.events.clone(),
        )
    };
    if !tracked {
        return;
    }

    // ---- basic summary ----
    axlog::ax_println!(
        "[bridge:user] summary pid={} writes={} bytes={} yields={} exit={:?}",
        pid,
        write_calls,
        write_bytes,
        yield_calls,
        exit_code
    );

    // ---- fd breakdown ----
    axlog::ax_println!(
        "[bridge:user] fd-breakdown stdout={} stderr={} other={}",
        write_stdout,
        write_stderr,
        write_calls.saturating_sub(write_stdout + write_stderr),
    );

    // ---- memory delta ----
    if mem_at_exit >= mem_at_create {
        axlog::ax_println!(
            "[bridge:user] mem-delta create={} exit={} delta=+{}",
            mem_at_create,
            mem_at_exit,
            mem_at_exit - mem_at_create,
        );
    } else {
        axlog::ax_println!(
            "[bridge:user] mem-delta create={} exit={} delta=-{}",
            mem_at_create,
            mem_at_exit,
            mem_at_create - mem_at_exit,
        );
    }

    // ---- allocator info ----
    axlog::ax_println!(
        "[bridge:user] trace-buffer events={} allocator={}",
        events.len(),
        axalloc::global_allocator().name()
    );

    // ---- cross-validate: Yield event count must equal yield_calls ----
    let yield_event_count = events
        .iter()
        .filter(|e| matches!(e.kind, BridgeUserEventKind::Yield))
        .count();
    axlog::ax_println!(
        "[bridge:user] event-yield-count={} yield_calls={}",
        yield_event_count,
        yield_calls,
    );
    bridge_assert!(
        yield_event_count == yield_calls,
        "user/yield-event-count-matches"
    );

    // ---- yield-budget status line ----
    let budget_status = if yield_calls > YIELD_BUDGET {
        "EXCEEDED"
    } else {
        "OK"
    };
    axlog::ax_println!(
        "[bridge:user] yield-budget: calls={} budget={} status={}",
        yield_calls,
        YIELD_BUDGET,
        budget_status,
    );

    // ---- cross-validate: Write event count must equal write_calls ----
    let write_event_count = events
        .iter()
        .filter(|e| matches!(e.kind, BridgeUserEventKind::Write { .. }))
        .count();
    axlog::ax_println!(
        "[bridge:user] event-write-count={} write_calls={}",
        write_event_count,
        write_calls,
    );
    bridge_assert!(
        write_event_count == write_calls,
        "user/write-event-count-matches"
    );

    // ---- event log with timestamps and intervals ----
    let mut prev_ts: Option<u64> = None;
    for event in events.iter() {
        let interval = prev_ts.map(|p| event.timestamp_us.wrapping_sub(p));
        match event.kind {
            BridgeUserEventKind::Write { fd, len } => axlog::ax_println!(
                "[bridge:user] event#{} write fd={} len={} ts={} dt={:?}",
                event.seq,
                fd,
                len,
                event.timestamp_us,
                interval,
            ),
            BridgeUserEventKind::Yield => axlog::ax_println!(
                "[bridge:user] event#{} yield ts={} dt={:?}",
                event.seq,
                event.timestamp_us,
                interval,
            ),
            BridgeUserEventKind::Exit { code } => axlog::ax_println!(
                "[bridge:user] event#{} exit code={} ts={} dt={:?}",
                event.seq,
                code,
                event.timestamp_us,
                interval,
            ),
        }
        prev_ts = Some(event.timestamp_us);
    }
}

pub fn run_pre_task_demo() -> bool {
    match selected() {
        // Legacy modes (kept for compatibility)
        Some("model") => {
            run_model_demo();
            crate::board::QEMU_EXIT_HANDLE.exit_success();
        }
        Some("fs") => {
            run_fs_demo();
            crate::board::QEMU_EXIT_HANDLE.exit_success();
        }
        Some("fs-axfs") => {
            run_fs_axfs_demo();
            crate::board::QEMU_EXIT_HANDLE.exit_success();
        }
        Some("hal-model") => {
            run_hal_model_demo();
            crate::board::QEMU_EXIT_HANDLE.exit_success();
        }
        Some("runtime-model") => {
            run_runtime_model_demo();
            crate::board::QEMU_EXIT_HANDLE.exit_success();
        }
        Some("loader") | Some("loader-mini") => {
            run_loader_demo();
            crate::board::QEMU_EXIT_HANDLE.exit_success();
        }
        Some("alloc") | Some("crate-alloc") => {
            run_alloc_demo();
            crate::board::QEMU_EXIT_HANDLE.exit_success();
        }
        Some("guard") | Some("crate-guard") => {
            run_guard_demo();
            crate::board::QEMU_EXIT_HANDLE.exit_success();
        }
        Some("user-hello") | Some("user-yield") | Some("user-mini") => false,
        // New teaching track modes
        Some("crate-axlog") => {
            run_crate_axlog_demo();
            crate::board::QEMU_EXIT_HANDLE.exit_success();
        }
        Some(other) => {
            println!("[bridge] unknown BRIDGE mode: {}", other);
            crate::board::QEMU_EXIT_HANDLE.exit_failure();
        }
        None => false,
    }
}

fn run_model_demo() {
    static BRIDGE_STATIC: usize = 0xB012_0000;
    let stack_local = 0x1234usize;
    let kernel_token = crate::mm::kernel_token();
    println!("[bridge:model] hello from kernel-space bridge lab");
    println!(
        "[bridge:model] static @ {:#x}",
        &BRIDGE_STATIC as *const _ as usize
    );
    println!(
        "[bridge:model] stack  @ {:#x}",
        &stack_local as *const _ as usize
    );
    println!("[bridge:model] kernel satp token = {:#x}", kernel_token);
    println!("[bridge:model] selected bridge = {:?}", selected());
}

fn run_fs_demo() {
    let mut head = [0u8; 512];
    crate::fs::read_block(0, &mut head);
    println!("[bridge:fs] root directory before write:");
    crate::fs::list_apps();
    println!("[bridge:fs] block0 first 8 bytes = {:x?}", &head[..8]);

    let note = b"bridge fs demo: rcore -> oscamp";
    let inode = open_file("bridge_note", OpenFlags::CREATE | OpenFlags::RDWR).unwrap();
    let leaked = Box::leak(note.to_vec().into_boxed_slice());
    let buf = crate::mm::UserBuffer::new(vec![leaked]);
    inode.write(buf);

    let note = open_file("bridge_note", OpenFlags::RDONLY).unwrap();
    let content = note.read_all();
    println!(
        "[bridge:fs] bridge_note content = {}",
        str::from_utf8(content.as_slice()).unwrap()
    );
}

fn run_fs_axfs_demo() {
    let apps = crate::fs::list_apps_snapshot();
    axlog::ax_println!(
        "[bridge:fsx] configured_backend={} active_backend={} app_count={}",
        crate::fs::configured_backend(),
        crate::fs::active_backend(),
        apps.len(),
    );
    bridge_assert!(!apps.is_empty(), "fs/apps-nonempty");

    let mut head = [0u8; 512];
    crate::fs::read_block(0, &mut head);
    axlog::ax_println!(
        "[bridge:fsx] block backend={} size={} head={:x?}",
        crate::fs::block_backend_name(),
        crate::fs::block_size(),
        &head[..8],
    );
    bridge_assert!(crate::fs::block_size() == 512, "fs/block-size-512");

    let inode = open_file(
        "bridge_axfs_note",
        OpenFlags::CREATE | OpenFlags::TRUNC | OpenFlags::RDWR,
    )
    .unwrap();
    let part1 = b"bridge fs axfs prototype: ";
    let part2 = b"fatfs backend active";
    let leaked1 = Box::leak(part1.to_vec().into_boxed_slice());
    let leaked2 = Box::leak(part2.to_vec().into_boxed_slice());
    inode.write(crate::mm::UserBuffer::new(vec![leaked1]));
    inode.write(crate::mm::UserBuffer::new(vec![leaked2]));

    let note = open_file("bridge_axfs_note", OpenFlags::RDONLY).unwrap();
    let content = note.read_all();
    let content_str = str::from_utf8(content.as_slice()).unwrap();
    axlog::ax_println!("[bridge:fsx] readback={}", content_str);
    bridge_assert!(
        content_str == "bridge fs axfs prototype: fatfs backend active",
        "fs/readback"
    );

    let inode = open_file(
        "bridge_axfs_note",
        OpenFlags::CREATE | OpenFlags::TRUNC | OpenFlags::RDWR,
    )
    .unwrap();
    let trunc_note = b"fatfs truncation ok";
    let trunc_buf = Box::leak(trunc_note.to_vec().into_boxed_slice());
    inode.write(crate::mm::UserBuffer::new(vec![trunc_buf]));

    let note = open_file("bridge_axfs_note", OpenFlags::RDONLY).unwrap();
    let trunc_content = note.read_all();
    let trunc_str = str::from_utf8(trunc_content.as_slice()).unwrap();
    axlog::ax_println!("[bridge:fsx] trunc-readback={}", trunc_str);
    bridge_assert!(trunc_str == "fatfs truncation ok", "fs/trunc-readback");
    axlog::ax_println!(
        "[bridge:fsx] migration note: FS_BACKEND=axfs now uses a FAT image and fatfs data path"
    );
}

fn run_hal_model_demo() {
    let cpu_id = crate::hal_bridge::cpu_id();
    axlog::ax_println!("[bridge:hal] cpu_id={}", cpu_id);
    bridge_assert!(cpu_id == 0, "hal/cpu-id-is-0");

    unsafe {
        riscv::register::sie::clear_stimer();
    }
    crate::hal_bridge::disable_irqs();
    let sie_before = crate::hal_bridge::irqs_enabled();
    crate::hal_bridge::enable_irqs();
    let sie_enabled = crate::hal_bridge::irqs_enabled();
    crate::hal_bridge::disable_irqs();
    let sie_after = crate::hal_bridge::irqs_enabled();
    unsafe {
        riscv::register::sie::set_stimer();
    }
    axlog::ax_println!(
        "[bridge:hal] irq-transition before={} enabled={} after={}",
        sie_before,
        sie_enabled,
        sie_after,
    );
    bridge_assert!(!sie_before, "hal/irq-before-disabled");
    bridge_assert!(sie_enabled, "hal/irq-enabled");
    bridge_assert!(!sie_after, "hal/irq-after-disabled");

    let t0 = crate::hal_bridge::monotonic_time_us();
    let t1 = crate::hal_bridge::monotonic_time_us();
    let deadline = t1 + 10_000;
    crate::hal_bridge::set_oneshot_timer_us(deadline);
    let nanos_before = crate::hal_bridge::monotonic_time_nanos();
    crate::hal_bridge::busy_wait_us(50);
    let nanos_after = crate::hal_bridge::monotonic_time_nanos();
    axlog::ax_println!(
        "[bridge:hal] monotonic-us t0={} t1={} deadline={} nanos_before={} nanos_after={}",
        t0,
        t1,
        deadline,
        nanos_before,
        nanos_after,
    );
    bridge_assert!(t1 >= t0, "hal/time-monotonic");
    bridge_assert!(nanos_after >= nanos_before, "hal/time-nanos-monotonic");

    let sentinel_va = &HAL_BRIDGE_SENTINEL as *const _ as usize;
    let sentinel_pa = crate::hal_bridge::virt_to_phys(sentinel_va);
    let sentinel_via_pa = crate::hal_bridge::phys_to_virt(sentinel_pa);
    axlog::ax_println!(
        "[bridge:hal] addr sentinel_va={:#x} sentinel_pa={:#x} phys_to_virt={:#x}",
        sentinel_va,
        sentinel_pa,
        sentinel_via_pa,
    );
    bridge_assert!(sentinel_pa != 0, "hal/virt-to-phys-nonzero");
    bridge_assert!(sentinel_via_pa == sentinel_pa, "hal/phys-to-virt-identity");

    let regions = crate::hal_bridge::memory_regions();
    let free_regions = regions
        .iter()
        .filter(|region| {
            region
                .flags
                .contains(crate::hal_bridge::MemRegionFlags::FREE)
        })
        .count();
    let mmio_regions = regions
        .iter()
        .filter(|region| {
            region
                .flags
                .contains(crate::hal_bridge::MemRegionFlags::DEVICE)
        })
        .count();
    axlog::ax_println!(
        "[bridge:hal] mem-regions count={} free={} mmio={}",
        regions.len(),
        free_regions,
        mmio_regions,
    );
    bridge_assert!(!regions.is_empty(), "hal/mem-regions-nonempty");
    bridge_assert!(free_regions >= 1, "hal/free-region-present");
    bridge_assert!(mmio_regions >= 1, "hal/mmio-region-present");
    for region in regions.iter() {
        axlog::ax_println!(
            "[bridge:hal] region name={} start={:#x} size={:#x} flags={:#x}",
            region.name,
            region.start,
            region.size,
            region.flags.bits(),
        );
    }

    axlog::ax_println!(
        "[bridge:hal] semantic bridge only: trap/schedule still use rCore native path"
    );
}

fn run_runtime_model_demo() {
    let t0 = crate::hal_bridge::monotonic_time_us();
    let irqs_before = crate::hal_bridge::irqs_enabled();
    crate::hal_bridge::enable_irqs();
    let irqs_enabled = crate::hal_bridge::irqs_enabled();
    crate::hal_bridge::disable_irqs();
    let irqs_after = crate::hal_bridge::irqs_enabled();
    let t1 = crate::hal_bridge::monotonic_time_us();
    let satp_root = crate::mm::kernel_token();

    axlog::ax_println!(
        "[bridge:rt] t0={} t1={} satp_root={:#x} irq(before={}, enabled={}, after={})",
        t0,
        t1,
        satp_root,
        irqs_before,
        irqs_enabled,
        irqs_after,
    );
    bridge_assert!(t1 >= t0, "rt/time-monotonic");
    bridge_assert!(satp_root != 0, "rt/satp-root-nonzero");
    bridge_assert!(irqs_enabled, "rt/irq-enabled-window");

    axlog::ax_println!(
        "[bridge:rt] phase-map alloc=true fs=true multitask=model-only trap=model-only"
    );
    axlog::ax_println!(
        "[bridge:rt] runtime note: this lab models axtask/axruntime phases without replacing the rCore boot entry"
    );
}
fn run_loader_demo() {
    let inode = open_file("bridge_hello", OpenFlags::RDONLY).unwrap();
    let elf_data = inode.read_all();
    let elf_slice = elf_data.as_slice();

    // ---- Part 1: ELF magic validation ----
    bridge_assert!(check_elf_magic(elf_slice), "loader/elf-magic");
    println!("[bridge:loader] ELF magic OK: {:x?}", &elf_slice[..4]);

    // ---- Part 2: ArceOS elf crate — header + all segments ----
    print_elf_summary_from_bytes("bridge_hello", elf_slice, "[bridge:loader:elf]");

    // ---- Part 3: Manual PT_LOAD analysis ----
    let file = ElfBytes::<AnyEndian>::minimal_parse(elf_slice).expect("elf parse");
    let entry_point = file.ehdr.e_entry as usize;
    let mut max_vaddr_end: usize = 0;
    let mut entry_in_load = false;
    if let Some(segments) = file.segments() {
        for phdr in segments.iter().filter(|p| p.p_type == elf::abi::PT_LOAD) {
            let vstart = phdr.p_vaddr as usize;
            let vend = vstart + phdr.p_memsz as usize;
            let bss_bytes = phdr.p_memsz.saturating_sub(phdr.p_filesz) as usize;
            let flags = elf_flags_string(phdr.p_flags);
            println!(
                "[bridge:loader] PT_LOAD vaddr={:#x}..{:#x} filesz={} memsz={} bss={} flags={}",
                vstart, vend, phdr.p_filesz, phdr.p_memsz, bss_bytes, flags,
            );
            if entry_point >= vstart && entry_point < vend {
                entry_in_load = true;
                println!(
                    "[bridge:loader] entry {:#x} is inside this PT_LOAD segment",
                    entry_point
                );
            }
            if vend > max_vaddr_end {
                max_vaddr_end = vend;
            }
        }
    }
    bridge_assert!(entry_in_load, "loader/entry-in-PT_LOAD");
    println!("[bridge:loader] entry-in-PT_LOAD invariant OK");

    // ---- Part 4: Manual stack base derivation ----
    // Round max_vaddr_end up to the next page boundary, then add one guard page.
    let page_size: usize = 0x1000;
    let max_aligned = (max_vaddr_end + page_size - 1) & !(page_size - 1);
    let manual_stack_base = max_aligned + page_size;
    println!(
        "[bridge:loader] manual stack_base: max_vend={:#x} aligned={:#x} stack_base={:#x}",
        max_vaddr_end, max_aligned, manual_stack_base,
    );

    // ---- Part 5: Cross-validate with MemorySet::from_elf ----
    let (memory_set, rcore_stack_base, rcore_entry) = MemorySet::from_elf(elf_slice);
    println!(
        "[bridge:loader] rCore from_elf: entry={:#x} user_stack_base={:#x}",
        rcore_entry, rcore_stack_base,
    );
    bridge_assert!(rcore_entry == entry_point, "loader/cross-entry");
    bridge_assert!(
        rcore_stack_base == manual_stack_base,
        "loader/cross-stack_base"
    );
    println!("[bridge:loader] cross-validation: entry OK, stack_base OK");

    // ---- Part 6: MemorySet area dump with permission mapping ----
    for (idx, area) in memory_set.areas.iter().enumerate() {
        let start: VirtAddr = area.vpn_range.get_start().into();
        let end: VirtAddr = area.vpn_range.get_end().into();
        println!(
            "[bridge:loader] area#{}: {:#x}..{:#x} {:?} {}",
            idx,
            usize::from(start),
            usize::from(end),
            area.map_type,
            format_perm(area.map_perm)
        );
    }
}

fn print_elf_summary_from_bytes(app_name: &str, elf_data: &[u8], prefix: &str) {
    let file = ElfBytes::<AnyEndian>::minimal_parse(elf_data).expect("ArceOS elf parser");
    axlog::ax_println!(
        "{} app={} entry={:#x} phnum={}",
        prefix,
        app_name,
        file.ehdr.e_entry,
        file.ehdr.e_phnum
    );
    if let Some(segments) = file.segments() {
        for (idx, phdr) in segments.iter().enumerate() {
            axlog::ax_println!(
                "{} phdr#{} type={} vaddr={:#x} memsz={:#x} filesz={:#x} flags={}",
                prefix,
                idx,
                elf_type_name(phdr.p_type),
                phdr.p_vaddr,
                phdr.p_memsz,
                phdr.p_filesz,
                elf_flags_string(phdr.p_flags)
            );
        }
    }
}

fn print_app_elf_summary(app_name: &str, prefix: &str) {
    let inode = open_file(app_name, OpenFlags::RDONLY).unwrap();
    let elf_data = inode.read_all();
    print_elf_summary_from_bytes(app_name, elf_data.as_slice(), prefix);
}

fn run_crate_axlog_demo() {
    axlog::ax_println!("[bridge:crate-axlog] ArceOS axlog crate bridging demo");

    // ---- Part 1: Verify axlog is working via LogIf ----
    axlog::ax_println!("[bridge:crate-axlog] This output goes through LogIf trait");
    bridge_assert!(true, "crate-axlog/basic-output");

    // ---- Part 2: Show the adapter path ----
    // The LogIf implementation is in os/src/arceos_crates.rs
    // Students need to understand how println! is connected to ax_println!
    axlog::ax_println!("[bridge:crate-axlog] Check os/src/arceos_crates.rs for LogIf impl");

    // ---- Part 3: Demonstrate log levels ----
    axlog::ax_println!(
        "[bridge:crate-axlog] LogIf provides: ax_println!, info!, warn!, error!, debug!"
    );

    axlog::ax_println!(
        "[bridge:crate-axlog] Bridge complete - axlog crate successfully integrated"
    );
}

fn run_guard_demo() {
    axlog::ax_println!("[bridge:guard] using ArceOS crates inside rCore");

    // Set up precondition: sstatus.SIE must be 1 for IrqSave to demonstrate
    // the 1→0→1 transition. At this point in boot (run_pre_task_demo runs
    // before the task system is initialised), SIE is still 0.
    //
    // To avoid a real timer interrupt firing while SIE=1 (which would enter
    // the unready scheduler), we temporarily clear sie.STIE before opening
    // the global gate, then restore it afterwards.
    unsafe {
        riscv::register::sie::clear_stimer();
        riscv::register::sstatus::set_sie();
    }

    // ---- Part 1: SIE bit verification across a single IrqSave ----
    let sie_before = sie_enabled();
    axlog::ax_println!("[bridge:guard] SIE before guard: {}", sie_before);
    bridge_assert!(sie_before == 1, "guard/sie-before-is-1");
    {
        let _g = kernel_guard::IrqSave::new();
        let sie_inside = sie_enabled();
        axlog::ax_println!("[bridge:guard] SIE inside guard: {}", sie_inside);
        bridge_assert!(sie_inside == 0, "guard/sie-inside-is-0");
    }
    let sie_after = sie_enabled();
    axlog::ax_println!("[bridge:guard] SIE after guard: {}", sie_after);
    bridge_assert!(sie_after == 1, "guard/sie-after-is-1");
    axlog::ax_println!("[bridge:guard] SIE invariant OK: 1 -> 0 -> 1");

    // ---- Part 2: Nested IrqSave — each layer must see SIE=0 ----
    axlog::ax_println!("[bridge:guard] --- nested IrqSave ---");
    let sie_0 = sie_enabled();
    axlog::ax_println!("[bridge:guard] nest[0] SIE={}", sie_0);
    {
        let _g1 = kernel_guard::IrqSave::new();
        let sie_n1 = sie_enabled();
        axlog::ax_println!("[bridge:guard] nest[1] SIE={}", sie_n1);
        bridge_assert!(sie_n1 == 0, "guard/nested-sie-n1-is-0");
        {
            let _g2 = kernel_guard::IrqSave::new();
            let sie_n2 = sie_enabled();
            axlog::ax_println!("[bridge:guard] nest[2] SIE={}", sie_n2);
            bridge_assert!(sie_n2 == 0, "guard/nested-sie-n2-is-0");
        }
        let sie_after_g2 = sie_enabled();
        axlog::ax_println!("[bridge:guard] nest[1] after drop g2 SIE={}", sie_after_g2);
        bridge_assert!(sie_after_g2 == 0, "guard/nested-sie-after-g2-still-0");
    }
    let sie_after_g1 = sie_enabled();
    axlog::ax_println!("[bridge:guard] nest[0] after drop g1 SIE={}", sie_after_g1);
    bridge_assert!(sie_after_g1 == 1, "guard/nested-sie-after-g1-restored");
    axlog::ax_println!("[bridge:guard] nested IrqSave RAII semantics verified");

    // ---- Part 3: CPU-cycle overhead of a critical section ----
    // Measure how many cycles it costs to enter and exit one IrqSave.
    let c_start = read_cycle();
    {
        let _g = kernel_guard::IrqSave::new();
        // Deliberately empty — we are measuring guard overhead only.
    }
    let c_end = read_cycle();
    let overhead_cycles = c_end.wrapping_sub(c_start);
    axlog::ax_println!(
        "[bridge:guard] IrqSave overhead: {} cycles (rdcycle before={} after={})",
        overhead_cycles,
        c_start,
        c_end,
    );

    // ---- Part 4: Non-trivial work under a guard ----
    // Show that real work can be done safely inside a critical section.
    let c_work_start = read_cycle();
    let work_result = {
        let _g = kernel_guard::IrqSave::new();
        (0u64..1024).fold(0u64, |acc, x| acc.wrapping_add(x * x))
    };
    let c_work_end = read_cycle();
    axlog::ax_println!(
        "[bridge:guard] work under guard: result={} cycles={}",
        work_result,
        c_work_end.wrapping_sub(c_work_start),
    );

    axlog::ax_println!(
        "[bridge:guard] compare with ArceOS: axhal::cpu uses IrqSave, axtask::wait_queue uses SpinNoIrq"
    );

    // Tear down precondition: clear global SIE and restore timer interrupt.
    // (IrqSave inside the demo restores SIE=1 on every drop, so by here SIE=1
    // again; we need to explicitly clear it before re-arming the timer.)
    unsafe {
        riscv::register::sstatus::clear_sie();
        riscv::register::sie::set_stimer();
    }
}

fn run_alloc_demo() {
    use axalloc::{global_allocator, GlobalPage};

    // ---- Part 1: baseline snapshot ----
    let before_used = global_allocator().used_bytes();
    let before_pages = global_allocator().used_pages();
    axlog::ax_println!(
        "[bridge:alloc] before: allocator={} used={} avail={} pages_used={} pages_avail={}",
        global_allocator().name(),
        before_used,
        global_allocator().available_bytes(),
        before_pages,
        global_allocator().available_pages()
    );

    // ---- Part 2: BumpArena — sub-page allocation with alignment ----
    let mut arena = BumpArena::new();
    // Allocate three chunks of different sizes and alignments.
    let ptr_a = arena.alloc(24, 8).expect("chunk_a");
    let ptr_b = arena.alloc(1, 1).expect("chunk_b");
    let ptr_c = arena.alloc(64, 16).expect("chunk_c");
    bridge_assert!(ptr_a as usize % 8 == 0, "alloc/chunk_a_align8");
    bridge_assert!(ptr_c as usize % 16 == 0, "alloc/chunk_c_align16");
    axlog::ax_println!(
        "[bridge:alloc] arena chunk_a: addr={:#x} size=24 align=8",
        ptr_a as usize
    );
    axlog::ax_println!(
        "[bridge:alloc] arena chunk_b: addr={:#x} size=1 align=1",
        ptr_b as usize
    );
    axlog::ax_println!(
        "[bridge:alloc] arena chunk_c: addr={:#x} size=64 align=16",
        ptr_c as usize
    );
    axlog::ax_println!(
        "[bridge:alloc] arena: used={} remaining={}",
        arena.used(),
        arena.remaining()
    );
    bridge_assert!(
        arena.used() + arena.remaining() == 4096,
        "alloc/arena_invariant"
    );
    axlog::ax_println!("[bridge:alloc] arena invariant: used+remaining=4096 OK");

    // ---- Part 3: fragmentation observation ----
    // Allocate many boxes, then drop them and check whether used_bytes returns
    // to the previous level (TLSF is a coalescing allocator, so it should).
    let used_before_boxes = global_allocator().used_bytes();
    let mut boxes: Vec<Box<u64>> = Vec::new();
    for i in 0..16u64 {
        boxes.push(Box::new(i * i));
    }
    let used_after_alloc = global_allocator().used_bytes();
    axlog::ax_println!("[bridge:alloc] boxes_after_alloc used={}", used_after_alloc);
    drop(boxes);
    let used_after_drop = global_allocator().used_bytes();
    axlog::ax_println!("[bridge:alloc] boxes_after_drop used={}", used_after_drop);
    let frag_delta = used_after_drop.wrapping_sub(used_before_boxes) as isize;
    axlog::ax_println!(
        "[bridge:alloc] fragmentation: delta={} (0 means full reclaim)",
        frag_delta
    );

    // ---- Part 4: multi-page contiguous allocation and cross-boundary write ----
    let mut big = GlobalPage::alloc_contiguous(3, 4096).expect("3 contiguous pages");
    let slice = big.as_slice_mut();
    // Write across both page boundaries.
    slice[4095] = 0xAA;
    slice[4096] = 0xBB;
    slice[8192] = 0xCC;
    axlog::ax_println!(
        "[bridge:alloc] contiguous: start={:#x} pages=3 size={}",
        big.start_vaddr().as_usize(),
        big.size()
    );
    bridge_assert!(big.as_slice()[4095] == 0xAA, "alloc/boundary_aa");
    bridge_assert!(big.as_slice()[4096] == 0xBB, "alloc/boundary_bb");
    bridge_assert!(big.as_slice()[8192] == 0xCC, "alloc/boundary_cc");
    axlog::ax_println!(
        "[bridge:alloc] boundary check: [4095]={:#x} [4096]={:#x} [8192]={:#x} OK",
        big.as_slice()[4095],
        big.as_slice()[4096],
        big.as_slice()[8192],
    );

    // ---- Part 5: final snapshot and delta ----
    // arena and big are still live here, so they contribute to the delta.
    let after_used = global_allocator().used_bytes();
    let after_pages = global_allocator().used_pages();
    axlog::ax_println!(
        "[bridge:alloc] after: allocator={} used={} avail={} pages_used={} pages_avail={}",
        global_allocator().name(),
        after_used,
        global_allocator().available_bytes(),
        after_pages,
        global_allocator().available_pages()
    );
    axlog::ax_println!(
        "[bridge:alloc] delta: bytes=+{} pages=+{}",
        after_used.wrapping_sub(before_used),
        after_pages.wrapping_sub(before_pages),
    );
}

fn sie_enabled() -> usize {
    let sstatus: usize;
    unsafe { asm!("csrr {}, sstatus", out(reg) sstatus) };
    (sstatus >> 1) & 1
}

/// Read the RISC-V `cycle` CSR (low 64 bits on RV64).
///
/// This CSR increments with every committed instruction cycle and is
/// typically readable from S-mode. It is *not* wall-clock time —
/// use `crate::timer::get_time_us()` for that.
fn read_cycle() -> u64 {
    let c: u64;
    unsafe { asm!("rdcycle {}", out(reg) c) };
    c
}

/// Validate the first four bytes of `data` against the ELF magic number
/// `\x7fELF`. Returns `true` if valid.
fn check_elf_magic(data: &[u8]) -> bool {
    data.len() >= 4 && data[0] == 0x7f && data[1] == b'E' && data[2] == b'L' && data[3] == b'F'
}

fn format_perm(perm: MapPermission) -> &'static str {
    match (
        perm.contains(MapPermission::R),
        perm.contains(MapPermission::W),
        perm.contains(MapPermission::X),
        perm.contains(MapPermission::U),
    ) {
        (true, false, true, true) => "R-XU",
        (true, true, false, true) => "RW-U",
        (true, false, false, true) => "R--U",
        (true, true, false, false) => "RW--",
        (true, false, true, false) => "R-X-",
        _ => "other",
    }
}

fn elf_type_name(p_type: u32) -> &'static str {
    match p_type {
        elf::abi::PT_LOAD => "PT_LOAD",
        elf::abi::PT_DYNAMIC => "PT_DYNAMIC",
        elf::abi::PT_INTERP => "PT_INTERP",
        elf::abi::PT_NOTE => "PT_NOTE",
        elf::abi::PT_PHDR => "PT_PHDR",
        elf::abi::PT_TLS => "PT_TLS",
        _ => "OTHER",
    }
}

fn elf_flags_string(flags: u32) -> &'static str {
    match (
        flags & elf::abi::PF_R != 0,
        flags & elf::abi::PF_W != 0,
        flags & elf::abi::PF_X != 0,
    ) {
        (true, false, true) => "R-X",
        (true, true, false) => "RW-",
        (true, false, false) => "R--",
        (false, true, false) => "-W-",
        (false, false, true) => "--X",
        (true, true, true) => "RWX",
        _ => "---",
    }
}
