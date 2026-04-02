# rCore-Tutorial-Code

## Code

- [Soure Code of labs](https://github.com/LearningOS/rCore-Tutorial-Code)

## Documents

- Concise Manual: [rCore-Tutorial-Guide](https://LearningOS.github.io/rCore-Tutorial-Guide/)

- Detail Book [rCore-Tutorial-Book-v3](https://rcore-os.github.io/rCore-Tutorial-Book-v3/)

- Transition experiments on top of the original rCore code: [bridge-README.md](./bridge-README.md)

## Bridge Labs — 从 rCore 到 ArceOS 的过渡实验

> **分支**: `bridge-labs`
> 依赖 `oscamp` 作为 git submodule（已内嵌在本仓库）。

### 快速开始

```bash
# 1. clone 本仓库（含 submodule）
git clone --recurse-submodules https://github.com/<your-org>/rCore-Tutorial-Code.git
cd rCore-Tutorial-Code
git checkout bridge-labs

# 2. 如果已 clone 但忘了 --recurse-submodules
git submodule update --init --recursive

# 3. 运行某个 bridge lab（以 alloc 为例）
cd os
make run BRIDGE=alloc

# 4. 一键构建 + 运行 + 验证
make check BRIDGE=alloc    # alloc / guard / loader / user-hello / user-yield
```

### 实验列表

| 命令 | 内容 |
|------|------|
| `make check BRIDGE=alloc`     | 在 GlobalPage 上实现 BumpArena，观察 TLSF 碎片行为 |
| `make check BRIDGE=guard`     | rdcycle 开销测量，嵌套 IrqSave SIE 验证 |
| `make check BRIDGE=loader`    | 手工解析 ELF PT_LOAD，cross-validate stack_base |
| `make check BRIDGE=user-hello`| 进程生命周期追踪，fd-breakdown，时间戳事件 |
| `make check BRIDGE=user-yield`| yield 时间戳，yield budget，事件跨验证 |

学生作业骨架在 `bridge-student/`，每个目录含 `README.md`、`*_todo.rs` 和 `check_output.sh`。

## OS API docs of rCore Tutorial Code

- [OS API docs of ch1](https://learningos.github.io/rCore-Tutorial-Code/ch1/os/index.html)
  AND [OS API docs of ch2](https://learningos.github.io/rCore-Tutorial-Code/ch2/os/index.html)
- [OS API docs of ch3](https://learningos.github.io/rCore-Tutorial-Code/ch3/os/index.html)
  AND [OS API docs of ch4](https://learningos.github.io/rCore-Tutorial-Code/ch4/os/index.html)
- [OS API docs of ch5](https://learningos.github.io/rCore-Tutorial-Code/ch5/os/index.html)
  AND [OS API docs of ch6](https://learningos.github.io/rCore-Tutorial-Code/ch6/os/index.html)
- [OS API docs of ch7](https://learningos.github.io/rCore-Tutorial-Code/ch7/os/index.html)
  AND [OS API docs of ch8](https://learningos.github.io/rCore-Tutorial-Code/ch8/os/index.html)
- [OS API docs of ch9](https://learningos.github.io/rCore-Tutorial-Code/ch9/os/index.html)

## Related Resources

- [Learning Resource](https://github.com/LearningOS/rust-based-os-comp2025/blob/main/relatedinfo.md)

## Build & Run

```bash
# setup build&run environment first
$ git clone https://github.com/LearningOS/rCore-Tutorial-Code.git
$ cd rCore-Tutorial-Code
$ git clone https://github.com/LearningOS/rCore-Tutorial-Test.git user
$ git checkout ch$ID
$ cd os
# run OS in ch$ID
$ make run
```

If you want to use docker to build and run, you can use the following command:
```bash
# After clone the `rCore-Tutorial-Test` repository to your local machine, you can use the following command to build and run:
$ make build_docker
$ make docker
```

If you experience network issues when accessing foreign resources such as GitHub in Docker, you can follow the following suggestions according to your stage:

- Docker pull:
  1. use proxy: https://docs.docker.com/reference/cli/docker/image/pull/#proxy-configuration

  2. use available domestic source (self-search)

- Docker build: use proxy https://docs.docker.com/engine/cli/proxy/#build-with-a-proxy-configuration

- Docker run: use proxy option, related operations are similar to `Docker build`, can refer to the relevant materials by yourself


Notice: $ID is from [1-9]

## Grading

```bash
# setup build&run environment first
$ git clone https://github.com/LearningOS/rCore-Tutorial-Code.git
$ cd rCore-Tutorial-Code
$ rm -rf ci-user
$ git clone https://github.com/LearningOS/rCore-Tutorial-Checker.git ci-user
$ git clone https://github.com/LearningOS/rCore-Tutorial-Test.git ci-user/user
$ git checkout ch$ID
# check&grade OS in ch$ID with more tests
$ cd ci-user && make test CHAPTER=$ID
```

Notice: $ID is from [3,4,5,6,8]
