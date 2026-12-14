//! Registrations derived from decl.tsv. Tool and placement behaviour is ported separately.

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
        block.properties.requires_tool = Some(false);
        block.properties.push_reaction = Some(mod_api::PushReaction::PushPull);
        block.properties.occludes = Some(false);
        if matches!(
            id,
            "structurize:blocksubstitution" | "structurize:blocktagsubstitution"
        ) {
            let shape = mod_api::BlockShapes {
                properties: Vec::new(),
                values: Default::default(),
                default: Some(vec![[0.125, 0.125, 0.125, 0.875, 0.875, 0.875]]),
            };
            block.shapes = Some(shape.clone());
            block.collision_shapes = Some(shape);
            // TODO(Library): crates/horizon-mod-vocab/src/content/content_declarations.rs::BlockShapes
            // cannot select an empty collision shape when a player holds a scan tool, and Block has
            // no support-shape declaration for BlockSubstitution.getBlockSupportShape().
            // forceSolidOff also has no BlockProperties field or TryIntoEngine conversion.
        }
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
        if matches!(id, "structurize:sceptergold" | "structurize:shapetool") {
            item.crafting_remainder = Some(id.into());
        }
        event.items.push(item);
    }
}
