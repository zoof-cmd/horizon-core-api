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

#[mod_api::horizon_part]
impl mod_api::BlockPart for Postbox {
    fn state_for_placement(&self, level: &dyn mod_api::LevelHost, event: &mut mod_api::StateForPlacementEvent<'_>) -> Option<Option<mod_api::BlockState>> {
        // TODO(Library): PlacementContext does not identify a playerless placer;
        // Java uses north for it instead of the context's yaw.
        let facing = super::gates::facing_from_yaw(event.context.yaw)?;
        Some(level.state_with_property(event.state, "facing", facing))
    }
}

pub(super) fn register(registrar: &mut dyn mod_api::Registrar) {
    let block = registrar.block_key("minecolonies:blockpostbox");
    registrar.block_part(block, Postbox);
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
}
