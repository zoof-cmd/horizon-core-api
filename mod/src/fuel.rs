//! Furnace fuel declarations applied to item default components on load.
use std::collections::BTreeMap;
use std::sync::{Mutex, OnceLock};

static FUELS: OnceLock<Mutex<BTreeMap<String, u32>>> = OnceLock::new();

/// Last registration of an item wins. Register before the item-default load.
pub fn register(item: impl Into<String>, ticks: u32) {
    FUELS.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner())
        .insert(item.into(), ticks);
}

pub(crate) fn ticks(item: &str) -> Option<u32> {
    FUELS.get()?.lock().unwrap_or_else(|e| e.into_inner()).get(item).copied()
}
