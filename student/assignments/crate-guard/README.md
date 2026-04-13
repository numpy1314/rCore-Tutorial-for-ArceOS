# crate-guard 实验

## 目标

理解 RAII 与关中断临界区语义，删除 `guard` 中原有的日志接线教学负担。

这是继 `crate-axlog` 之后的第二个 crate 实验，专注于 `kernel_guard` 的使用。

## 背景

ArceOS 的 `kernel_guard` crate 提供了：

```rust
let guard = kernel_guard::IrqSave::new();
// 临界区内，中断被禁用（SIE=0）
drop(guard);  // 自动恢复中断状态
```

关键特性：
- **RAII**: 进入临界区时禁用中断，退出时自动恢复
- **嵌套安全**: 嵌套 guard 时，每层都看到 SIE=0，只有最外层恢复 SIE=1
- **零开销抽象**: 仅使用 `csrrci`/`csrrsi` 指令，无动态分配

## 学生任务

### 任务 1: 实现 sie_enabled() (2分)

在 `os/src/bridge.rs` 中添加辅助函数：

```rust
fn sie_enabled() -> usize {
    // TODO: 读取 sstatus 寄存器，提取 SIE 位（bit 1）
    // 提示: 使用内联汇编 `csrr` 指令
    todo!()
}
```

### 任务 2: 验证 SIE 变化 (4分)

在 `run_guard_demo()` 中找到以下代码块并完成：

```rust
// ---- Part 1: SIE bit verification ----
let sie_before = sie_enabled();
// TODO: 断言 sie_before == 1（测试前需要先设置 SIE=1）
{
    let _g = kernel_guard::IrqSave::new();
    let sie_inside = sie_enabled();
    // TODO: 断言 sie_inside == 0
}
let sie_after = sie_enabled();
// TODO: 断言 sie_after == 1
```

### 任务 3: 验证嵌套语义 (3分)

完成嵌套 guard 的测试：

```rust
// ---- Part 2: Nested IrqSave ----
{
    let _g1 = kernel_guard::IrqSave::new();
    // TODO: 断言 sie_enabled() == 0
    {
        let _g2 = kernel_guard::IrqSave::new();
        // TODO: 断言 sie_enabled() == 0（内层仍然看到 SIE=0）
    }
    // TODO: 断言 sie_enabled() == 0（离开内层后仍保持）
}
// TODO: 断言 sie_enabled() == 1（只有最外层 drop 才恢复）
```

### 任务 4: 测量开销 (1分)

```rust
// ---- Part 3: Overhead measurement ----
let c_start = read_cycle();
{
    let _g = kernel_guard::IrqSave::new();
    // 空临界区
}
let c_end = read_cycle();
// TODO: 打印开销周期数
```

回答：在你的机器上，一次 IrqSave 的进入+退出大约需要多少个时钟周期？

## 验收标准

运行命令：
```bash
cd os && make run BRIDGE=crate-guard 2>&1 | tee /tmp/guard.log
../student/assignments/crate-guard/check_output.sh /tmp/guard.log
```

期望输出包含：
```
[OK] SIE before guard is 1
[OK] SIE inside guard is 0
[OK] SIE after guard is 1
[OK] Nested guard semantics verified
[OK] Overhead measurement
```

## 进阶思考

- 对比 rCore 原有的 `interrupt::enable/disable` 和 `IrqSave`：
  - 哪个更容易出错？
  - 如果忘记配对会发生什么？
  - RAII 如何防止这类错误？

- 查找 ArceOS 源码中 `IrqSave` 的真实使用点：
  - `axhal::cpu` 中哪里用了 `IrqSave`？
  - `axtask::wait_queue` 中哪里用了 `SpinNoIrq`？

## 参考

- `os/src/bridge.rs` - 包含 run_guard_demo
- `oscamp/crates/kernel_guard/src/lib.rs` - IrqSave 实现
- RISC-V Privileged Spec - sstatus/SIE 寄存器
