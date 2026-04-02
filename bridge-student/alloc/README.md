# Bridge Lab 05: Axalloc In rCore — 学生作业

## 考察点

| 编号 | 考察内容 | 难度 |
|------|----------|------|
| A1-A3 | 在 GlobalPage 之上实现 BumpArena 数据结构 | ★★★ |
| B2 | 分配带对齐要求的内存块并用 assert 验证 | ★★☆ |
| B3 | 观察 TLSF 分配器释放后的内存状态（碎片分析） | ★★☆ |
| B4 | alloc_contiguous 跨页写入并验证数据连续性 | ★★★ |
| B5 | 计算内存增量并解释其来源 | ★★☆ |

## 建议工作流

1. 先运行参考实现，记录输出：
   ```
   cd /home/zyj/OS/OSCamp/rCore-Tutorial-Code/os
   make run BRIDGE=alloc 2>&1 | tee /tmp/alloc_ref.log
   ```

2. 阅读以下源码（按顺序）：
   - `oscamp/arceos/modules/axalloc/src/page.rs` — GlobalPage 的 API
   - `oscamp/arceos/modules/axalloc/src/lib.rs` — GlobalAllocator 的统计接口
   - `os/src/bridge.rs::BumpArena` — 参考实现（做完 A 部分前不要看）
   - `os/src/bridge.rs::run_alloc_demo` — 参考实现（做完 B 部分前不要看）

3. 把 `bridge_alloc_todo.rs` 的 TODO 补完，再把代码迁回：
   - `os/src/bridge.rs::run_alloc_demo()`

## 需要完成的内容

**Part A — 实现 BumpArena**
- `BumpArena::new()` 调用 `GlobalPage::alloc_zero()`
- `BumpArena::alloc()` 实现对齐计算和边界检查
- `BumpArena::used() / remaining()` 返回使用量

**Part B — 集成验证**
- B1: 打印 baseline 统计（含 allocator name, used, avail, pages_used, pages_avail）
- B2: 用 BumpArena 分配三块不同对齐的内存，断言对齐正确，验证 used+remaining=4096
- B3: 分配/释放 Box 列表，观察 fragmentation delta，并在注释中解释
- B4: alloc_contiguous(3, 4096)，跨页边界写特征字节，assert 验证读回
- B5: 打印最终统计和增量，在注释中解释 delta 来源

## 验收脚本

```bash
cd /home/zyj/OS/OSCamp/rCore-Tutorial-Code
make run BRIDGE=alloc 2>&1 | tee /tmp/alloc_out.log
./bridge-student/alloc/check_output.sh /tmp/alloc_out.log
```
