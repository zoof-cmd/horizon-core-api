//! Provisional spawn eggs: Java eggs target the camp rather than raid types.
use mod_api::{HostSide, InteractionResult, ItemPart, Registrar};

const EGGS: &[(&str, &str)] = &[
    ("amazonchiefegg", "campamazonchief"),
    ("amazonegg", "campamazon"),
    ("amazonspearmanegg", "campamazonspearman"),
    ("barbarcheregg", "camparcherbarbarian"),
    ("barbarianegg", "campbarbarian"),
    ("barbchiefegg", "campchiefbarbarian"),
    ("drownedpiratearcheregg", "campdrownedarcherpirate"),
    ("drownedpiratecaptainegg", "campdrownedchiefpirate"),
    ("drownedpirateegg", "campdrownedpirate"),
    ("mummyarcheregg", "camparchermummy"),
    ("mummyegg", "campmummy"),
    ("norsemenarcheregg", "campnorsemenarcher"),
    ("norsemenchiefegg", "campnorsemenchief"),
    ("pharaoegg", "camppharao"),
    ("piratearcheregg", "camparcherpirate"),
    ("piratecaptainegg", "campchiefpirate"),
    ("pirateegg", "camppirate"),
    ("shieldmaidenegg", "campshieldmaiden"),
];

struct RaiderEgg(&'static str);

#[mod_api::horizon_part]
impl ItemPart for RaiderEgg {
    fn use_on(&self, host: HostSide<'_>, event: &mut mod_api::UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else { return Some(InteractionResult::Success) };
        let Some(player) = host.player(event.player) else { return Some(InteractionResult::Fail) };
        let Some(level) = player.entity().level(host) else { return Some(InteractionResult::Fail) };
        let Some(living) = host.living(player.entity()) else { return Some(InteractionResult::Fail) };
        let Some(creative) = player.game_mode(host).map(|mode| mode == mod_api::GameMode::Creative) else {
            return Some(InteractionResult::Fail);
        };
        let pos = [
            f64::from(event.pos[0]) + f64::from(event.face[0]) + 0.5,
            f64::from(event.pos[1]) + f64::from(event.face[1]),
            f64::from(event.pos[2]) + f64::from(event.face[2]) + 0.5,
        ];
        let kind = format!("minecolonies:{}", self.0);
        let Some(mob) = level.spawn_mob(host, &kind, pos, mod_api::SpawnReason::SpawnItemUse) else {
            return Some(InteractionResult::Fail);
        };
        if !creative {
            let mut rest = event.stack.clone();
            let remaining = if rest.count() <= 1 { None } else {
                if rest.set_count(rest.count() - 1).is_err() {
                    mob.discard(host);
                    return Some(InteractionResult::Fail);
                }
                Some(rest)
            };
            if !matches!(living.set_hand_item(host, event.hand, remaining), Ok(true)) {
                mob.discard(host);
                return Some(InteractionResult::Fail);
            }
        }
        Some(InteractionResult::Success)
    }
}

pub(super) fn register(registrar: &mut dyn Registrar) {
    for &(egg, mob) in EGGS {
        let key = registrar.item_key(&format!("minecolonies:{egg}"));
        registrar.item_part(key, RaiderEgg(mob));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn eggs_have_distinct_camp_types() {
        let mut eggs = std::collections::BTreeSet::new();
        let mut mobs = std::collections::BTreeSet::new();
        for (egg, mob) in EGGS {
            assert!(eggs.insert(*egg));
            assert!(mobs.insert(*mob));
            assert!(mob.starts_with("camp"));
        }
        assert_eq!(eggs.len(), 18);
    }
}
