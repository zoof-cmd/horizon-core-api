//! Raid warning stored by `ItemAncientTome.inventoryTick`.
use mod_api::{Compound, HostTransaction, ItemPart, Registrar, Tag};

fn warning_data(will_raid: bool) -> Compound {
    [("raidWillHappen".into(), Tag::Byte(i8::from(will_raid)))].into()
}

struct AncientTome;

#[mod_api::horizon_part]
impl ItemPart for AncientTome {
    fn inventory_tick(&self, host: &mut dyn mod_api::ServerHost, event: &mut mod_api::InventoryTickEvent<'_>) {
        let Some(player) = host.players().acting_player() else { return };
        // TODO(Port) группа 7: read the nearest colony's scheduled raid when
        // RaidManager.next_raid is reconstructed and persisted.
        let will_raid = false;
        let mut components = event.stack.components().map(|c| c.as_nbt().clone()).unwrap_or_default();
        components.insert("minecraft:custom_data".into(), Tag::Compound(warning_data(will_raid)));
        components.insert("minecraft:enchantment_glint_override".into(), Tag::Byte(i8::from(will_raid)));
        let mut replacement = event.stack.clone();
        if replacement.set_components(components).is_err() || replacement == *event.stack { return; }
        let place = mod_api::ItemPlace::PlayerSlot { player: player.uuid(), slot: event.slot };
        let _ = host.transaction(|host, tx| -> Result<(), ()> {
            if place.edit(host, tx, |stack| *stack = replacement) { Ok(()) } else { Err(()) }
        });
        // TODO(Library) horizon-mod-vocab/src/host/items.rs::item_resource_foil:
        // Java isFoil reads the stack NBT immediately, including before the first inventory tick.
    }
}

pub(super) fn register(registrar: &mut dyn Registrar) {
    let key = registrar.item_key("minecolonies:ancienttome");
    registrar.item_part(key, AncientTome);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn warning_tag_uses_java_boolean_and_replaces_other_data() {
        assert_eq!(warning_data(true).get(&"raidWillHappen".into()), Some(&Tag::Byte(1)));
        assert_eq!(warning_data(false).get(&"raidWillHappen".into()), Some(&Tag::Byte(0)));
        assert_eq!(warning_data(false).len(), 1);
    }
}
