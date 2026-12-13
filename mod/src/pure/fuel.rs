//! Furnace fuel declarations applied to item default components on load.
use std::collections::BTreeMap;
use std::sync::{Mutex, OnceLock};

static FUELS: OnceLock<Mutex<BTreeMap<String, u32>>> = OnceLock::new();
static COMPOST: OnceLock<Mutex<BTreeMap<String, f32>>> = OnceLock::new();

/// Last registration of an item wins. Register before the item-default load.
pub fn register(item: impl Into<String>, ticks: u32) {
    FUELS.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner())
        .insert(item.into(), ticks);
}

pub fn ticks(item: &str) -> Option<u32> {
    FUELS.get()?.lock().unwrap_or_else(|e| e.into_inner()).get(item).copied()
}

/// Register an item compost chance. Non-finite or out-of-range chances are refused.
pub fn register_compost(item: impl Into<String>, chance: f32) -> Result<(), &'static str> {
    if !chance.is_finite() || !(0.0..=1.0).contains(&chance) {
        return Err("compost chance must be finite and between 0 and 1");
    }
    COMPOST.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner())
        .insert(item.into(), chance);
    Ok(())
}

pub fn compost_chance(item: &str) -> Option<f32> {
    COMPOST.get()?.lock().unwrap_or_else(|e| e.into_inner()).get(item).copied()
}

/// Context-int provider for one possible layer, including Java's first-layer rule.
pub fn compost_layers(chance: f32) -> String {
    let trial = format!(r#"{{"type":"minecraft:binomial","n":1,"p":{chance}}}"#);
    if chance > 0.0 {
        format!(r#"{{"type":"minecraft:conditional","condition":{{"condition":"minecraft:block_state_property","block":"minecraft:composter","properties":{{"level":"0"}}}},"on_true":1,"on_false":{trial}}}"#)
    } else {
        trial
    }
}
