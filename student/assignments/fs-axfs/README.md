# fs-axfs 实验

## 目标

理解当前 `easy-fs -> axfs` 迁移为什么要先经过“块设备适配层 + 后端切换口径”，而不是直接把整个文件系统实现一次性替换掉。

本实验关注：

- `FS_BACKEND` 的配置口径
- `block_adapter` 如何把现有块设备抽象成桥接接口
- 为什么当前 `FS_BACKEND=axfs` 会落到 FAT 镜像与 `fatfs` 读写路径
- 同一 inode 的连续写和 `TRUNC` 语义为什么要先验证

## 学生任务

### 任务 1: 阅读文件系统桥接层

阅读：

- `os/src/fs/mod.rs`
- `os/src/fs/block_adapter.rs`
- `os/src/fs/easy_fs_impl.rs`

回答：

1. `configured_backend()` 和 `active_backend()` 为什么要分开
2. `BridgeBlockDevice` 这一层解决的核心耦合点是什么
3. 为什么当前阶段 `active_backend()` 返回 `fatfs` 而不是完整 `axfs` 模块

### 任务 2: 观察迁移原型输出

运行：

```bash
cd os && make run BRIDGE=fs-axfs FS_BACKEND=axfs
```

回答：

1. `configured_backend=axfs` 与 `active_backend=fatfs` 分别表示什么
2. 为什么 `block_size` 先验证 512 字节
3. `bridge_axfs_note` 的第一次读回结果说明了什么
4. `trunc-readback` 为什么能证明 `TRUNC` 语义已经接到 FAT 后端

## 验收标准

```bash
cd os && make run BRIDGE=fs-axfs FS_BACKEND=axfs 2>&1 | tee /tmp/fs_axfs.log
../student/assignments/fs-axfs/check_output.sh /tmp/fs_axfs.log
```
