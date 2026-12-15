//! Shared ItemCrop and MinecoloniesCropBlock behaviour.
use mod_api::{BlockPart, ClientHost, Flow, ItemPart, Registrar, Text, TooltipEvent};

// IDs and biome preferences from ModBlocksInitializer.
const CROPS: &[(&str, Option<&str>)] = &[
    ("bell_pepper", Some("temperatebiomes")),
    ("butternut_squash", Some("coldbiomes")),
    ("cabbage", Some("coldbiomes")),
    ("chickpea", Some("drybiomes")),
    ("corn", Some("temperatebiomes")),
    ("durum", None),
    ("eggplant", None),
    ("garlic", None),
    ("mint", None),
    ("nether_pepper", Some("drybiomes")),
    ("onion", None),
    ("peas", Some("humidbiomes")),
    ("rice", Some("humidbiomes")),
    ("soybean", Some("humidbiomes")),
    ("tomato", Some("temperatebiomes")),
];

struct Crop { biome: Option<&'static str>, soil: &'static str, item: mod_api::ItemKey }

pub(super) fn configure(block: &mut mod_api::Block) {
    let mut shapes = mod_api::BlockShapes {
        properties: vec!["age".into()],
        values: Default::default(),
        default: None,
    };
    for age in 0..=6 {
        shapes.values.insert(age.to_string(), vec![[0.0, 0.0, 0.0, 1.0, f64::from(age + 1) / 8.0, 1.0]]);
    }
    // TODO(Library) content_declarations.rs::Block::state_properties: wheat's inherited
    // age 7 cannot be removed; avoid an absent shape for existing invalid states.
    shapes.values.insert("7".into(), vec![[0.0, 0.0, 0.0, 1.0, 0.875, 1.0]]);
    block.shapes = Some(shapes);
    block.collision_shapes = Some(mod_api::BlockShapes {
        properties: Vec::new(), values: Default::default(), default: Some(Vec::new()),
    });
}

fn text(key: &str, color: Option<&str>, italic: bool) -> Text {
    let mut line = Text::translate(key, vec![]);
    line.style.color = color.map(Into::into);
    if italic { line.style.italic = Some(true); }
    line
}

fn can_be_planted_in(preferred: Option<&str>, matches: bool) -> bool {
    preferred.is_none() || matches
}

#[mod_api::horizon_part]
impl ItemPart for Crop {
    fn tooltip(&self, host: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        event.lines.push((text("com.minecolonies.core.item.crop.tooltip", Some("gray"), false), u32::MAX));
        if let Some(tag) = self.biome {
            if let Some((level, position)) = host.local_player().and_then(|p| {
                let entity = p.entity();
                Some((entity.level(host)?, entity.position(host)?.map(|v| v.floor() as i32)))
            }) {
                event.lines.push((text(&format!("com.minecolonies.core.item.crop.tooltip.biome.{tag}"), None, false), u32::MAX));
                if let Some(matched) = level.client_biome(host, position)
                    .and_then(|biome| level.biome_in_tag(host, &biome, &format!("minecolonies:{tag}"))) {
                    let matched = can_be_planted_in(self.biome, matched);
                    let suffix = if matched { "match" } else { "nomatch" };
                    let color = if matched { "green" } else { "red" };
                    event.lines.push((text(&format!("com.minecolonies.core.item.crop.tooltip.biome.{suffix}"), Some(color), false), u32::MAX));
                }
            }
        }
        event.lines.push((text("com.minecolonies.core.item.crop.tooltip.hoe", Some("dark_aqua"), true), u32::MAX));
    }
}

#[mod_api::horizon_part]
impl BlockPart for Crop {
    fn clone_item_stack(&self, _: &dyn mod_api::Host, _: &mut mod_api::CloneItemStackEvent<'_>) -> Option<mod_api::ItemStack> {
        Some(mod_api::ItemStack::of(self.item))
    }

    fn state_for_placement(&self, _: &dyn mod_api::LevelHost, _: &mut mod_api::StateForPlacementEvent<'_>) -> Option<Option<mod_api::BlockState>> {
        // TODO(Library) state_for_placement.rs::state_for_placement: no player or client
        // context; creative placement and the client warning cannot be distinguished.
        Some(None)
    }

    fn can_survive(&self, level: &dyn mod_api::LevelHost, event: &mut mod_api::CanSurviveEvent) -> Option<bool> {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let ground = level.block_state([pos[0], pos[1].checked_sub(1)?, pos[2]])?;
        // TODO(Library) world/types.rs::LevelHost: no biome or canSeeSky read.
        Some(level.state_block(ground)? == self.soil && level.raw_brightness(pos, 0) >= 8)
    }

    fn may_place_on(&self, level: &dyn mod_api::LevelHost, event: &mut mod_api::MayPlaceOnEvent) -> Option<bool> {
        Some(level.state_block(event.ground)? == self.soil)
    }

    fn random_tick(&self, _: &mut dyn mod_api::LevelWriteHost, _: &mut mod_api::RandomTickEvent) -> Flow {
        // MinecoloniesCropBlock does not override randomTick; the wheat template does.
        Flow::Cancel
    }
}

pub(super) fn register(registrar: &mut dyn Registrar) {
    for &(name, biome) in CROPS {
        let id = format!("minecolonies:{name}");
        let soil = if name == "rice" { "minecolonies:floodedfarmland" } else { "minecolonies:farmland" };
        let item = registrar.item_key(&id);
        registrar.item_part(item, Crop { biome, soil, item });
        let block = registrar.block_key(&id);
        registrar.block_part(block, Crop { biome, soil, item });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn java_crop_preferences_and_tooltip_style() {
        assert_eq!(CROPS.len(), 15);
        assert_eq!(CROPS.iter().find(|x| x.0 == "rice").unwrap().1, Some("humidbiomes"));
        assert_eq!(CROPS.iter().find(|x| x.0 == "garlic").unwrap().1, None);
        assert!(can_be_planted_in(None, false));
        assert!(!can_be_planted_in(Some("drybiomes"), false));
        assert!(can_be_planted_in(Some("drybiomes"), true));
        let hoe = text("com.minecolonies.core.item.crop.tooltip.hoe", Some("dark_aqua"), true);
        assert_eq!(hoe.style.italic, Some(true));
        assert_eq!(hoe.style.color.as_deref(), Some("dark_aqua"));
    }

    #[test]
    fn crop_shapes_follow_java_age_and_have_no_collision() {
        let mut block = mod_api::Block::new("minecolonies:rice", "minecraft:wheat");
        configure(&mut block);
        let shapes = block.shapes.unwrap();
        for age in 0..=6 {
            assert_eq!(shapes.values[&age.to_string()][0][4], f64::from(age + 1) / 8.0);
        }
        assert_eq!(block.collision_shapes.unwrap().default, Some(Vec::new()));
    }
}
