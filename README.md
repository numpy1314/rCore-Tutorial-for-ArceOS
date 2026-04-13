# rCore-Tutorial-for-ArceOS

这是一个把 rCore 作为宿主内核、逐步引入 ArceOS 组件与组件化思想的教学实验仓库。

## 文档入口

- 学生材料统一收拢到 [`student/`](./student/README.md)
- 教师材料统一收拢到 [`teacher/`](./teacher/README.md)
- 除这两个目录外，其余顶层目录均为代码或构建支撑，不再放散落教学文档

## 顶层结构

- `student/`: 学生讲义、实验说明、作业骨架。
- `teacher/`: 教师授课说明与讲稿提纲。
- `os/`: 宿主内核代码。所有 bridge 实验都从 `os/src/bridge.rs` 进入。
- `bridge-user/`: 最小用户态样例程序。
- `easy-fs-fuse/`: 宿主侧镜像构建工具，当前支持 `easyfs` 与 FAT 路径。
- `easy-fs/`: rCore 原始 easy-fs 实现。
- `oscamp/`: ArceOS 组件源码与依赖。

## 代码结构

### bridge 入口

- `os/src/bridge.rs`: 所有教学实验的统一调度入口。

### 低耦合组件接入

- `os/src/arceos_crates.rs`: `axlog` 等 crate 的宿主适配层。

### HAL 语义桥接

- `os/src/hal_bridge/`: `CPU / IRQ / TIME / ADDR / MEM` 的最小语义桥。

### 文件系统迁移路径

- `os/src/fs/mod.rs`: 双后端统一入口。
- `os/src/fs/easy_fs_impl.rs`: easy-fs 后端。
- `os/src/fs/fat_fs_impl.rs`: FAT/fatfs 后端。
- `os/src/fs/block_adapter.rs`: 块设备桥接层。

## 常用命令

```bash
cd os
make check-main OFFLINE=1
make check-axfs OFFLINE=1
make check-all-bridge OFFLINE=1
```

说明：

- `check-main` 是主线实验总回归，覆盖 `crate-axlog`、`crate-guard`、`crate-alloc`、`hal-model`、`loader-mini`、`user-mini`、`user-mini BRIDGE_PROC=yield`、`runtime-model`。
- `check-axfs` 是文件系统迁移专项回归，覆盖 `fs-axfs FS_BACKEND=axfs`、`loader-mini FS_BACKEND=axfs`、`user-mini FS_BACKEND=axfs`、`user-mini BRIDGE_PROC=yield FS_BACKEND=axfs`。
- `check-all-bridge` 会把这两组全部跑一遍。
- 看到某一项最后打印 `ALL CHECKS PASSED`，表示该项实验的构建、启动、运行和输出校验都已通过。

更详细的学生说明见 `student/README.md`，教师讲法见 `teacher/README.md`。
