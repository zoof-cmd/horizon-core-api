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
        }
    }
}
