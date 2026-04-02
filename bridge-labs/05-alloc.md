# Bridge Lab 05: Axalloc In rCore

## 目标

- 让 rCore 当前内核直接使用 ArceOS 的 `axalloc` 作为全局分配器。
- 同时接触 ArceOS 的两层分配语义：
  - 普通字节分配
  - 页分配 `GlobalPage`

## 重点代码

- `os/src/mm/heap_allocator.rs`
- `os/src/bridge.rs`
- `oscamp/arceos/modules/axalloc/src/lib.rs`
- `oscamp/arceos/modules/axalloc/src/page.rs`

## 任务

1. 运行 `make run BRIDGE=alloc`。
2. 记录分配器名字、已用字节、可用字节、页分配统计。
3. 观察 `Box`、`Vec`、`GlobalPage` 三种分配方式。
4. 对照 `axalloc::global_init()` 理解它怎么用一段现成内存初始化。
5. 再阅读学生骨架：
   - `bridge-student/alloc/bridge_alloc_todo.rs`
   - `bridge-student/alloc/README.md`

## 思考题

- 为什么 `axalloc` 比 `axhal::paging` 更适合作为第二批桥接模块？
- `GlobalPage` 和 rCore 原来只用 `Box/Vec` 的视角相比，多了什么能力？
