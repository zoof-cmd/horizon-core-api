//! Shift-use of the worker highlighting scroll.
use mod_api::{Compound, HostSide, InteractionResult, RandomSource, Tag, Text};

pub(super) fn position(tag: &Tag) -> Option<[i32; 3]> {
    let Tag::Compound(pos) = tag else { return None };
    match (pos.get(&"x".into()), pos.get(&"y".into()), pos.get(&"z".into())) {
        (Some(Tag::Int(x)), Some(Tag::Int(y)), Some(Tag::Int(z))) => Some([*x, *y, *z]),
        _ => None,
    }
}

fn assigned(colony: &Compound, pos: [i32; 3]) -> Option<Vec<i32>> {
    let Tag::Compound(manager) = colony.get(&"buildingManager".into())? else { return None };
    let Tag::List(buildings) = manager.get(&"buildings".into())? else { return None };
    let mut matching = buildings.iter().filter_map(|entry| match entry {
        Tag::Compound(building) if building.get(&"location".into()).and_then(position) == Some(pos) => Some(building),
        _ => None,
    });
    let building = matching.next()?;
    if matching.next().is_some() { return None; }
    let Tag::String(kind) = building.get(&"type".into())? else { return None };
    let registry = minecolonies_colony::buildings::BuildingRegistry::minecolonies();
    let definition = registry.get(&kind.to_string_lossy())?;
    let mut result = Vec::new();
    for key in &definition.modules {
        let module = registry.modules.get(key)?;
        if module.worker.is_none() && !matches!(module.kind.as_str(),
            "LivingBuildingModule" | "TavernLivingBuildingModule" | "QuarryModule" | "CourierAssignmentModule") { continue; }
        for id in crate::citizen::housing::read(building, key)?.residents {
            if !result.contains(&id) { result.push(id); }
        }
    }
    Some(result)
}

pub(super) fn use_on(host: HostSide<'_>, event: &mut mod_api::UseOnEvent<'_>) -> Option<InteractionResult> {
    let HostSide::Server(host) = host else { return None };
    let player = host.player(event.player)?;
    if player.entity().is_shift_key_down(host) != Some(true) { return None; }
    let level = player.entity().level(host)?;
    let Some(entity) = host.block_entity(level, event.pos).filter(|entity|
        entity.kind(host).is_some_and(|kind| kind.id(host) == "minecolonies:colonybuilding"))
        else { return Some(InteractionResult::Success) };
    let Tag::Int(colony_id) = entity.data(host)?.get(&"colony".into())?.clone() else { return None };
    let manager = crate::colony_manager::read_level(host).ok()?;
    let colony = manager.colonies.iter().find(|colony|
        matches!(colony.get(&"id".into()), Some(Tag::Int(id)) if *id == colony_id))?;
    let workers = assigned(colony, event.pos)?;
    let roll = level.with_random(host, |random| random.next_int_bound(10).ok()).flatten()?;
    let mut stack = event.stack.clone();
    let remaining = if stack.count() <= 1 { None } else {
        stack.set_count(stack.count() - 1).ok()?;
        Some(stack)
    };
    let living = host.living(player.entity())?;
    if !matches!(living.set_hand_item(host, event.hand, remaining), Ok(true)) { return None; }
    let glow = host.effect_key("minecraft:glowing")?;
    if roll == 0 {
        if let Some(number) = level.with_random(host, |random| random.next_int_bound(10).ok()).flatten() {
            let mut message = Text::translate(format!("minecolonies.scroll.failed{}", number + 1), vec![]);
            message.style.color = Some("gold".into());
            let _ = player.action_bar(host, message);
        }
        living.add_effect(host, &mod_api::ActiveEffect::new(glow, 6000, 0, false, true, true));
        player.play_sound(host, "minecraft:block.ender_chest.open", mod_api::SoundSource::Players, 4.8, 1.0);
    } else {
        let speed = host.effect_key("minecraft:speed")?;
        for id in workers {
            let uuid = crate::citizen::uuid::citizen_uuid(id, colony_id, host.dimension());
            if let Some(citizen) = host.entity_by_uuid(mod_api::EntityUuid(uuid)).and_then(|entity| host.living(entity)) {
                citizen.add_effect(host, &mod_api::ActiveEffect::new(glow, 2400, 0, false, true, true));
                citizen.add_effect(host, &mod_api::ActiveEffect::new(speed, 2400, 0, false, true, true));
            }
        }
        player.play_sound(host, "minecraft:entity.player.levelup", mod_api::SoundSource::Players, 4.8, 1.0);
    }
    Some(InteractionResult::Success)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn position_requires_all_three_integer_coordinates() {
        let value = Tag::Compound([("x".into(), Tag::Int(-3)), ("y".into(), Tag::Int(64)), ("z".into(), Tag::Int(7))].into());
        assert_eq!(position(&value), Some([-3, 64, 7]));
        assert_eq!(position(&Tag::Compound(Compound::new())), None);
    }

    #[test]
    fn resolves_assigned_workers_only_for_the_selected_building() {
        let registry = minecolonies_colony::buildings::BuildingRegistry::minecolonies();
        let (module, _) = registry.workers("minecolonies:builder").next().unwrap();
        let building: Compound = [
            ("type".into(), Tag::String("minecolonies:builder".into())),
            ("location".into(), Tag::Compound([
                ("x".into(), Tag::Int(1)), ("y".into(), Tag::Int(64)), ("z".into(), Tag::Int(2)),
            ].into())),
            ("building_modules".into(), Tag::Compound([
                (module.key.as_str().into(), Tag::Compound([("residents".into(), Tag::IntArray(vec![4, 4, 7]))].into())),
            ].into())),
        ].into();
        let colony: Compound = [("buildingManager".into(), Tag::Compound([
            ("buildings".into(), Tag::List(vec![Tag::Compound(building)])),
        ].into()))].into();
        assert_eq!(assigned(&colony, [1, 64, 2]), Some(vec![4, 7]));
        assert_eq!(assigned(&colony, [1, 64, 3]), None);
    }
}
