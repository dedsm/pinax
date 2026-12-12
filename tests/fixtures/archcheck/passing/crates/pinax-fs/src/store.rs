use pinax_kernel::store::StoreFiles;

/// The store on disk.
pub struct Disk;

impl StoreFiles for Disk {
    fn read(&self, path: &str) -> Option<String> {
        std::fs::read_to_string(path).ok()
    }
}
