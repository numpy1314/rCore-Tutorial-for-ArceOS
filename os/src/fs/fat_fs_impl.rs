use super::{File, OpenFlags};
use crate::mm::UserBuffer;
use crate::sync::UPSafeCell;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;
use fatfs::{FileSystem, FsOptions, LossyOemCpConverter, NullTimeProvider};
use fatfs::{IoBase, Read, Seek, SeekFrom, Write};

const BLOCK_SIZE: usize = 512;

type FatFs = FileSystem<FatDisk, NullTimeProvider, LossyOemCpConverter>;

/// Opened inode wrapper served by the FAT backend.
pub struct FatFsInode {
    readable: bool,
    writable: bool,
    inner: UPSafeCell<FatFsInodeInner>,
}

struct FatFsInodeInner {
    offset: usize,
    path: String,
}

impl FatFsInode {
    /// Creates a new opened inode wrapper.
    pub fn new(readable: bool, writable: bool, path: String) -> Self {
        Self {
            readable,
            writable,
            inner: unsafe { UPSafeCell::new(FatFsInodeInner { offset: 0, path }) },
        }
    }

    /// Reads the whole inode content into memory.
    pub fn read_all(&self) -> Vec<u8> {
        let mut inner = self.inner.exclusive_access();
        let fs = open_fs();
        let root = fs.root_dir();
        let mut file = root
            .open_file(inner.path.as_str())
            .expect("fatfs read_all open");
        file.seek(SeekFrom::Start(inner.offset as u64))
            .expect("fatfs read_all seek");
        let mut buf = [0u8; BLOCK_SIZE];
        let mut data = Vec::new();
        loop {
            let len = file.read(&mut buf).expect("fatfs read_all read");
            if len == 0 {
                break;
            }
            inner.offset += len;
            data.extend_from_slice(&buf[..len]);
        }
        data
    }
}

struct FatDisk {
    block_id: u64,
    offset: usize,
    dev: Arc<dyn easy_fs::BlockDevice>,
}

impl FatDisk {
    fn new() -> Self {
        Self {
            block_id: 0,
            offset: 0,
            dev: super::block_adapter::easy_fs_block_device(),
        }
    }

    fn size(&self) -> u64 {
        16 * 2048 * BLOCK_SIZE as u64
    }

    fn position(&self) -> u64 {
        self.block_id * BLOCK_SIZE as u64 + self.offset as u64
    }

    fn set_position(&mut self, pos: u64) {
        self.block_id = pos / BLOCK_SIZE as u64;
        self.offset = pos as usize % BLOCK_SIZE;
    }

    fn read_one(&mut self, buf: &mut [u8]) -> Result<usize, ()> {
        let read_size = if self.offset == 0 && buf.len() >= BLOCK_SIZE {
            self.dev
                .read_block(self.block_id as usize, &mut buf[..BLOCK_SIZE]);
            self.block_id += 1;
            BLOCK_SIZE
        } else {
            let mut data = [0u8; BLOCK_SIZE];
            let start = self.offset;
            let count = buf.len().min(BLOCK_SIZE - self.offset);
            self.dev.read_block(self.block_id as usize, &mut data);
            buf[..count].copy_from_slice(&data[start..start + count]);
            self.offset += count;
            if self.offset >= BLOCK_SIZE {
                self.block_id += 1;
                self.offset -= BLOCK_SIZE;
            }
            count
        };
        Ok(read_size)
    }

    fn write_one(&mut self, buf: &[u8]) -> Result<usize, ()> {
        let write_size = if self.offset == 0 && buf.len() >= BLOCK_SIZE {
            self.dev
                .write_block(self.block_id as usize, &buf[..BLOCK_SIZE]);
            self.block_id += 1;
            BLOCK_SIZE
        } else {
            let mut data = [0u8; BLOCK_SIZE];
            let start = self.offset;
            let count = buf.len().min(BLOCK_SIZE - self.offset);
            self.dev.read_block(self.block_id as usize, &mut data);
            data[start..start + count].copy_from_slice(&buf[..count]);
            self.dev.write_block(self.block_id as usize, &data);
            self.offset += count;
            if self.offset >= BLOCK_SIZE {
                self.block_id += 1;
                self.offset -= BLOCK_SIZE;
            }
            count
        };
        Ok(write_size)
    }
}

fn open_fs() -> FatFs {
    FileSystem::new(FatDisk::new(), FsOptions::new()).expect("failed to open FAT filesystem")
}

/// Snapshots the current application list from the FAT root directory.
pub fn list_apps_snapshot() -> Vec<String> {
    let fs = open_fs();
    let root = fs.root_dir();
    let mut apps = Vec::new();
    for entry in root.iter() {
        let entry = entry.expect("fatfs iter entry");
        if entry.is_file() {
            apps.push(entry.file_name());
        }
    }
    apps
}

/// Opens a file from the current FAT backend.
pub fn open_file(name: &str, flags: OpenFlags) -> Option<FatFsInode> {
    trace!(
        "kernel: open_file(fatfs): name = {}, flags = {:?}",
        name,
        flags
    );
    let (readable, writable) = flags.read_write();
    let fs = open_fs();
    let root = fs.root_dir();
    let mut file = if flags.contains(OpenFlags::CREATE) {
        root.create_file(name).ok()?
    } else {
        root.open_file(name).ok()?
    };
    if flags.contains(OpenFlags::TRUNC) {
        file.seek(SeekFrom::Start(0)).ok()?;
        file.truncate().ok()?;
    }
    Some(FatFsInode::new(readable, writable, String::from(name)))
}

impl File for FatFsInode {
    fn readable(&self) -> bool {
        self.readable
    }

    fn writable(&self) -> bool {
        self.writable
    }

    fn read(&self, mut buf: UserBuffer) -> usize {
        let mut inner = self.inner.exclusive_access();
        let fs = open_fs();
        let root = fs.root_dir();
        let mut file = match root.open_file(inner.path.as_str()) {
            Ok(file) => file,
            Err(_) => return 0,
        };
        if file.seek(SeekFrom::Start(inner.offset as u64)).is_err() {
            return 0;
        }
        let mut total_read_size = 0usize;
        for slice in buf.buffers.iter_mut() {
            match file.read(*slice) {
                Ok(0) => break,
                Ok(read_size) => {
                    inner.offset += read_size;
                    total_read_size += read_size;
                    if read_size < slice.len() {
                        break;
                    }
                }
                Err(_) => break,
            }
        }
        total_read_size
    }

    fn write(&self, buf: UserBuffer) -> usize {
        let mut inner = self.inner.exclusive_access();
        let fs = open_fs();
        let root = fs.root_dir();
        let mut file = match root.create_file(inner.path.as_str()) {
            Ok(file) => file,
            Err(_) => return 0,
        };
        if file.seek(SeekFrom::Start(inner.offset as u64)).is_err() {
            return 0;
        }
        let mut total_write_size = 0usize;
        for slice in buf.buffers.iter() {
            match file.write(*slice) {
                Ok(write_size) => {
                    inner.offset += write_size;
                    total_write_size += write_size;
                    if write_size < slice.len() {
                        break;
                    }
                }
                Err(_) => break,
            }
        }
        let _ = file.flush();
        total_write_size
    }
}

impl IoBase for FatDisk {
    type Error = ();
}

impl Read for FatDisk {
    fn read(&mut self, mut buf: &mut [u8]) -> Result<usize, Self::Error> {
        let mut read_len = 0;
        while !buf.is_empty() {
            match self.read_one(buf) {
                Ok(0) => break,
                Ok(n) => {
                    let tmp = buf;
                    buf = &mut tmp[n..];
                    read_len += n;
                }
                Err(_) => return Err(()),
            }
        }
        Ok(read_len)
    }
}

impl Write for FatDisk {
    fn write(&mut self, mut buf: &[u8]) -> Result<usize, Self::Error> {
        let mut write_len = 0;
        while !buf.is_empty() {
            match self.write_one(buf) {
                Ok(0) => break,
                Ok(n) => {
                    buf = &buf[n..];
                    write_len += n;
                }
                Err(_) => return Err(()),
            }
        }
        Ok(write_len)
    }

    fn flush(&mut self) -> Result<(), Self::Error> {
        Ok(())
    }
}

impl Seek for FatDisk {
    fn seek(&mut self, pos: SeekFrom) -> Result<u64, Self::Error> {
        let size = self.size();
        let new_pos = match pos {
            SeekFrom::Start(pos) => Some(pos),
            SeekFrom::Current(off) => self.position().checked_add_signed(off),
            SeekFrom::End(off) => size.checked_add_signed(off),
        }
        .ok_or(())?;
        self.set_position(new_pos);
        Ok(new_pos)
    }
}
