# rCore Bridge Labs

这组桥接实验直接长在 `rCore-Tutorial-Code` 原有代码上，不另外起一套内核工程。入口在 `os` 的 `BRIDGE` 编译变量上。

建议把它看成一条从 “会读 rCore 单体内核代码” 过渡到 “能理解 oscamp/ArceOS 组件接口” 的桥。

## 已落地的桥接实验

- `model`
  - 目标：先看清楚 rCore 当前内核程序模型，理解栈地址、静态区地址、页表 token。
  - 命令：`cd os && make run BRIDGE=model`
- `fs`
  - 目标：从块设备到 easy-fs 文件接口，观察 rCore 里的“设备 -> 文件”过渡。
  - 命令：`cd os && make run BRIDGE=fs`
- `loader`
  - 目标：先用 ArceOS 的 `elf` crate 解析最小用户态 ELF，再对照 `MemorySet::from_elf` 打印入口和映射段。
  - 命令：`cd os && make run BRIDGE=loader`
- `alloc`
  - 目标：让 rCore 直接切换到 ArceOS 的 `axalloc`，并观察字节分配与页分配。
  - 命令：`cd os && make run BRIDGE=alloc`
- `guard`
  - 目标：在 rCore 内核里直接使用 ArceOS 的 `kernel_guard` 与 `axlog` crate。
  - 命令：`cd os && make run BRIDGE=guard`
- `user-hello`
  - 目标：把最小用户 ELF 作为 `initproc` 跑起来，并用 ArceOS 的 `axlog` + `kernel_guard` + `axalloc` 观察用户程序生命周期。
  - 命令：`cd os && make run BRIDGE=user-hello`
- `user-yield`
  - 目标：用一个最小用户程序演示用户态 `yield` 和调度切换，并用 ArceOS 的 `kernel_guard` + `axalloc` 记录 `yield` 轨迹。
  - 命令：`cd os && make run BRIDGE=user-yield`

## 推荐顺序

1. `model`
2. `fs`
3. `loader`
4. `alloc`
5. `guard`
6. `user-hello`
7. `user-yield`

## 每题建议学生做什么

- 先运行一遍，抄下关键输出。
- 再对照 `os/src/bridge.rs`、`os/src/task/*`、`os/src/mm/*`、`os/src/fs/*` 阅读关键路径。
- 最后删掉一部分现成逻辑，改成 TODO 形式交给学生补全。

如果你希望把这套桥接实验变成正式作业，推荐做法不是继续堆新模式，而是把现有模式改成：

- `bridge_solution`：教师参考答案
- `bridge_student`：带 TODO 的学生版本

目前已经补了 `axalloc` 的学生版骨架：

- `bridge-student/alloc/README.md`
- `bridge-student/alloc/bridge_alloc_todo.rs`
- `bridge-student/alloc/check_output.sh`

现在也补了用户态两题的学生版骨架：

- `bridge-student/user-hello/README.md`
- `bridge-student/user-hello/bridge_user_hello_todo.rs`
- `bridge-student/user-hello/check_output.sh`
- `bridge-student/user-yield/README.md`
- `bridge-student/user-yield/bridge_user_yield_todo.rs`
- `bridge-student/user-yield/check_output.sh`

## 实验拆解

### 1. model

- 关联 rCore 模块：
  - `os/src/main.rs`
  - `os/src/mm/mod.rs`
  - `os/src/bridge.rs`
- 要学生观察：
  - 内核启动后第一批能打印什么
  - 栈变量和静态变量地址的差异
  - `kernel satp token` 的角色
- 建议改造成 TODO：
  - 让学生自己补一个局部数组地址打印
  - 让学生自己解释为什么这里看到的是内核地址而不是用户地址

### 2. fs

- 关联 rCore 模块：
  - `os/src/drivers/block/*`
  - `os/src/fs/*`
  - `easy-fs/*`
- 要学生观察：
  - 块设备首块的原始字节
  - `bridge_note` 是如何通过 `open_file` 写入文件系统的
  - `OSInode::read_all()` 是怎么工作的
- 建议改造成 TODO：
  - 把 `bridge_note` 内容改成学生自己写入
  - 让学生增加一次“重新打开再读取”的验证

### 3. loader

- 关联 ArceOS 模块：
  - `oscamp/arceos/modules/elf`
- 关联 rCore 模块：
  - `os/src/mm/memory_set.rs`
  - `bridge-user/src/linker.ld`
  - `os/src/bridge.rs`
- 要学生观察：
  - ArceOS `elf::ElfBytes` 解析出来的 entry 和 program headers
  - ELF entry 是多少
  - 映射出来的段有哪些
  - `elf` crate 看见的 `PT_LOAD` 和 `MemorySet` 最终建立的映射如何对应
  - `user_stack_base` 是如何从 `max_end_va + PAGE_SIZE` 推出来的
- 建议改造成 TODO：
  - 让学生自己补一个 `PT_LOAD` 过滤打印
  - 把一部分段信息打印留空给学生补
  - 让学生解释 `R-XU`/`RW-U` 的含义

### 4. alloc

- 关联 ArceOS 模块：
  - `oscamp/arceos/modules/axalloc`
- 关联 rCore 模块：
  - `os/src/mm/heap_allocator.rs`
  - `os/src/bridge.rs`
- 要学生观察：
  - rCore 当前全局分配器已经切换成 `axalloc`
  - `Box`/`Vec` 使用的是 `axalloc`
  - `GlobalPage::alloc_zero()` 展示了 ArceOS 的页分配接口
- 建议改造成 TODO：
  - 让学生自己补一个 `GlobalPage` 写入/读取测试
  - 让学生比较 `used_bytes/available_bytes` 在分配前后的变化

### 5. guard

- 关联 ArceOS crate：
  - `oscamp/crates/kernel_guard`
  - `oscamp/arceos/modules/axlog`
- 关联 rCore 模块：
  - `os/src/arceos_crates.rs`
  - `os/src/bridge.rs`
- 要学生观察：
  - `kernel_guard::IrqSave` 的 RAII 进入/退出语义
  - `axlog::ax_println!` 在 no_std 内核里怎么被接起来
  - 为什么这类 crate 比直接搬 `axtask/axsync` 更适合作为第一步
- 建议改造成 TODO：
  - 让学生自己补一个 `sie_enabled()` 检查函数
  - 让学生去 ArceOS 源码里找哪些模块真的在用 `IrqSave`

### 6. user-hello

- 关联 ArceOS 模块：
  - `oscamp/arceos/modules/axlog`
  - `oscamp/crates/kernel_guard`
  - `oscamp/arceos/modules/axalloc`
  - `oscamp/arceos/modules/elf`
- 关联 rCore 模块：
  - `os/src/task/process.rs`
  - `os/src/task/mod.rs`
  - `os/src/syscall/fs.rs`
  - `os/src/bridge.rs`
  - `bridge-user/src/bin/bridge_hello.rs`
- 要学生观察：
  - 最小用户 ELF 如何被当作 `initproc`
  - ArceOS `elf` crate 如何在进程真正启动前解析 `bridge_hello`
  - 用户态通过 `ecall` 写到控制台
  - 内核如何用 `kernel_guard::IrqSave` 保护追踪更新
  - 事件 `Vec` 为什么已经在走 `axalloc`
  - `axlog::ax_println!` 如何输出追踪摘要
  - 进程退出后为什么能自动退出 QEMU
- 建议改造成 TODO：
  - 让学生自己补一条新的用户态输出，再比较 `write_calls` 是否增加
  - 让学生自己补 `note_user_write()` 里的一个事件字段
  - 让学生解释 `sys_exit` 和 `exit_current_and_run_next` 的关系

### 7. user-yield

- 关联 ArceOS 模块：
  - `oscamp/arceos/modules/axlog`
  - `oscamp/crates/kernel_guard`
  - `oscamp/arceos/modules/axalloc`
  - `oscamp/arceos/modules/elf`
- 关联 rCore 模块：
  - `os/src/syscall/process.rs`
  - `os/src/task/processor.rs`
  - `os/src/bridge.rs`
  - `bridge-user/src/bin/bridge_yield.rs`
- 要学生观察：
  - ArceOS `elf` crate 如何先解析 `bridge_yield`
  - 用户态 `yield` 如何进入内核
  - `yield` 轨迹如何在内核侧用 `kernel_guard::IrqSave` + `Vec` 记录下来
  - 为什么这里能先熟悉 ArceOS crate 的接法，而不必一次性移植 `axtask`
  - 为什么单个进程里也能看到调度切换语义
  - `yield` 和阻塞不是一回事
- 建议改造成 TODO：
  - 让学生在用户态多打印一次 `yield step`
  - 让学生自己补 `note_user_yield()` 的事件记录逻辑
  - 让学生比较 `yield` 和 `sleep` 的语义差异

## 进一步完善建议

如果继续扩充，我建议优先做下面两题，而不是直接跳去 hypervisor：

- `axlog-migrate`
  - 把一部分桥接实验输出从 `println!` 改成 `axlog::ax_println!` 或 `info!` 风格，帮助学生熟悉 ArceOS 输出习惯。
- `user-fs`
  - 在 `bridge-user` 里再做一个最小用户程序，演示 `open/read/write` 的 syscall 链路。
- `loader-args`
  - 在 `ProcessControlBlock::exec` 路径上做一个最小参数栈实验，帮助过渡到 `oscamp m_3_0`。

## ArceOS 模块接入路线

如果目标是“让学生尽早开始接触 ArceOS 的实际功能模块”，推荐路线不是一上来硬接 `axhal::paging` 或 `axmm::AddrSpace`，而是按下面顺序来：

1. `axlog`
2. `kernel_guard`
3. `axalloc`
4. ArceOS 页表语义层
5. `axmm::AddrSpace`

原因很简单：

- `axlog` 和 `kernel_guard` 都是低耦合 crate，适合先让学生熟悉 ArceOS 风格的接口和 crate 组织方式。
- `axalloc` 是第一个比较合适的“实际功能模块”，它能让学生开始接触 ArceOS 的内存管理风格，但不会立刻把平台、页表、trap 全拖进来。
- `axhal::paging` 并不简单。它依赖：
  - `axalloc`
  - `axconfig`
  - `page_table_multiarch`
  - 平台相关的 `phys_to_virt/virt_to_phys`
  - 页表根寄存器切换
- `axmm::AddrSpace` 更重，它又叠在 `axhal::paging` 和 `memory_set` 之上。

所以如果要做“页表方向”的桥接，推荐拆成两步：

- 第一步：先做“ArceOS 页表语义桥接”
  - 让学生接触 `MappingFlags`、`VirtAddr/PhysAddr`、`page table root` 这些概念。
  - 目标是建立 ArceOS 的地址空间对象模型，而不是立刻移植完整实现。
- 第二步：再做“最小 `AddrSpace` 体验”
  - 只挑 `new_empty/map_alloc/read/write/protect` 这几个操作来讲。
  - 不要一上来连 `page fault`、`uspace context`、`trap handler` 一起上。

如果继续往代码里落，我建议下一个真正去接的“实际功能模块”是：

- `axalloc`

如果继续往“页表”方向推进，我建议先做一个桥接实验：

- `paging-model`
  - 目标：把 rCore 的 `MapPermission/MemorySet` 视角，过渡到 ArceOS 的 `MappingFlags/AddrSpace` 视角。
  - 形式：先做语义层和 API 形状对照，不直接搬完整 `axhal::paging`。

## 实现思路

- `os/src/bridge.rs` 负责桥接模式分发。
- `os/src/task/mod.rs` 和 `os/src/task/process.rs` 只做了很小的钩子改动：
  - 允许按桥接模式切换 `initproc` 文件名。
  - 在桥接用户程序退出时自动关机，方便实验完成后退出 QEMU。
- `bridge-user/` 是最小用户态资产目录，只提供两个极小的 no_std 应用：
  - `bridge_hello`
  - `bridge_yield`

## 为什么这样设计

- 学生改的是 rCore 原内核，不是新工程。
- 过渡实验直接复用已有 `mm/fs/task/syscall` 实现，符合“基于原来的代码加东西”的要求。
- `bridge-user` 只负责提供最小 ELF 样本，避免为了桥接实验反向依赖完整 `user/` 仓库。
