//! Land-horde entity creation. The caller supplies a validated spawn point.
use minecolonies_colony::raids::Horde;
use mod_api::{AttachmentCodec, AttachmentError, AttachmentType, Compound, EntityRef, Holder, LevelRef, ServerHost, Tag};

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct RaiderLink {
    pub colony: i32,
    pub event: i32,
}

fn encode(link: &RaiderLink) -> Result<Compound, AttachmentError> {
    Ok([("colony".into(), Tag::Int(link.colony)), ("event".into(), Tag::Int(link.event))].into())
}

fn decode(data: &Compound) -> Result<RaiderLink, AttachmentError> {
    let (Some(Tag::Int(colony)), Some(Tag::Int(event))) =
        (data.get(&"colony".into()), data.get(&"event".into())) else { return Err(AttachmentError::Decode) };
    Ok(RaiderLink { colony: *colony, event: *event })
}

static LINK: AttachmentType<RaiderLink> = AttachmentType {
    namespace: "minecolonies", name: "raid_member", default: || RaiderLink { colony: 0, event: 0 },
    codec: Some(AttachmentCodec { encode, decode }), copy_on_death: false, sync: false,
};

pub(crate) fn link(host: &mut dyn ServerHost, entity: EntityRef) -> Option<RaiderLink> {
    LINK.get_existing(host, Holder::Entity(entity.id())).ok().flatten()
}

/// Java `getNormalRaiderType`, `getBossRaiderType`, `getArcherRaiderType`.
fn land_types(event: &str) -> Option<[&'static str; 3]> {
    Some(match event.strip_prefix("minecolonies:").unwrap_or(event) {
        "barbarian_raid" => ["minecolonies:barbarian", "minecolonies:chiefbarbarian", "minecolonies:archerbarbarian"],
        "amazon_raid" => ["minecolonies:amazonspearman", "minecolonies:amazonchief", "minecolonies:amazon"],
        "egyptian_raid" => ["minecolonies:mummy", "minecolonies:pharao", "minecolonies:archermummy"],
        "norsemen_raid" => ["minecolonies:shieldmaiden", "minecolonies:norsemenchief", "minecolonies:norsemenarcher"],
        "pirate_ground_raid" => ["minecolonies:pirate", "minecolonies:chiefpirate", "minecolonies:archerpirate"],
        _ => return None,
    })
}

/// Spawn and link a land horde. A failed spawn is rolled back rather than
/// leaving an untracked partial raid. This is not yet the event scheduler.
pub(crate) fn spawn_horde(
    host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], colony: i32, event: i32,
    event_type: &str, amount: i32, raid_level: i32, difficulty: f64,
) -> Result<Vec<EntityRef>, &'static str> {
    if colony <= 0 || event < 0 || !(1..=512).contains(&amount) { return Err("invalid raid"); }
    let types = land_types(event_type).ok_or("unsupported raid type")?;
    let horde = Horde::new(amount);
    let mut spawned = Vec::new();
    let result = (|| {
        for (kind, count) in types.into_iter().zip([horde.raiders, horde.bosses, horde.archers]) {
            let stats = crate::raider_stats::raid_stats(kind, raid_level, difficulty).ok_or("unknown raider")?;
            for _ in 0..count {
                let entity = level.spawn_mob(host, kind,
                    [f64::from(pos[0]) + 0.5, f64::from(pos[1]), f64::from(pos[2]) + 0.5],
                    mod_api::SpawnReason::Event).ok_or("raider spawn failed")?;
                spawned.push(entity);
                LINK.set(host, Holder::Entity(entity.id()), RaiderLink { colony, event })
                    .map_err(|_| "raider link failed")?;
                let living = host.living(entity).ok_or("raider is not living")?;
                for (name, value) in [
                    ("minecraft:max_health", stats.health), ("minecraft:armor", stats.armor),
                    ("minecraft:movement_speed", stats.movement_speed), ("minecraft:follow_range", stats.follow_range),
                    ("minecraft:attack_damage", stats.damage),
                ] {
                    if !living.set_attribute_base(host, name, value) { return Err("raider attribute failed"); }
                }
                if !living.set_health(host, stats.health as f32) { return Err("raider health failed"); }
            }
        }
        Ok(())
    })();
    if let Err(error) = result {
        for entity in spawned { let _ = entity.discard(host); }
        return Err(error);
    }
    Ok(spawned)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn land_horde_types_and_order_match_java() {
        assert_eq!(land_types("minecolonies:amazon_raid"), Some([
            "minecolonies:amazonspearman", "minecolonies:amazonchief", "minecolonies:amazon",
        ]));
        assert_eq!(land_types("pirate_raid"), None);
        assert_eq!(land_types("drowned_pirate_raid"), None);
        assert_eq!(Horde::new(10).raiders, 6);
        let saved = encode(&RaiderLink { colony: 12, event: 7 }).unwrap();
        assert_eq!(decode(&saved).unwrap(), RaiderLink { colony: 12, event: 7 });
    }
}
