# Bridge Lab 04: ArceOS Crates In rCore (guard) — 学生作业

## 考察点

| 编号 | 考察内容 | 难度 |
|------|----------|------|
| G1 | 实现 read_cycle()，通过内联汇编读取 RISC-V cycle CSR | ★★☆ |
| G2 | 实现 sie_enabled()，读取 sstatus.SIE 位 | ★☆☆ |
| G3-a | 验证 IrqSave 进入/退出时 SIE 的 1→0→1 变化，用 assert 断言 | ★★☆ |
| G3-b | 观察嵌套 IrqSave 在每层 drop 时的 SIE 值，解释 RAII 语义 | ★★★ |
| G3-c | 用 rdcycle 测量 IrqSave 空临界区的 CPU 周期开销 | ★★☆ |
| G3-d | guard 下执行 1024 步折叠计算，对比有/无计算的开销差 | ★★☆ |
| G4-a | 代码阅读：找到 ArceOS 中 IrqSave 的两处真实使用点 | ★★☆ |
| G4-b | 代码阅读：理解 IrqSave::new/drop 的实现机制 | ★★★ |
| G4-c | 代码阅读：理解 axlog 如何通过 LogIf trait 接入 rCore | ★★☆ |

## 建议工作流

1. 先运行参考实现：
   ```
   cd /home/zyj/OS/OSCamp/rCore-Tutorial-Code/os
   make run BRIDGE=guard 2>&1 | tee /tmp/guard_ref.log
   ```

2. 阅读以下源码（按顺序）：
   - `oscamp/crates/kernel_guard/src/lib.rs` — IrqSave 实现
   - `oscamp/arceos/modules/axlog/src/lib.rs` — ax_println! 和 LogIf
   - `os/src/arceos_crates.rs` — rCore 对 LogIf 的接线
   - `os/src/bridge.rs::run_guard_demo` — 参考实现（做完 G3 前不要看）

3. 把 `bridge_guard_todo.rs` 的 TODO 补完，再把代码迁回：
   - `os/src/bridge.rs::run_guard_demo()`
   - 添加/修改 `read_cycle()` 和 `sie_enabled()` 辅助函数

## 关键函数签名

```rust
// 需要实现（迁入 bridge.rs 或作为局部函数）
fn read_cycle() -> u64 { ... }
fn sie_enabled() -> usize { ... }  // 返回 0 或 1

// 已有，直接使用
kernel_guard::IrqSave::new()   // drop 时自动恢复中断
axlog::ax_println!(...)        // 内核侧格式化输出
```

## 验收脚本

```bash
cd /home/zyj/OS/OSCamp/rCore-Tutorial-Code
make run BRIDGE=guard 2>&1 | tee /tmp/guard_out.log
./bridge-student/guard/check_output.sh /tmp/guard_out.log
```
