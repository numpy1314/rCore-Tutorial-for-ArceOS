# Lab 08: fs-axfs

## 目标

- 理解 `easy-fs -> axfs` 迁移为什么先走 FAT 数据路径。
- 理解 `FS_BACKEND=axfs` 当前表示的是迁移口径，而不是完整模块替换。

## 重点代码

- `os/src/fs/mod.rs`
- `os/src/fs/block_adapter.rs`
- `os/src/fs/fat_fs_impl.rs`
- `easy-fs-fuse/src/main.rs`
- `student/assignments/fs-axfs/`

## 建议命令

```bash
cd os
make check BRIDGE=fs-axfs FS_BACKEND=axfs OFFLINE=1
make check BRIDGE=loader-mini FS_BACKEND=axfs OFFLINE=1
make check BRIDGE=user-mini FS_BACKEND=axfs OFFLINE=1
```

## 建议观察

1. `configured_backend=axfs` 与 `active_backend=fatfs` 各表示什么。
2. 为什么要先验证真实读写、连续写和 `TRUNC` 语义。
3. 为什么 FAT 数据路径已经具有明确的教学和工程价值。
