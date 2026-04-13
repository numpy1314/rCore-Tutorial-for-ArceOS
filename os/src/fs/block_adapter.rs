use crate::drivers::BLOCK_DEVICE;
use alloc::sync::Arc;
use easy_fs::BlockDevice;

/// Common block-device shape used by the bridge filesystem prototype.
pub trait BridgeBlockDevice: Send + Sync {
    /// Returns the backend name exposed by the adapter.
    fn backend_name(&self) -> &'static str;
    /// Returns the logical block size in bytes.
    fn block_size(&self) -> usize;
    /// Reads one logical block into `buf`.
    fn read_block(&self, block_id: usize, buf: &mut [u8]);
    /// Writes one logical block from `buf`.
    fn write_block(&self, block_id: usize, buf: &[u8]);
}

/// Adapter that exposes the existing easy-fs block device through a bridge trait.
pub struct EasyFsBlockAdapter {
    inner: Arc<dyn BlockDevice>,
}

impl EasyFsBlockAdapter {
    /// Creates an adapter over the given easy-fs block device.
    pub fn new(inner: Arc<dyn BlockDevice>) -> Self {
        Self { inner }
    }
}

impl BridgeBlockDevice for EasyFsBlockAdapter {
    fn backend_name(&self) -> &'static str {
        "easy-fs"
    }

    fn block_size(&self) -> usize {
        512
    }

    fn read_block(&self, block_id: usize, buf: &mut [u8]) {
        self.inner.read_block(block_id, buf);
    }

    fn write_block(&self, block_id: usize, buf: &[u8]) {
        self.inner.write_block(block_id, buf);
    }
}

/// Returns the bridge adapter currently used by the filesystem layer.
pub fn bridge_block_device() -> EasyFsBlockAdapter {
    EasyFsBlockAdapter::new(BLOCK_DEVICE.clone())
}

/// Returns the underlying easy-fs block device used by the legacy backend.
pub fn easy_fs_block_device() -> Arc<dyn BlockDevice> {
    BLOCK_DEVICE.clone()
}
