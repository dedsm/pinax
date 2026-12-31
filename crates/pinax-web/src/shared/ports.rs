pub trait Secrets {
    fn unguessable(&self) -> Result<[u8; 32], String>;
}

pub type Tell = Box<dyn Fn() + Send + Sync>;

pub trait StoreChanges {
    fn follow(&mut self, changed: Tell) -> Result<(), String>;
}

#[cfg(any(test, feature = "testing"))]
#[derive(Default)]
pub struct CountedSecrets(std::cell::Cell<u8>);

#[cfg(any(test, feature = "testing"))]
impl Secrets for CountedSecrets {
    fn unguessable(&self) -> Result<[u8; 32], String> {
        self.0.set(self.0.get() + 1);
        Ok([self.0.get(); 32])
    }
}
