/// The store's files, as the domain reads them.
pub trait StoreFiles {
    fn read(&self, path: &str) -> Option<String>;
}
