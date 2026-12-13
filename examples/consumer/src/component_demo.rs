//! NBT-backed item component fixture, registered through the Core API.
use horizon_core_api::fabric::{DataComponentRegistry, DataComponentType};
use horizon_core_api::client::ITEM_TOOLTIP;
use mod_api::{Tag, Text};
use std::io::Write;

pub static CHARGE: DataComponentType<i32> = DataComponentType::new(
    "hca_consumer:charge",
    |tag| match tag { Tag::Int(value) => Some(*value), _ => None },
    Tag::Int,
);

pub fn register() {
    DataComponentRegistry::EVENT.register(|_, event| event.types.push(CHARGE.id().into()));
    ITEM_TOOLTIP.register(|_, event| {
        if let Some(value) = event.stack.get(&CHARGE) {
            let text = format!("HCA charge: {value}");
            event.lines.push((Text::literal(text.clone()), 0xFFFF_FFFF));
            // Only write when the test has created this marker file.
            if let Ok(mut file) = std::fs::OpenOptions::new().append(true).open("/tmp/hca-component-tooltip") {
                let _ = writeln!(file, "{text}");
            }
        }
    });
}
