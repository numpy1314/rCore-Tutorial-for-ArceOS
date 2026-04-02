# Building
TARGET := riscv64gc-unknown-none-elf
MODE := release
KERNEL_ELF := target/$(TARGET)/$(MODE)/os
KERNEL_BIN := $(KERNEL_ELF).bin
DISASM_TMP := target/$(TARGET)/$(MODE)/asm
OFFLINE :=
BRIDGE ?=

ifeq ($(BRIDGE),)
FS_IMG := ../user/target/$(TARGET)/$(MODE)/fs.img
APP_SOURCE_DIR := ../user/src/bin/
APP_TARGET_DIR := ../user/target/$(TARGET)/$(MODE)/
APPS := ../user/src/bin/*
else
FS_IMG := ../bridge-user/target/$(TARGET)/$(MODE)/fs.img
APP_SOURCE_DIR := ../bridge-user/src/bin/
APP_TARGET_DIR := ../bridge-user/target/$(TARGET)/$(MODE)/
APPS := ../bridge-user/src/bin/*
endif

# BOARD
BOARD := qemu
SBI ?= default
BOOTLOADER := $(if $(filter $(SBI),default),default,../bootloader/$(SBI)-$(BOARD).bin)

# Building mode argument
ifeq ($(MODE), release)
	MODE_ARG := --release
endif

# KERNEL ENTRY
KERNEL_ENTRY_PA := 0x80200000

# Binutils
OBJDUMP := rust-objdump --arch-name=riscv64
OBJCOPY := rust-objcopy --binary-architecture=riscv64

CHAPTER ?= $(shell git rev-parse --abbrev-ref HEAD | sed -E 's/ch([0-9])/\1/')
TEST ?= $(CHAPTER)
BASE ?= 1

# Disassembly
DISASM ?= -x

# Run usertests or usershell
TEST ?=

build: env $(KERNEL_BIN) fs-img 

env:
ifeq ($(OFFLINE),)
	(rustup target list | grep "riscv64gc-unknown-none-elf (installed)") || rustup target add $(TARGET)
	cargo install cargo-binutils --locked
	rustup component add rust-src
	rustup component add llvm-tools-preview
endif

$(KERNEL_BIN): kernel
	@$(OBJCOPY) $(KERNEL_ELF) --strip-all -O binary $@

fs-img: $(APPS)
ifeq ($(BRIDGE),)
	@make -C ../user build TEST=$(TEST) CHAPTER=$(CHAPTER) BASE=$(BASE)
else
	@cargo build --manifest-path ../bridge-user/Cargo.toml --target $(TARGET) $(MODE_ARG) --bins
endif
	@rm -f $(FS_IMG)
	@cd ../easy-fs-fuse && cargo run --release -- -s $(APP_SOURCE_DIR) -t $(APP_TARGET_DIR)

kernel:
	@echo Platform: $(BOARD)
	@RCORE_BRIDGE=$(BRIDGE) cargo build $(MODE_ARG)

clean:
	@cargo clean

disasm: kernel
	@$(OBJDUMP) $(DISASM) $(KERNEL_ELF) | less

disasm-vim: kernel
	@$(OBJDUMP) $(DISASM) $(KERNEL_ELF) > $(DISASM_TMP)
	@vim $(DISASM_TMP)
	@rm $(DISASM_TMP)

# -----------------------------------------------------------------------
# Bridge lab automated check
#
# Usage: make check BRIDGE=<lab>
#   e.g. make check BRIDGE=alloc
#        make check BRIDGE=guard
#        make check BRIDGE=loader
#        make check BRIDGE=user-hello
#        make check BRIDGE=user-yield
#
# Builds the kernel, runs QEMU (120-second timeout), captures all output,
# then passes it to the corresponding check_output.sh.
# Exits 0 only when ALL named assertions print PASSED and all required
# output patterns are present.
# -----------------------------------------------------------------------
BRIDGE_CHECK_LOG    := /tmp/bridge_check_$(BRIDGE).log
BRIDGE_CHECK_SCRIPT := ../bridge-student/$(BRIDGE)/check_output.sh

check: build
	@if [ -z "$(BRIDGE)" ]; then \
		echo "ERROR: BRIDGE is not set. Example: make check BRIDGE=alloc" >&2; \
		exit 1; \
	fi
	@if [ ! -f "$(BRIDGE_CHECK_SCRIPT)" ]; then \
		echo "ERROR: check script not found: $(BRIDGE_CHECK_SCRIPT)" >&2; \
		exit 1; \
	fi
	@echo "[bridge-check] Running BRIDGE=$(BRIDGE) — log -> $(BRIDGE_CHECK_LOG)"
	@timeout 120 qemu-system-riscv64 \
		-machine virt \
		-m 128M \
		-nographic \
		-bios $(BOOTLOADER) \
		-kernel $(KERNEL_BIN) \
		-drive file=$(FS_IMG),if=none,format=raw,id=x0 \
		-device virtio-blk-device,drive=x0,bus=virtio-mmio-bus.0 \
		2>&1 | tee $(BRIDGE_CHECK_LOG) ; true
	@echo ""
	@echo "[bridge-check] Validating output..."
	@bash $(BRIDGE_CHECK_SCRIPT) $(BRIDGE_CHECK_LOG)

run: build run-inner

run-inner:
	@qemu-system-riscv64 \
		-machine virt \
		-m 128M \
		-nographic \
		-bios $(BOOTLOADER) \
		-kernel $(KERNEL_BIN) \
		-drive file=$(FS_IMG),if=none,format=raw,id=x0 \
        -device virtio-blk-device,drive=x0,bus=virtio-mmio-bus.0

debug: build
	@tmux new-session -d \
		"qemu-system-riscv64 -machine virt -m 128M -nographic -bios $(BOOTLOADER) -kernel $(KERNEL_BIN) -s -S" && \
		tmux split-window -h "riscv64-unknown-elf-gdb -ex 'file $(KERNEL_ELF)' -ex 'set arch riscv:rv64' -ex 'target remote localhost:1234'" && \
		tmux -2 attach-session -d


gdbserver: build
	@qemu-system-riscv64 -machine virt -m 128M -nographic -bios $(BOOTLOADER) -kernel $(KERNEL_BIN) \
	-drive file=$(FS_IMG),if=none,format=raw,id=x0 \
        -device virtio-blk-device,drive=x0,bus=virtio-mmio-bus.0 \
	-s -S

gdbclient:
	@riscv64-unknown-elf-gdb -ex 'file $(KERNEL_ELF)' -ex 'set arch riscv:rv64' -ex 'target remote localhost:1234'

.PHONY: build env kernel clean disasm disasm-vim run-inner fs-img gdbserver gdbclient check
