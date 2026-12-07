//! Publish one complete catalog after all enabled packs have been read and validated.
use std::sync::{Arc, RwLock};

/// Readers keep the same generation for the duration of a query, even across reload.
pub struct Catalog<T>(RwLock<Arc<T>>);

impl<T> Catalog<T> {
    pub fn new(initial: T) -> Self {
        Self(RwLock::new(Arc::new(initial)))
    }

    pub fn snapshot(&self) -> Arc<T> {
        self.0.read().unwrap_or_else(|e| e.into_inner()).clone()
    }

    /// Build without holding the publication lock. On error existing readers and new
    /// readers alike keep the previous catalog. Call from the reload's apply phase.
    pub fn reload<E>(&self, build: impl FnOnce() -> Result<T, E>) -> Result<(), E> {
        let next = Arc::new(build()?);
        let old = std::mem::replace(&mut *self.0.write().unwrap_or_else(|e| e.into_inner()), next);
        drop(old);
        Ok(())
    }
}
