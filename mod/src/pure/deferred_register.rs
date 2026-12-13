//! Compatibility constructor for the original one-argument API.
use super::registry::{self, RegistryKey};

pub struct DeferredRegister<T> {
    pub(crate) inner: registry::DeferredRegister<T>,
}

impl<T> DeferredRegister<T> {
    pub fn create(namespace: impl Into<String>) -> Self {
        Self { inner: registry::DeferredRegister::create(RegistryKey::new("declaration"), namespace) }
    }

    pub fn register(&mut self, name: &str, factory: impl Fn(&str) -> T + Send + Sync + 'static) -> Result<(), &'static str> {
        self.inner.register(name, factory).map(drop)
    }

    /// Construct declarations in registration order for the consumer's SDK event.
    pub fn declarations(&self) -> Vec<T> {
        self.inner.declarations()
    }
}
