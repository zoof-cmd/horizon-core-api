//! Shared ItemCrop and MinecoloniesCropBlock behaviour.
use mod_api::{BlockPart, ClientHost, Flow, HostBlockStates, ItemPart, RandomSource, Registrar, Text, TooltipEvent};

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

pub(super) fn is_colony_crop(id: &str) -> bool {
    id.strip_prefix("minecolonies:")
        .is_some_and(|name| CROPS.iter().any(|(crop, _)| *crop == name))
}

struct Crop { biome: Option<&'static str>, soil: &'static str, item: mod_api::ItemKey }

fn next_age(age: u8, loaded: bool, light: i32) -> Option<u8> {
    (loaded && light >= 9 && age < 6).then_some(age.saturating_add(1))
}

struct CropFarmland;

#[mod_api::horizon_part]
impl BlockPart for CropFarmland {
    fn random_tick(&self, level: &mut dyn mod_api::LevelWriteHost, event: &mut mod_api::RandomTickEvent) -> Flow {
        let p = event.pos;
        let Some(y) = p.y.checked_add(1) else { return Flow::Continue };
        let pos = [p.x, y, p.z];
        let Some(state) = level.block_state(pos) else { return Flow::Continue };
        let Some(id) = level.state_block(state) else { return Flow::Continue };
        if !CROPS.iter().any(|(name, _)| id.strip_prefix("minecolonies:") == Some(*name)) {
            return Flow::Continue;
        }
        let Some(mut random) = level.random() else { return Flow::Continue };
        // TODO(Library) world/types.rs::LevelHost: no level-wide isRaining; this reads rain at the soil.
        let chance = if level.is_raining_at(pos) { 12 } else { 4 };
        let draw = random.next_int_bound(100).ok();
        let mut growth = None;
        if draw.is_some_and(|v| v <= chance) {
            let loaded = [-1, 1].into_iter().all(|dx| [-1, 1].into_iter().all(|dz| {
                p.x.checked_add(dx).zip(p.z.checked_add(dz)).is_some_and(|(x, z)| level.is_loaded([x, y, z]))
            }));
            if loaded && level.raw_brightness(pos, 0) >= 9 {
                // Java always draws a horizontal direction before checking research.
                let _ = random.next_int_bound(4);
                // TODO(Library) world/types.rs::LevelHost: no colony/research lookup for
                // GREEN_REVOLUTION spreading in a level-only random_tick callback.
                let age = level.state_property(state, "age").and_then(|v| v.parse::<u8>().ok());
                growth = age.and_then(|a| next_age(a, true, 9));
            }
        }
        if draw.is_some() { level.set_random(random); }
        if let Some(next) = growth {
            let _ = level.set_block_property(pos, "age", &next.to_string(), 2);
        }
        // The wheat/farmland template still performs moisture updates after this hook.
        Flow::Continue
    }
}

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

pub(super) fn configure_farmland(block: &mut mod_api::Block, flooded: bool) {
    let height = if flooded { 13.0 / 16.0 } else { 15.0 / 16.0 };
    let shapes = mod_api::BlockShapes {
        properties: Vec::new(),
        values: Default::default(),
        default: Some(vec![[0.0, 0.0, 0.0, 1.0, height, 1.0]]),
    };
    block.shapes = Some(shapes.clone());
    block.collision_shapes = Some(shapes);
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
    fn use_item_on(&self, host: &mut dyn mod_api::ServerHost, event: &mut mod_api::UseItemOnEvent<'_>) -> Option<mod_api::InteractionResult> {
        let click = event.click;
        if click.hand != mod_api::Hand::Main { return None; }
        let stack = click.stack?;
        let tag = mod_api::Identifier::parse("minecraft:hoes").ok()?;
        let tags = host.tags();
        if !tags.is_in_tag(stack.item(), tags.key(&tag)?)? { return None; }
        let states = host.block_states();
        let age = event.state.property(&states, "age").ok().flatten()?.parse::<u8>().ok()?;
        drop(states);
        if age < 6 { return None; }
        let player = host.player(click.player)?;
        let level = player.entity().level(host)?;
        let drops = level.block_drops(host, click.pos, None, None).ok()??;
        let [x, y, z] = click.pos.map(f64::from);
        // TODO(Library) host/levels.rs::level_spawn_item: Java InventoryUtils creates a
        // fresh java.util.Random, splits stacks and draws its own offsets and velocity.
        for stack in drops {
            let _ = level.spawn_item(host, x + 0.5, y + 0.5, z + 0.5, stack, 10);
        }
        if let Some(living) = host.living(player.entity()) {
            let _ = living.hurt_and_break(host, mod_api::EquipmentSlot::MainHand, 1);
        }
        let states = host.block_states();
        let reset = event.state.with(&states, "age", "0").ok()?;
        drop(states);
        let _ = level.set_block(host, click.pos, reset, mod_api::BlockUpdateFlags::CLIENTS);
        // Java returns super.use, not a consuming result.
        Some(mod_api::InteractionResult::Pass)
    }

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
    for soil in ["minecolonies:farmland", "minecolonies:floodedfarmland"] {
        let block = registrar.block_key(soil);
        registrar.block_part(block, CropFarmland);
    }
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

    #[test]
    fn farmland_shapes_match_java_constructor_heights() {
        for (flooded, height) in [(false, 15.0 / 16.0), (true, 13.0 / 16.0)] {
            let mut block = mod_api::Block::new("minecolonies:farmland", "minecraft:farmland");
            configure_farmland(&mut block, flooded);
            assert_eq!(block.shapes.as_ref().unwrap().default.as_ref().unwrap()[0][4], height);
            assert_eq!(block.collision_shapes, block.shapes);
        }
    }

    #[test]
    fn growth_requires_loaded_area_light_and_immature_crop() {
        assert_eq!(next_age(0, true, 9), Some(1));
        assert_eq!(next_age(5, true, 15), Some(6));
        assert_eq!(next_age(6, true, 15), None);
        assert_eq!(next_age(0, false, 15), None);
        assert_eq!(next_age(0, true, 8), None);
    }
}
