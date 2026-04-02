# Bridge Lab 04: ArceOS Crates In rCore

## 目标

- 在 rCore 内核里直接使用 ArceOS 的 crate，而不是只读 ArceOS 代码。
- 先熟悉最容易独立接入的两个 crate：
  - `kernel_guard`
  - `axlog`

## 重点代码

- `os/src/arceos_crates.rs`
- `os/src/bridge.rs`
- `oscamp/crates/kernel_guard/src/lib.rs`
- `oscamp/arceos/modules/axlog/src/lib.rs`

## 任务

1. 运行 `make run BRIDGE=guard`。
2. 观察进入临界区前、中、后的 `sie` 位变化。
3. 阅读 `kernel_guard::IrqSave` 的 `new/drop` 路径。
4. 阅读 `axlog::LogIf`，理解 rCore 是怎么给它补接口的。

## 思考题

- 为什么 `kernel_guard` 适合作为第一批桥接 crate？
- 为什么不建议一开始就把 `axtask/axsync` 整体塞进 rCore？
