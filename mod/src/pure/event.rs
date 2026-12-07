//! Fabric-style events: one listener list per event, called in registration order.
//!
//! A listener is an `Arc<L>` where `L` is the event's callback type (a `dyn Fn(..)`). Dispatch takes a
//! snapshot of the list and calls it with no lock held, so a listener may register another listener
//! (it is called from the next dispatch on) and a panicking listener cannot poison later dispatches.

use std::sync::{Arc, Mutex, MutexGuard};

/// One event: the counterpart of Fabric's `Event<T>`.
pub struct Event<L: ?Sized> {
    listeners: Mutex<Vec<Arc<L>>>,
}

impl<L: ?Sized> Event<L> {
    /// An event with no listeners, usable in a `static`.
    pub const fn new() -> Self {
        Self { listeners: Mutex::new(Vec::new()) }
    }

    fn lock(&self) -> MutexGuard<'_, Vec<Arc<L>>> {
        // A panic while the lock is held cannot leave the list half-written (push and clone only),
        // so a poisoned lock is safe to reuse.
        self.listeners.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Adds a listener after the ones already registered.
    pub fn register_arc(&self, listener: Arc<L>) {
        self.lock().push(listener);
    }

    /// The listeners at this moment, in registration order.
    pub fn listeners(&self) -> Vec<Arc<L>> {
        self.lock().clone()
    }

    /// Calls a snapshot in registration order until one listener handles the action.
    pub fn any_listener(&self, mut handled: impl FnMut(&L) -> bool) -> bool {
        self.listeners().iter().any(|listener| handled(listener))
    }

    /// Whether nothing listens: callers can skip building the callback's arguments.
    pub fn is_empty(&self) -> bool {
        self.lock().is_empty()
    }
}

impl<L: ?Sized> Default for Event<L> {
    fn default() -> Self {
        Self::new()
    }
}
