//! Java Chief Sword effects on raid mobs.
use mod_api::{ItemPart, Registrar};

const RAIDERS: &[&str] = &[
    "barbarian", "archerbarbarian", "chiefbarbarian",
    "pirate", "archerpirate", "chiefpirate",
    "mummy", "archermummy", "pharao",
    "amazon", "amazonspearman", "amazonchief",
    "shieldmaiden", "norsemenarcher", "norsemenchief",
    "drownedpirate", "drownedarcherpirate", "drownedchiefpirate",
];

fn is_raider(id: &str) -> bool {
    id.strip_prefix("minecolonies:").is_some_and(|name| RAIDERS.contains(&name))
}

fn is_barbarian_raider(id: &str) -> bool {
    matches!(id, "minecolonies:barbarian" | "minecolonies:archerbarbarian" | "minecolonies:chiefbarbarian")
}

fn raid_bounds([min, max]: [[f64; 3]; 2]) -> [[f64; 3]; 2] {
    [min, [max[0] + 60.0, max[1] + 3.0, max[2] + 60.0]]
}

struct ChiefSword;

#[mod_api::horizon_part]
impl ItemPart for ChiefSword {
    fn inventory_tick(&self, host: &mut dyn mod_api::ServerHost, event: &mut mod_api::InventoryTickEvent<'_>) {
        if !event.selected { return; }
        let Some(player) = host.players().acting_player() else { return };
        let Some(level) = player.entity().level(host) else { return };
        let Some(bounds) = player.entity().bounding_box(host) else { return };
        let [min, max] = raid_bounds(bounds);
        let Some(glow) = host.effect_key("minecraft:glowing") else { return };
        let Some(entities) = level.entities_in(host, min, max) else { return };
        for entity in entities {
            // TODO(Library) horizon-mod-vocab/src/host/entities.rs::entity_kind:
            // type IDs cannot identify third-party subclasses of AbstractEntityMinecoloniesRaider.
            if !entity.kind(host).is_some_and(|kind| is_raider(&kind.id(host))) { continue; }
            if let Some(living) = host.living(entity) {
                if living.alive(host) == Some(true) {
                    living.add_effect(host, &mod_api::ActiveEffect::new(glow, 600, 0, false, true, true));
                }
            }
        }
    }

    fn hurt_enemy(&self, host: &mut dyn mod_api::ServerHost, event: &mut mod_api::HurtEnemyEvent<'_>) {
        if !is_barbarian_raider(event.kind) { return; }
        let Some(entity) = host.entity(event.entity) else { return };
        let Some(living) = host.living(entity) else { return };
        let Some(effect) = host.effect_key("minecraft:levitation") else { return };
        living.add_effect(host, &mod_api::ActiveEffect::new(effect, 200, 2, false, true, true));
    }
}

pub(super) fn register(registrar: &mut dyn Registrar) {
    let key = registrar.item_key("minecolonies:chiefsword");
    registrar.item_part(key, ChiefSword);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn java_raiders_exclude_camp_mobs_and_only_barbarians_levitate() {
        assert_eq!(RAIDERS.len(), 18);
        assert!(is_raider("minecolonies:barbarian"));
        assert!(is_raider("minecolonies:amazon"));
        assert!(!is_raider("minecolonies:campbarbarian"));
        assert!(is_barbarian_raider("minecolonies:chiefbarbarian"));
        assert!(!is_barbarian_raider("minecolonies:amazon"));
    }
    #[test]
    fn raid_detection_expands_toward_positive_axes_like_java() {
        assert_eq!(raid_bounds([[1.0, 2.0, 3.0], [2.0, 4.0, 4.0]]),
            [[1.0, 2.0, 3.0], [62.0, 7.0, 64.0]]);
    }
}
