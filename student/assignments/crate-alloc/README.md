# crate-alloc 实验

## 目标

理解 ArceOS 的 `axalloc` 分配接口与统计接口，弱化手写 allocator 细节。

本实验的重点是：
- 调用 `GlobalPage` / `global_allocator()` API
- 解释分配前后统计变化
- BumpArena 仅作为教师样例阅读，不作为学生实现要求

## 背景

ArceOS 的 `axalloc` crate 提供了：

1. **页级分配**: `GlobalPage::alloc_zero()`, `GlobalPage::alloc_contiguous()`
2. **字节级分配**: 通过 `global_allocator()` 的 `GlobalAlloc` trait
3. **统计接口**: `used_bytes()`, `available_bytes()`, `used_pages()`, `available_pages()`

## 学生任务

### 任务 1: 使用 GlobalPage API (3分)

在 `os/src/bridge.rs` 的 `run_alloc_demo()` 中，找到 Part 2-4：

```rust
// ---- Part 2: GlobalPage 基础分配 ----
let page = GlobalPage::alloc_zero().expect("alloc page");
// TODO: 打印 page 的起始地址和大小
// TODO: 向页面写入一些数据并验证

// ---- Part 3: 连续多页分配 ----
let mut big = GlobalPage::alloc_contiguous(3, 4096).expect("3 pages");
// TODO: 向第1页末尾、第2页开头、第3页中间写入特征字节
// TODO: 验证跨页边界数据能正确读写

// ---- Part 4: Box 分配与碎片观察 ----
let before = global_allocator().used_bytes();
let boxes: Vec<Box<u64>> = (0..16).map(|i| Box::new(i * i)).collect();
let after_alloc = global_allocator().used_bytes();
drop(boxes);
let after_drop = global_allocator().used_bytes();
// TODO: 解释 after_drop - before 的 delta 含义（是否完全回收）
```

完成上述 TODO。

### 任务 2: 解释统计变化 (4分)

观察以下输出并回答：

```
[bridge:alloc] before: allocator=TLSF used=... avail=... pages_used=... pages_avail=...
[bridge:alloc] after: allocator=TLSF used=... avail=... pages_used=... pages_avail=...
[bridge:alloc] delta: bytes=+... pages=+...
```

问题：

1. TLSF 是什么？为什么 ArceOS 选择它作为默认分配器？
2. `used_bytes` 和 `used_pages` 的关系是什么？
3. 为什么 `drop(boxes)` 后 `used_bytes` 可能不完全回到 `before` 水平？
4. 如果要分配一个 8192 字节的缓冲区，应该使用 `GlobalPage` 还是 `Box`？为什么？

### 任务 3: 阅读 BumpArena (3分)

`os/src/bridge.rs` 中有一个 `BumpArena` 结构体，它是教师提供的样例实现。

阅读代码并回答：

1. BumpArena 为什么需要 `offset` 字段？
2. `alloc()` 方法中的对齐计算 `align_up` 是如何工作的？
3. 为什么 BumpArena 适合作为 "sub-page allocation" 的教学样例，但不适合生产环境？

## 验收标准

运行命令：
```bash
cd os && make run BRIDGE=crate-alloc 2>&1 | tee /tmp/alloc.log
../student/assignments/crate-alloc/check_output.sh /tmp/alloc.log
```

期望输出包含：
```
[OK] Allocator name printed
[OK] Page allocation
[OK] Contiguous allocation
[OK] Boundary check
[OK] Fragmentation observation
[OK] Delta calculation
```

## 进阶思考

- 对比 `axalloc` 和 rCore 原有的 `heap_allocator`：
  - 接口设计上有何不同？
  - 统计能力上有何差异？
  - 如果要让 rCore 的其他模块也用上 `axalloc`，需要改哪些文件？

## 参考

- `os/src/bridge.rs` - 包含 BumpArena 样例和 run_alloc_demo
- `oscamp/arceos/modules/axalloc/src/page.rs` - GlobalPage API
- `oscamp/arceos/modules/axalloc/src/lib.rs` - GlobalAllocator 接口
- `oscamp/arceos/modules/axalloc/src/tlsf.rs` - TLSF 分配器实现
