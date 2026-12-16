//! Approximate Java `RaiderMobUtils::setEquipment` for freshly joined mobs.
use mod_api::{EquipmentSlot, RandomSource, ServerHost};

fn weapon(name: &str) -> Option<Option<&'static str>> {
    let name = name.strip_prefix("minecolonies:")?;
    let name = name.strip_prefix("camp").unwrap_or(name);
    Some(match name {
        "barbarian" | "shieldmaiden" | "norsemenchief" => Some("minecraft:stone_axe"),
        "archerbarbarian" | "archerpirate" | "archermummy" | "amazon" |
        "amazonchief" | "norsemenarcher" | "drownedarcherpirate" => Some("minecraft:bow"),
        "chiefbarbarian" => Some("minecolonies:chiefsword"),
        "pirate" | "chiefpirate" | "drownedpirate" | "drownedchiefpirate" =>
            Some("minecolonies:iron_scimitar"),
        "amazonspearman" => Some("minecolonies:spear"),
        "pharao" => Some("minecolonies:pharaoscepter"),
        "mummy" => None,
        _ => return None,
    })
}

pub(crate) fn entity_join(host: &mut dyn ServerHost, event: &mod_api::EntityJoinLevelEvent<'_>) {
    if event.loaded_from_disk || event.dimension != host.dimension() { return; }
    let Some(mainhand) = weapon(event.kind) else { return };
    let Some(entity) = host.entity(event.entity) else { return };
    let Some(living) = host.living(entity) else { return };
    let Some(level) = entity.level(host) else { return };
    if let Some(mob) = host.mob(entity) { let _ = mob.set_persistence_required(host); }
    if let Some(difficulty) = level.difficulty(host).and_then(|value| match value {
        "peaceful" => Some(0), "easy" => Some(1), "normal" => Some(2), "hard" => Some(3),
        _ => None,
    }) {
        if let Some(stats) = crate::raider_stats::camp_stats(event.kind, difficulty) {
            for (key, value) in [
                ("minecraft:max_health", stats.health),
                ("minecraft:armor", stats.armor),
                ("minecraft:movement_speed", stats.movement_speed),
                ("minecraft:follow_range", stats.follow_range),
                ("minecraft:attack_damage", stats.damage),
            ] {
                let _ = living.set_attribute_base(host, key, value);
            }
            let _ = living.set_health(host, stats.health as f32);
        }
    }
    let name = event.kind.strip_prefix("minecolonies:camp")
        .or_else(|| event.kind.strip_prefix("minecolonies:")).unwrap_or("");
    let armor: [Option<&str>; 4] = match name {
        "chiefbarbarian" => [Some("minecraft:chainmail_helmet"), Some("minecraft:chainmail_chestplate"),
            Some("minecraft:chainmail_leggings"), Some("minecraft:chainmail_boots")],
        "chiefpirate" | "drownedchiefpirate" => {
            let second = level.with_random(host, |random| random.next_int_bound(2).ok())
                .flatten().is_some_and(|roll| roll == 1);
            if second {
                [Some("minecolonies:pirate_cap"), Some("minecolonies:pirate_chest"),
                    Some("minecolonies:pirate_legs"), Some("minecolonies:pirate_shoes")]
            } else {
                [Some("minecolonies:pirate_hat"), Some("minecolonies:pirate_top"),
                    Some("minecolonies:pirate_leggins"), Some("minecolonies:pirate_boots")]
            }
        }
        _ => [None; 4],
    };
    for (slot, item) in [
        (EquipmentSlot::MainHand, mainhand),
        (EquipmentSlot::OffHand, None),
        (EquipmentSlot::Head, armor[0]),
        (EquipmentSlot::Chest, armor[1]),
        (EquipmentSlot::Legs, armor[2]),
        (EquipmentSlot::Feet, armor[3]),
    ] {
        let stack = match item {
            Some(id) => {
                let Some(key) = mod_api::Identifier::parse(id).ok().and_then(|id| host.item_key(&id)) else { continue };
                mod_api::ItemStack::new(key, 1)
            }
            None => None,
        };
        let _ = living.set_equipment(host, slot, stack);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn java_weapons_cover_both_raid_and_camp_types() {
        assert_eq!(weapon("minecolonies:campchiefbarbarian"), Some(Some("minecolonies:chiefsword")));
        assert_eq!(weapon("minecolonies:amazonchief"), Some(Some("minecraft:bow")));
        assert_eq!(weapon("minecolonies:camppharao"), Some(Some("minecolonies:pharaoscepter")));
        assert_eq!(weapon("minecolonies:mummy"), Some(None));
        assert_eq!(weapon("minecraft:zombie"), None);
    }
}
