# Bridge Lab 01: Kernel Model

## 目标

- 重新建立对 rCore 当前内核入口的整体认识。
- 明确内核地址空间里“静态区、栈、页表 token”分别是什么。

## 重点代码

- `os/src/main.rs`
- `os/src/bridge.rs`
- `os/src/mm/mod.rs`

## 任务

1. 运行 `make run BRIDGE=model`。
2. 记录静态变量地址和栈变量地址。
3. 阅读 `mm::init()` 与 `kernel_token()` 的调用链。
4. 回答为什么这里打印的是内核地址。

## 思考题

- `kernel satp token` 为什么能代表当前内核页表？
- 这个实验和 `oscamp tour/u_1_0` 的差异是什么？
