# 从 rCore 到 ArceOS：教师授课提纲

## 1. 这份文档怎么用

这份文档不是给学生自学用的“正文讲义”，而是给授课教师备课用的“讲稿提纲”。

建议搭配以下材料一起使用：

- 学生正文讲义：`../student/guide.md`
- 实验总入口：`README.md`
- 单个实验说明：`../student/labs/*.md`
- 学生作业骨架：`../student/assignments/*`

本提纲给出两种授课节奏：

- `4 次课版本`：适合专题短课、训练营、导论模块
- `6 次课版本`：适合完整实验课、专题选修、课程项目引导

每一讲都按下面四个维度组织：

- 讲课目标
- PPT 建议页结构
- 板书建议
- 课堂演示与作业建议

## 2. 授课总原则

### 2.1 不要把课程讲成“ArceOS 使用教程”

这门课的重点不是教学生背 crate 名字，也不是展示 cargo 依赖图。

重点是让学生理解：

- 传统教学内核为什么容易写成单体结构
- 组件化设计如何把能力边界显式化
- 已有内核怎样渐进迁移，而不是一步重构

### 2.2 不要把课程讲成“rCore 被 ArceOS 替换”

当前仓库的真实状态是：

- rCore 仍然是宿主内核
- ArceOS 的一部分组件已经直接接入
- 更高耦合的部分仍在桥接或建模阶段

这个事实本身就是教学重点。

### 2.3 每一讲都要反复强调三件事

建议老师在每讲末尾都回到这三个问题：

1. 这一讲抽出来的能力边界是什么。
2. 这一讲的改造属于“直接接入”还是“语义桥接”。
3. 为什么它没有一步做到最终形态。

## 2.4 老师如何解释 `check-main` 和 `check-axfs`

很多学生看到这两个命令，会误以为它们是两个单独大实验。

老师最好明确告诉学生：

- `check-main` 是主线实验总回归，依次覆盖 `crate-axlog`、`crate-guard`、`crate-alloc`、`hal-model`、`loader-mini`、`user-mini`、`user-mini BRIDGE_PROC=yield`、`runtime-model`。
- `check-axfs` 是文件系统迁移专项回归，依次覆盖 `fs-axfs FS_BACKEND=axfs`、`loader-mini FS_BACKEND=axfs`、`user-mini FS_BACKEND=axfs`、`user-mini BRIDGE_PROC=yield FS_BACKEND=axfs`。

建议老师把这两条命令解释成两种“课程视角”：

- `check-main`：回答“主线教学实验是否整体可运行”。
- `check-axfs`：回答“文件系统迁移原型是否仍保持主路径稳定”。

讲解这些输出时，可以提醒学生按三段理解：

- `Compiling ...`：构建阶段。
- `OpenSBI ...` 到 `[bridge:...]`：QEMU 中真正运行实验阶段。
- `Validating output...` 到 `ALL CHECKS PASSED`：验收脚本通过阶段。

老师尤其需要强调：

- `check-main` 全绿，不等于“已经变成完整 ArceOS 内核”。
- `check-axfs` 全绿，不等于“完整 axfs 已替换 rCore 文件系统”。
- 它们只说明当前桥接与迁移原型是稳定可运行的。

## 3. 4 次课版本

默认按每次 `90 分钟` 设计，也可以压缩成 `75 分钟`。

---

## 第 1 讲：为什么要从 rCore 走向组件化内核

### 讲课目标

让学生建立课程的问题意识：

- 什么是 `libOS`
- 什么是组件化操作系统
- 为什么要把 rCore 和 ArceOS 放在一起讲
- 为什么迁移不能靠“一次性重写”

### PPT 建议结构

1. 课程目标
   - `libOS`
   - 组件化设计
   - 从已有内核渐进迁移
2. rCore 的优点与限制
   - 结构完整
   - 适合教学
   - 默认偏单体实现
3. ArceOS 的视角
   - crate 化能力拆分
   - 边界清晰
   - 可复用
4. 两者如何接起来
   - 宿主内核
   - 低耦合组件接入
   - 语义桥接
   - 高耦合运行时建模
5. 本课程路线图
   - `model`
   - `crate-*`
   - `loader-mini` / `user-mini`
   - `hal-model` / `fs-axfs` / `runtime-model`

### 板书建议

板书建议画一张三层图：

- 底层：`rCore host kernel`
- 中层：`axlog / kernel_guard / axalloc / elf`
- 上层：`hal bridge / fs migration / runtime model`

然后在旁边写三句话：

- 先低耦合，后高耦合
- 先桥接语义，后整包替换
- 先可运行，后追求最终形态

### 课堂演示建议

建议演示：

```bash
cd os
make run BRIDGE=model
make run BRIDGE=crate-axlog
```

讲解重点：

- `model` 让学生先看到“宿主内核”仍然是 rCore
- `crate-axlog` 让学生第一次看到 ArceOS crate 已经进入 rCore 内核内部

### 课后作业建议

- 阅读 `../student/guide.md`
- 阅读 `README.md`
- 用自己的话回答：
  1. 为什么这门课不是“重写一个新内核”
  2. 为什么组件化不是简单拆文件

---

## 第 2 讲：低耦合组件怎样接进宿主内核

### 讲课目标

让学生理解低耦合组件接入的典型模式：

- 日志接口
- 临界区保护
- 分配器接口

重点不是细节 API，而是“组件边界”和“宿主适配点”。

### PPT 建议结构

1. 什么样的组件适合先接入
   - 接口清晰
   - 耦合较低
   - 不接管启动流程
2. `crate-axlog`
   - `LogIf` 适配
   - 日志接口如何嫁接到宿主输出
3. `crate-guard`
   - RAII
   - `IrqSave`
   - 为什么 guard 适合作为桥接第一步
4. `crate-alloc`
   - 页级分配
   - 统计信息
   - 为什么先展示接口，不要求学生手写 allocator
5. 小结
   - 组件接入不等于系统替换

### 板书建议

板书建议画三组“宿主能力 <-> 组件接口”映射：

- `println! <-> axlog`
- `SIE 位 <-> kernel_guard`
- `heap/page alloc <-> axalloc`

板书关键词：

- `adapter`
- `trait/interface`
- `host responsibility`

### 课堂演示建议

建议演示：

```bash
cd os
make check BRIDGE=crate-axlog OFFLINE=1
make check BRIDGE=crate-guard OFFLINE=1
make check BRIDGE=crate-alloc OFFLINE=1
```

讲解重点：

- 不要只看 PASS/FAIL
- 要让学生知道每个实验到底在验证什么语义

### 课后作业建议

- 完成 `../student/assignments/crate-axlog/`
- 完成 `../student/assignments/crate-guard/`
- 完成 `../student/assignments/crate-alloc/`

建议问答题：

1. 为什么 `kernel_guard` 比 `axtask` 更适合先接入
2. 为什么 `axalloc` 的教学重点是接口，而不是重新实现分配器

---

## 第 3 讲：组件如何穿过真实系统路径

### 讲课目标

让学生看到组件化不是边角料，而是会进入真实内核路径：

- 用户程序如何被装载
- ELF 如何被解析
- syscall 如何被观察
- 用户行为如何回到内核事件链

### PPT 建议结构

1. 从静态接口到动态路径
   - 组件不只是“能调用”
   - 组件也会参与真实执行链路
2. `loader-mini`
   - ELF header
   - `PT_LOAD`
   - `entry` 与 `stack_base`
3. `user-mini`
   - 用户程序加载
   - `write / yield / exit`
   - 内核事件追踪
4. 组件化观察器的意义
   - `elf` 提供统一观察视角
   - `axlog/kernel_guard/axalloc` 参与运行时观测
5. 小结
   - 组件已经进入内核主路径，但宿主系统仍是 rCore

### 板书建议

建议画一条链：

`fs -> ELF bytes -> MemorySet -> task/process -> syscall -> trace`

然后在链路上标出组件：

- `elf`
- `axlog`
- `kernel_guard`
- `axalloc`

### 课堂演示建议

建议演示：

```bash
cd os
make run BRIDGE=loader-mini
make run BRIDGE=user-mini
make run BRIDGE=user-mini BRIDGE_PROC=yield
```

如果时间够，再演示：

```bash
make check BRIDGE=loader-mini OFFLINE=1
make check BRIDGE=user-mini BRIDGE_PROC=yield OFFLINE=1
```

### 课后作业建议

- 完成 `../student/assignments/loader-mini/`
- 完成 `../student/assignments/user-mini/`

建议问答题：

1. 为什么 `loader-mini` 是“ArceOS 的 ELF 视角”而不是“替换 rCore 的 MemorySet”
2. `user-mini` 里哪个部分最能体现“组件已经穿过真实路径”

---

## 第 4 讲：语义桥接、文件系统迁移与运行时边界

### 讲课目标

让学生理解最重要的工程思想：

- 不是所有东西都适合直接接入
- `axhal` 适合先做语义桥接
- `axfs` 适合先跑真实 FAT 数据路径
- `axtask/axruntime` 必须先建模，不能强接

### PPT 建议结构

1. 为什么高耦合能力不能直接替换
2. `hal-model`
   - CPU / IRQ / TIME / ADDR / MEM 语义
   - 为什么这不是完整 `axhal`
3. `fs-axfs`
   - `FS_BACKEND=axfs`
   - FAT 镜像
   - `fatfs` 数据路径
   - 连续写与 `TRUNC` 验证
4. `runtime-model`
   - 启动入口冲突
   - trap / scheduler 责任重叠
   - 为什么先建模更合理
5. 课程总复盘
   - 直接接入
   - 语义桥接
   - 原型迁移
   - 运行时建模

### 板书建议

建议画一个四象限：

- 左上：低耦合 + 可直接接入
- 右上：中耦合 + 先做桥接
- 左下：中耦合 + 先跑真实数据路径
- 右下：高耦合 + 先建模

把组件填进去：

- `axlog/kernel_guard/axalloc/elf`
- `axhal`
- `axfs`
- `axtask/axruntime`

### 课堂演示建议

建议演示：

```bash
cd os
make run BRIDGE=hal-model
make run BRIDGE=fs-axfs FS_BACKEND=axfs
make run BRIDGE=runtime-model
```

如果时间够，再演示批量回归：

```bash
make check-main OFFLINE=1
make check-axfs OFFLINE=1
```

### 课后作业建议

- 完成 `../student/assignments/hal-model/`
- 完成 `../student/assignments/fs-axfs/`
- 完成 `../student/assignments/runtime-model/`

总结题建议：

1. 为什么 `axhal` 当前阶段做语义桥接比整包替换更合理
2. 为什么 `FS_BACKEND=axfs` 当前实现仍然有教学价值
3. 为什么 `runtime-model` 不是“没做完”，而是“有意建模”

## 4. 6 次课版本

默认按每次 `90 分钟` 设计。相比 4 次课版本，它把“概念建立”和“工程扩展”拆得更细。

---

## 第 1 讲：课程导论与问题意识

### 核心目标

- 建立 `libOS` 与组件化操作系统的概念
- 解释为什么选择 `rCore + ArceOS` 作为教学组合

### PPT 结构

1. 什么是操作系统组件化
2. 什么是 `libOS`
3. 单体教学内核与组件化内核的差异
4. 本课程路线图

### 板书关键词

- `monolithic`
- `componentized`
- `host kernel`
- `incremental migration`

### 建议演示

```bash
cd os
make run BRIDGE=model
```

---

## 第 2 讲：日志与临界区

### 核心目标

- 理解最小适配层
- 理解 trait/interface 在宿主内核中的意义

### PPT 结构

1. `axlog`
2. `kernel_guard`
3. 宿主适配点是什么
4. 为什么这些组件适合先接

### 板书关键词

- `trait adapter`
- `RAII`
- `critical section`

### 建议演示

```bash
cd os
make run BRIDGE=crate-axlog
make run BRIDGE=crate-guard
```

---

## 第 3 讲：分配器与接口复用

### 核心目标

- 理解 `axalloc` 的教学价值
- 理解“接口复用”和“实现替换”不是一回事

### PPT 结构

1. 页分配与字节分配
2. `GlobalPage`
3. 统计信息如何用于教学观察
4. 为什么不要求学生重写 allocator

### 板书关键词

- `allocation API`
- `page allocator`
- `statistics`

### 建议演示

```bash
cd os
make run BRIDGE=crate-alloc
```

---

## 第 4 讲：用户程序装载与组件进入主路径

### 核心目标

- 解释 `loader-mini` 和 `user-mini`
- 建立组件穿过真实系统路径的直觉

### PPT 结构

1. ELF 解析
2. `PT_LOAD`
3. `MemorySet` 与用户装载
4. `write / yield / exit` 事件追踪

### 板书关键词

- `ELF`
- `entry`
- `stack_base`
- `syscall trace`

### 建议演示

```bash
cd os
make run BRIDGE=loader-mini
make run BRIDGE=user-mini BRIDGE_PROC=yield
```

---

## 第 5 讲：HAL 语义桥接

### 核心目标

- 理解为什么 `axhal` 先做桥接而不是整包替换
- 理解 `CPU / IRQ / TIME / ADDR / MEM` 五类语义

### PPT 结构

1. 为什么 HAL 很重要
2. 为什么 HAL 很难直接整包接入
3. `hal_bridge` 当前覆盖了什么
4. 为什么 `memory_regions()` 很适合作为教学观察点

### 板书关键词

- `semantic bridge`
- `IRQ`
- `time`
- `memory regions`

### 建议演示

```bash
cd os
make run BRIDGE=hal-model
```

---

## 第 6 讲：文件系统迁移与运行时边界

### 核心目标

- 理解 `axfs` 的第一步为什么是 FAT 数据路径
- 理解为什么 `axtask/axruntime` 目前只能先建模
- 做课程总复盘

### PPT 结构

1. `easy-fs -> axfs` 为什么难
2. `fs-axfs` 当前到底做到了什么
3. `runtime-model` 暴露了哪些高耦合问题
4. 全课程总结：直接接入、桥接、迁移、建模

### 板书关键词

- `real data path`
- `migration boundary`
- `_start conflict`
- `scheduler coupling`

### 建议演示

```bash
cd os
make run BRIDGE=fs-axfs FS_BACKEND=axfs
make run BRIDGE=runtime-model
make check-all-bridge OFFLINE=1
```

## 5. 每次课都可以重复强调的“金句”

老师可以在 PPT 或板书里反复使用下面这些句子：

- 组件化不是把系统拆碎，而是把边界讲清楚。
- 先低耦合，后高耦合。
- 先桥接语义，后整包替换。
- 先让数据路径真实存在，再谈最终架构。
- 没有直接替换，不等于没有工程价值。
- 建模不是退而求其次，而是控制复杂度的手段。

## 6. 课堂上最值得主动提醒学生的点

### 提醒 1

学生很容易把“接入了 crate”理解成“系统已经完全组件化”。

建议老师明确说：
当前是“rCore 宿主内核 + ArceOS 组件与语义逐步进入”。

### 提醒 2

学生很容易把 `runtime-model` 看成“没做完”。

建议老师明确说：
它不是没做完，而是刻意把高耦合问题停在建模层，避免误导。

### 提醒 3

学生很容易只盯着运行结果，不看设计边界。

建议每次演示后都追问：

- 这个实验验证的到底是什么能力边界？
- 这个边界为什么值得单独抽出来？

## 7. 课程结束时的收束方式

课程最后建议不要只总结“我们做了哪些实验”，而要总结“我们建立了哪些判断标准”。

建议最后一页 PPT 只放五条：

1. 宿主内核可以承载外部组件。
2. 低耦合能力适合先直接接入。
3. 中耦合能力适合先做语义桥接或真实数据路径。
4. 高耦合运行时适合先建模，不宜强接。
5. 组件化迁移的关键是中间状态可运行、可验证、可回退。

## 8. 一句话给教师的备课建议

如果只能记住一句话，建议记这个：

**这门课不是在展示“换内核”，而是在训练学生如何判断一个已有内核该怎样渐进走向组件化。**
