use horizon_core_api::fabric::ItemGroupEvents;
use mod_api::{Item, ItemsEvent, Registrar};

// ModItems.java 1.0.0, in its creative-tab order. All items have maxCount(1).
pub const IDS: [&str; 9] = [
    "mcfriend:wand",
    "mcfriend:marker",
    "mcfriend:gauge",
    "mcfriend:chisel",
    "mcfriend:call",
    "mcfriend:exit",
    "mcfriend:recorder",
    "mcfriend:stamp",
    "mcfriend:frame",
];

pub fn register(event: &mut ItemsEvent<'_>) {
    for id in IDS {
        // TODO: group-specific item behaviour; stick is a temporary declaration template.
        let mut item = Item::new(id, "minecraft:stick");
        item.max_stack_size = Some(1);
        event.items.push(item);
    }
}

pub fn register_tab(registrar: &mut dyn Registrar) {
    let keys: Vec<_> = IDS.iter().map(|id| registrar.item_key(id)).collect();
    ItemGroupEvents::modify_entries_event("minecraft:tools_and_utilities").register_entries(
        move |entries| {
            for &key in &keys {
                entries.add(key);
            }
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn original_tools_are_unique_and_ordered() {
        assert_eq!(IDS.len(), 9);
        assert_eq!(IDS[0], "mcfriend:wand");
        assert_eq!(IDS[8], "mcfriend:frame");
        assert_eq!(
            IDS.iter().collect::<std::collections::HashSet<_>>().len(),
            IDS.len()
        );
    }
}
