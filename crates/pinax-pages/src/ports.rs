use pinax_kernel::relpath::RelPath;

pub trait PageUniverse {
    fn files(&self) -> Vec<RelPath>;
}

#[cfg(any(test, feature = "testing"))]
pub use memory::MemoryUniverse;

#[cfg(any(test, feature = "testing"))]
mod memory {
    use super::{PageUniverse, RelPath};

    #[derive(Clone, Debug, Default)]
    pub struct MemoryUniverse(pub Vec<RelPath>);

    impl PageUniverse for MemoryUniverse {
        fn files(&self) -> Vec<RelPath> {
            self.0.clone()
        }
    }
}
