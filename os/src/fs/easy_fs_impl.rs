use super::{File, OpenFlags};
use crate::mm::UserBuffer;
use crate::sync::UPSafeCell;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;
use easy_fs::{EasyFileSystem, Inode};
use lazy_static::*;

/// Inode wrapper used by the current easy-fs backend.
pub struct EasyFsInode {
    readable: bool,
    writable: bool,
    inner: UPSafeCell<EasyFsInodeInner>,
}

struct EasyFsInodeInner {
    offset: usize,
    inode: Arc<Inode>,
}

impl EasyFsInode {
    /// Creates a new opened inode wrapper.
    pub fn new(readable: bool, writable: bool, inode: Arc<Inode>) -> Self {
        trace!("kernel: EasyFsInode::new");
        Self {
            readable,
            writable,
            inner: unsafe { UPSafeCell::new(EasyFsInodeInner { offset: 0, inode }) },
        }
    }

    /// Reads the whole inode content into memory.
    pub fn read_all(&self) -> Vec<u8> {
        trace!("kernel: EasyFsInode::read_all");
        let mut inner = self.inner.exclusive_access();
        let mut buffer: Vec<u8> = Vec::with_capacity(512);
        buffer.resize(512, 0);
        let mut data: Vec<u8> = Vec::new();
        loop {
            let len = inner.inode.read_at(inner.offset, &mut buffer);
            if len == 0 {
                break;
            }
            inner.offset += len;
            data.extend_from_slice(&buffer[..len]);
        }
        data
    }
}

lazy_static! {
    static ref ROOT_INODE: Arc<Inode> = {
        let efs = EasyFileSystem::open(super::block_adapter::easy_fs_block_device());
        Arc::new(EasyFileSystem::root_inode(&efs))
    };
}

/// Snapshots the current application list from the root directory.
pub fn list_apps_snapshot() -> Vec<String> {
    ROOT_INODE
        .ls()
        .into_iter()
        .map(String::from)
        .collect::<Vec<_>>()
}

/// Opens a file from the current easy-fs backend.
pub fn open_file(name: &str, flags: OpenFlags) -> Option<EasyFsInode> {
    trace!(
        "kernel: open_file(easyfs): name = {}, flags = {:?}",
        name,
        flags
    );
    let (readable, writable) = flags.read_write();
    if flags.contains(OpenFlags::CREATE) {
        if let Some(inode) = ROOT_INODE.find(name) {
            if flags.contains(OpenFlags::TRUNC) {
                inode.clear();
            }
            Some(EasyFsInode::new(readable, writable, inode))
        } else {
            ROOT_INODE
                .create(name)
                .map(|inode| EasyFsInode::new(readable, writable, inode))
        }
    } else {
        ROOT_INODE.find(name).map(|inode| {
            if flags.contains(OpenFlags::TRUNC) {
                inode.clear();
            }
            EasyFsInode::new(readable, writable, inode)
        })
    }
}

impl File for EasyFsInode {
    fn readable(&self) -> bool {
        self.readable
    }

    fn writable(&self) -> bool {
        self.writable
    }

    fn read(&self, mut buf: UserBuffer) -> usize {
        trace!("kernel: EasyFsInode::read");
        let mut inner = self.inner.exclusive_access();
        let mut total_read_size = 0usize;
        for slice in buf.buffers.iter_mut() {
            let read_size = inner.inode.read_at(inner.offset, *slice);
            if read_size == 0 {
                break;
            }
            inner.offset += read_size;
            total_read_size += read_size;
        }
        total_read_size
    }

    fn write(&self, buf: UserBuffer) -> usize {
        trace!("kernel: EasyFsInode::write");
        let mut inner = self.inner.exclusive_access();
        let mut total_write_size = 0usize;
        for slice in buf.buffers.iter() {
            let write_size = inner.inode.write_at(inner.offset, *slice);
            assert_eq!(write_size, slice.len());
            inner.offset += write_size;
            total_write_size += write_size;
        }
        total_write_size
    }
}
