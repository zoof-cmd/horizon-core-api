//! Shared outline of `BlockStash` and `BlockPostBox`.

pub(super) fn configure(block: &mut mod_api::Block) {
    let mut shapes = mod_api::BlockShapes {
        properties: vec!["facing".into()],
        values: Default::default(),
        // Both Java switches use the west-facing shape in their default branch.
        default: Some(vec![[0.0, 0.0, 0.0, 0.5, 1.0, 1.0]]),
    };
    for (facing, bounds) in [
        ("north", [0.0, 0.0, 0.0, 1.0, 1.0, 0.5]),
        ("south", [0.0, 0.0, 0.5, 1.0, 1.0, 1.0]),
        ("east", [0.5, 0.0, 0.0, 1.0, 1.0, 1.0]),
        ("west", [0.0, 0.0, 0.0, 0.5, 1.0, 1.0]),
    ] {
        shapes.values.insert(facing.into(), vec![bounds]);
    }
    block.shapes = Some(shapes.clone());
    block.collision_shapes = Some(shapes);
    block.default_state.insert("facing".into(), "north".into());
}

struct Postbox;

fn placement(level: &dyn mod_api::LevelHost, event: &mod_api::StateForPlacementEvent<'_>) -> Option<Option<mod_api::BlockState>> {
    // TODO(Library): PlacementContext does not identify a playerless placer.
    let facing = super::gates::facing_from_yaw(event.context.yaw)?;
    Some(level.state_with_property(event.state, "facing", facing))
}

#[mod_api::horizon_part]
impl mod_api::BlockPart for Postbox {
    fn state_for_placement(&self, level: &dyn mod_api::LevelHost, event: &mut mod_api::StateForPlacementEvent<'_>) -> Option<Option<mod_api::BlockState>> {
        placement(level, event)
    }
}

fn has_building(colony: &mod_api::Compound, pos: [i32; 3]) -> bool {
    let Some(mod_api::Tag::Compound(manager)) = colony.get(&"buildingManager".into()) else { return false };
    let Some(mod_api::Tag::List(buildings)) = manager.get(&"buildings".into()) else { return false };
    buildings.iter().any(|entry| {
        let mod_api::Tag::Compound(building) = entry else { return false };
        let Some(mod_api::Tag::Compound(location)) = building.get(&"location".into()) else { return false };
        ["x", "y", "z"].iter().zip(pos).all(|(key, value)|
            matches!(location.get(&(*key).into()), Some(mod_api::Tag::Int(n)) if *n == value))
    })
}

fn stash_use(host: &mut dyn mod_api::ServerHost, click: &mod_api::BlockClick<'_>) -> Option<mod_api::InteractionResult> {
    let Some(player) = host.player(click.player) else { return Some(mod_api::InteractionResult::Success) };
    let id = crate::colony_manager::read_claim(host, [click.pos[0].div_euclid(16), click.pos[2].div_euclid(16)]).ok().flatten();
    let valid = id.and_then(|id| crate::colony_manager::read_level(host).ok()?.colonies.into_iter()
        .find(|colony| matches!(colony.get(&"id".into()), Some(mod_api::Tag::Int(n)) if *n == id)))
        .is_some_and(|colony| has_building(&colony, click.pos));
    if !valid || !crate::permissions::permit(host, player, click.pos, minecolonies_colony::permissions::Action::AccessHuts) {
        Some(mod_api::InteractionResult::Success)
    } else {
        // TODO(Port): replace the generic inventory with WindowBuildingInventory.
        None
    }
}

struct Stash;

#[mod_api::horizon_part]
impl mod_api::BlockPart for Stash {
    fn state_for_placement(&self, level: &dyn mod_api::LevelHost, event: &mut mod_api::StateForPlacementEvent<'_>) -> Option<Option<mod_api::BlockState>> {
        placement(level, event)
    }
    fn use_item_on(&self, host: &mut dyn mod_api::ServerHost, event: &mut mod_api::UseItemOnEvent<'_>) -> Option<mod_api::InteractionResult> {
        stash_use(host, event.click)
    }
    fn use_without_item(&self, host: &mut dyn mod_api::ServerHost, event: &mut mod_api::UseWithoutItemEvent<'_>) -> Option<mod_api::InteractionResult> {
        stash_use(host, event.click)
    }
}

pub(super) fn register(registrar: &mut dyn mod_api::Registrar) {
    let block = registrar.block_key("minecolonies:blockpostbox");
    registrar.block_part(block, Postbox);
    let block = registrar.block_key("minecolonies:blockstash");
    registrar.block_part(block, Stash);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_java_rotations_and_collision() {
        for id in ["minecolonies:blockstash", "minecolonies:blockpostbox"] {
            let mut block = mod_api::Block::new(id, "minecraft:chest");
            configure(&mut block);
            let outline = block.shapes.unwrap();
            assert_eq!(outline.values["north"], vec![[0.0, 0.0, 0.0, 1.0, 1.0, 0.5]]);
            assert_eq!(outline.values["south"], vec![[0.0, 0.0, 0.5, 1.0, 1.0, 1.0]]);
            assert_eq!(outline.values["east"], vec![[0.5, 0.0, 0.0, 1.0, 1.0, 1.0]]);
            assert_eq!(outline.values["west"], vec![[0.0, 0.0, 0.0, 0.5, 1.0, 1.0]]);
            assert_eq!(outline.default, Some(outline.values["west"].clone()));
            assert_eq!(block.collision_shapes, Some(outline));
            assert_eq!(block.default_state.get("facing").map(String::as_str), Some("north"));
        }
    }

    #[test]
    fn postbox_subscribes_to_placement_state() {
        use mod_api::BlockPart;
        assert!(Postbox.block_subscribed().iter().any(|hook|
            matches!(hook, Some(mod_api::HookId::StateForPlacement))));
    }

    #[test]
    fn stash_requires_a_building_at_the_clicked_position() {
        use mod_api::{Compound, Tag};
        let location: Compound = [("x".into(), Tag::Int(1)), ("y".into(), Tag::Int(64)), ("z".into(), Tag::Int(2))].into();
        let building: Compound = [("location".into(), Tag::Compound(location))].into();
        let manager: Compound = [("buildings".into(), Tag::List(vec![Tag::Compound(building)]))].into();
        let colony: Compound = [("buildingManager".into(), Tag::Compound(manager))].into();
        assert!(has_building(&colony, [1, 64, 2]));
        assert!(!has_building(&colony, [2, 64, 2]));
        assert!(!has_building(&Compound::new(), [1, 64, 2]));
    }
}
