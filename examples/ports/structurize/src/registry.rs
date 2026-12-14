//! Registrations derived from decl.tsv. Templates approximate Java behaviour.

const BLOCKS: &[(&str, &str, bool)] = &[
    (
        "structurize:blockfluidsubstitution",
        "minecraft:stone",
        true,
    ),
    (
        "structurize:blocksolidsubstitution",
        "minecraft:stone",
        true,
    ),
    ("structurize:blocksubstitution", "minecraft:stone", true),
    ("structurize:blocktagsubstitution", "minecraft:stone", true),
];

const ITEMS: &[(&str, &str)] = &[
    ("structurize:caliper", "minecraft:stick"),
    ("structurize:sceptergold", "minecraft:stick"),
    ("structurize:sceptersteel", "minecraft:stick"),
    ("structurize:sceptertag", "minecraft:stick"),
    ("structurize:shapetool", "minecraft:stick"),
];

pub(crate) fn blocks(event: &mut mod_api::BlocksEvent<'_>) {
    for &(id, template, has_item) in BLOCKS {
        let mut block = mod_api::Block::new(id, template).with_item(has_item);
        // BlockSubstitution.defaultSubstitutionProperties() and its subclasses.
        block.properties.hardness = Some(0.0);
        block.properties.explosion_resistance = Some(3.0); // oak planks
        block.properties.sounds = Some("minecraft:oak_planks".into());
        block.properties.occludes = Some(false);
        if matches!(id, "structurize:blocksubstitution" | "structurize:blocktagsubstitution") {
            let shape = mod_api::BlockShapes {
                properties: Vec::new(),
                values: Default::default(),
                default: Some(vec![[0.125, 0.125, 0.125, 0.875, 0.875, 0.875]]),
            };
            block.shapes = Some(shape.clone());
            block.collision_shapes = Some(shape);
            // TODO(Library): crates/horizon-mod-vocab/src/content/content_declarations.rs::BlockShapes
            // cannot select an empty collision shape when a player holds a scan tool.
        }
        // TODO(Library): forceSolidOff has no field in crates/horizon-mod-vocab/src/content/content_declarations.rs
        // BlockProperties or conversion in crates/horizon-gameplay/src/api_values/content_declarations.rs
        // TryIntoEngine<BlockProperties>::try_into_engine; farmland/path support may differ.
        // TODO(Fork): variants only expose rendered values; compare Java state definitions
        // and inherited template properties before implementing all states and placement.
        event.blocks.push(block);
    }
}

pub(crate) fn items(event: &mut mod_api::ItemsEvent<'_>) {
    for &(id, template) in ITEMS {
        let mut item = mod_api::Item::new(id, template);
        item.max_stack_size = Some(1);
        if matches!(id, "structurize:sceptersteel" | "structurize:sceptertag") {
            item.rarity = Some(mod_api::Rarity::Uncommon);
            item.components.push(("minecraft:repairable".into(), None));
        }
        event.items.push(item);
    }
}
