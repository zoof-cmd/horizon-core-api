//! OwnerContext — thread-local current owner UUID (for mixin compatibility).
use std::cell::RefCell;
use mod_api::Uuid;

thread_local! {
    static CURRENT_OWNER: RefCell<Option<Uuid>> = const { RefCell::new(None) };
}

/// Get the current owner UUID.
pub fn get() -> Option<Uuid> {
    CURRENT_OWNER.with(|cell| *cell.borrow())
}

/// Set the current owner UUID, returning the previous value.
pub fn set(owner: Option<Uuid>) -> Option<Uuid> {
    CURRENT_OWNER.with(|cell| {
        let prev = *cell.borrow();
        *cell.borrow_mut() = owner;
        prev
    })
}