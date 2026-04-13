//! File trait & inode(dir, file, pipe, stdin, stdout)

mod block_adapter;
mod easy_fs_impl;
mod fat_fs_impl;
mod pipe;
mod stdio;

use self::block_adapter::BridgeBlockDevice;
use crate::mm::UserBuffer;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;

const FS_BACKEND_VAR: Option<&str> = option_env!("RCORE_FS_BACKEND");

/// Returns the filesystem backend selected by the build environment.
pub fn configured_backend() -> &'static str {
    FS_BACKEND_VAR
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .unwrap_or("easyfs")
}

/// Returns the backend that is actually serving requests in the current build.
pub fn active_backend() -> &'static str {
    match configured_backend() {
        "axfs" => "fatfs",
        _ => "easyfs",
    }
}

/// Returns the block backend name exposed through the bridge adapter.
pub fn block_backend_name() -> &'static str {
    block_adapter::bridge_block_device().backend_name()
}

/// Returns the logical block size of the current backend.
pub fn block_size() -> usize {
    block_adapter::bridge_block_device().block_size()
}

/// Reads one logical block from the current filesystem backend.
pub fn read_block(block_id: usize, buf: &mut [u8]) {
    block_adapter::bridge_block_device().read_block(block_id, buf);
}

/// Writes one logical block through the current filesystem backend.
pub fn write_block(block_id: usize, buf: &[u8]) {
    block_adapter::bridge_block_device().write_block(block_id, buf);
}

/// Trait implemented by all file-like kernel objects.
pub trait File: Send + Sync {
    /// Returns whether the file is readable.
    fn readable(&self) -> bool;
    /// Returns whether the file is writable.
    fn writable(&self) -> bool;
    /// Reads data from the file into the given user buffer.
    fn read(&self, buf: UserBuffer) -> usize;
    /// Writes data from the given user buffer into the file.
    fn write(&self, buf: UserBuffer) -> usize;
}

/// The stat of an inode.
#[repr(C)]
#[derive(Debug)]
pub struct Stat {
    /// ID of device containing file.
    pub dev: u64,
    /// Inode number.
    pub ino: u64,
    /// File type and mode.
    pub mode: StatMode,
    /// Number of hard links.
    pub nlink: u32,
    pad: [u64; 7],
}

bitflags! {
    /// The mode bits of an inode.
    pub struct StatMode: u32 {
        /// Null mode.
        const NULL  = 0;
        /// Directory.
        const DIR   = 0o040000;
        /// Ordinary regular file.
        const FILE  = 0o100000;
    }
}

bitflags! {
    /// Flags passed to `open_file`.
    pub struct OpenFlags: u32 {
        /// Read-only mode.
        const RDONLY = 0;
        /// Write-only mode.
        const WRONLY = 1 << 0;
        /// Read-write mode.
        const RDWR = 1 << 1;
        /// Create the file if it does not exist.
        const CREATE = 1 << 9;
        /// Truncate the file before use.
        const TRUNC = 1 << 10;
    }
}

impl OpenFlags {
    /// Returns whether the file should be opened readable and writable.
    pub fn read_write(&self) -> (bool, bool) {
        if self.is_empty() {
            (true, false)
        } else if self.contains(Self::WRONLY) {
            (false, true)
        } else {
            (true, true)
        }
    }
}

/// Backend-neutral opened inode wrapper.
pub enum OSInode {
    /// File handle served by the legacy easy-fs backend.
    Easy(easy_fs_impl::EasyFsInode),
    /// File handle served by the FAT backend used by the axfs migration path.
    Fat(fat_fs_impl::FatFsInode),
}

impl OSInode {
    /// Reads the whole file content into memory.
    pub fn read_all(&self) -> Vec<u8> {
        match self {
            Self::Easy(inode) => inode.read_all(),
            Self::Fat(inode) => inode.read_all(),
        }
    }
}

impl File for OSInode {
    fn readable(&self) -> bool {
        match self {
            Self::Easy(inode) => inode.readable(),
            Self::Fat(inode) => inode.readable(),
        }
    }

    fn writable(&self) -> bool {
        match self {
            Self::Easy(inode) => inode.writable(),
            Self::Fat(inode) => inode.writable(),
        }
    }

    fn read(&self, buf: UserBuffer) -> usize {
        match self {
            Self::Easy(inode) => inode.read(buf),
            Self::Fat(inode) => inode.read(buf),
        }
    }

    fn write(&self, buf: UserBuffer) -> usize {
        match self {
            Self::Easy(inode) => inode.write(buf),
            Self::Fat(inode) => inode.write(buf),
        }
    }
}

/// Snapshots all application names from the root directory.
pub fn list_apps_snapshot() -> Vec<String> {
    let mut apps = match configured_backend() {
        "axfs" => fat_fs_impl::list_apps_snapshot(),
        _ => easy_fs_impl::list_apps_snapshot(),
    };
    apps.sort_unstable();
    apps
}

/// Lists all applications in the root directory.
pub fn list_apps() {
    println!("/**** APPS ****");
    for app in list_apps_snapshot() {
        println!("{}", app);
    }
    println!("**************/");
}

/// Opens a file from the selected backend.
pub fn open_file(name: &str, flags: OpenFlags) -> Option<Arc<OSInode>> {
    match configured_backend() {
        "axfs" => fat_fs_impl::open_file(name, flags).map(|inode| Arc::new(OSInode::Fat(inode))),
        _ => easy_fs_impl::open_file(name, flags).map(|inode| Arc::new(OSInode::Easy(inode))),
    }
}

pub use pipe::{make_pipe, Pipe};
pub use stdio::{Stdin, Stdout};
