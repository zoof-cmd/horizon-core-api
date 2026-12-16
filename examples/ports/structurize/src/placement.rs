//! Conversion and world adapter for blueprint placement.
use fastnbt::Value;
use mod_api::{Compound, Tag};
use std::cell::RefCell;
use structurize_blueprint::{BlockState, Pos};
use structurize_placement::World;

fn coords(pos: Pos) -> [i32; 3] {
    [pos.x, pos.y, pos.z]
}

pub fn parse_state(value: &str) -> Option<BlockState> {
    let (name, properties) = match value.split_once('[') {
        Some((name, props)) => (name, Some(props.strip_suffix(']')?)),
        None => (value, None),
    };
    let mut state = BlockState::new(name);
    if let Some(properties) = properties {
        for property in properties.split(',') {
            let (key, value) = property.split_once('=')?;
            state.properties.insert(key.to_owned(), value.to_owned());
        }
    }
    Some(state)
}

pub struct ServerWorld<'a> {
    host: &'a mut dyn mod_api::ServerHost,
    level: mod_api::LevelRef,
    error: RefCell<Option<String>>,
}

impl ServerWorld<'_> {
    pub fn new(host: &mut dyn mod_api::ServerHost, level: mod_api::LevelRef) -> ServerWorld<'_> {
        ServerWorld { host, level, error: RefCell::new(None) }
    }

    pub fn error(&self) -> Option<String> { self.error.borrow().clone() }

    fn fail(&self, error: String) {
        let mut slot = self.error.borrow_mut();
        if slot.is_none() {
            *slot = Some(error);
        }
    }
}

impl World for ServerWorld<'_> {
    fn block(&self, pos: Pos) -> BlockState {
        let state = self
            .level
            .block_state(self.host, coords(pos))
            .and_then(|s| self.host.block_state_string(s))
            .and_then(|s| parse_state(&s));
        state.unwrap_or_else(|| {
            self.fail(format!("block at {pos:?} is unavailable"));
            BlockState::air()
        })
    }

    fn set_block(&mut self, pos: Pos, state: BlockState) -> bool {
        if self.error.borrow().is_some() {
            return false;
        }
        let Some(state_id) = self.host.block_state_id(&state.to_string()) else {
            self.fail(format!("unknown block state {state} at {pos:?}"));
            return false;
        };
        match self.level.set_block(
            self.host,
            coords(pos),
            state_id,
            mod_api::BlockUpdateFlags::NEIGHBORS | mod_api::BlockUpdateFlags::CLIENTS,
        ) {
            Ok(changed) => changed,
            Err(error) => {
                self.fail(format!("block write at {pos:?}: {error:?}"));
                false
            }
        }
    }

    fn block_entity(&self, pos: Pos) -> Option<structurize_blueprint::Compound> {
        let entity = self.host.block_entity(self.level, coords(pos))?;
        let data = entity.data(self.host)?;
        match from_compound(data) {
            Some(data) => Some(data),
            None => {
                self.fail(format!("block entity at {pos:?} contains unsupported NBT"));
                None
            }
        }
    }

    fn set_block_entity(&mut self, pos: Pos, data: structurize_blueprint::Compound) {
        if self.error.borrow().is_some() {
            return;
        }
        let Some(entity) = self.host.block_entity(self.level, coords(pos)) else {
            self.fail(format!("missing block entity at {pos:?}"));
            return;
        };
        let data = to_compound(data);
        let expected = data.get(&"Items".into()).cloned();
        if let Err(error) = entity.replace_data(self.host, data.clone()) {
            self.fail(format!("block entity write at {pos:?}: {error:?}"));
            return;
        }
        let saved = entity.data(self.host);
        if !data.iter().all(|(key, value)| {
            ["id", "x", "y", "z", "Items"]
                .iter()
                .any(|name| key == &(*name).into())
                || saved.as_ref().and_then(|saved| saved.get(key)) == Some(value)
        }) {
            self.fail(format!(
                "block entity data did not survive loading at {pos:?}"
            ));
            return;
        }
        if let Some(Tag::List(items)) = expected {
            if !items.is_empty() {
                if !items_survived(self.host, &items, saved.as_ref()) {
                    self.fail(format!(
                        "block entity inventory did not survive loading at {pos:?}"
                    ));
                }
            }
        }
    }

    fn is_outside_build_height(&self, pos: Pos) -> bool {
        self.level.height(self.host).is_none_or(|(min, height)| {
            pos.y < min || i64::from(pos.y) >= i64::from(min) + i64::from(height)
        })
    }

    fn dimension_fluid(&self) -> BlockState {
        // TODO(Library) placement.rs::ServerWorld::dimension_fluid: Java first
        // reads NoiseBasedChunkGenerator's default fluid, which the SDK does not
        // expose. Until then use Java's ultrawarm fallback via water_evaporates.
        let Some(dimension) = self.level.dimension_type(self.host) else {
            self.fail("dimension type is unavailable".into());
            return BlockState::new("minecraft:water").with("level", "0");
        };
        fallback_dimension_fluid(dimension.water_evaporates)
    }

    fn has_entity_at(&self, id: &str, pos: [f64; 3]) -> bool {
        // TODO(Library) placement.rs::ServerWorld::has_entity_at: level_entities_in
        // excludes hanging entities, so an existing item frame cannot be checked.
        if matches!(id, "minecraft:item_frame" | "minecraft:glow_item_frame") {
            self.fail("item frame lookup is unavailable".into());
            return false;
        }
        // Paintings cost nothing in ItemStackUtils, whether already present or not.
        if id == "minecraft:painting" {
            return false;
        }
        let Some(class) = entity_class(id) else {
            self.fail(format!("entity class lookup is unavailable for {id}"));
            return false;
        };
        let min = pos.map(|v| v - 1.0);
        let max = pos.map(|v| v + 1.0);
        let Some(entities) = self.level.entities_in(self.host, min, max) else {
            self.fail("entity lookup is unavailable".into());
            return false;
        };
        entities.into_iter().any(|entity| {
            entity.position(self.host) == Some(pos)
                && entity.kind(self.host)
                    .and_then(|kind| entity_class(&kind.id(self.host)))
                    .is_some_and(|candidate| entity_class_matches(class, candidate))
        })
    }
    fn add_entity(&mut self, _: structurize_blueprint::Compound) {
        self.fail("blueprint entities are not supported".into());
    }
}

fn entity_class_matches(expected: &str, actual: &str) -> bool {
    expected == actual || (expected == "boat" && actual == "chest_boat")
}

fn entity_class(id: &str) -> Option<&'static str> {
    // TODO(Library) placement.rs::entity_class: Java compares runtime classes
    // and subclasses; entity registry keys alone cannot classify modded types.
    match id {
        "minecraft:armor_stand" => Some("armor_stand"),
        "minecraft:chest_minecart" => Some("chest_minecart"),
        "minecraft:hopper_minecart" => Some("hopper_minecart"),
        "minecraft:minecart" => Some("minecart"),
        "minecraft:boat" | "minecraft:oak_boat" | "minecraft:spruce_boat"
        | "minecraft:birch_boat" | "minecraft:jungle_boat" | "minecraft:acacia_boat"
        | "minecraft:dark_oak_boat" | "minecraft:mangrove_boat" | "minecraft:cherry_boat"
        | "minecraft:pale_oak_boat" | "minecraft:bamboo_raft" => Some("boat"),
        "minecraft:chest_boat" | "minecraft:oak_chest_boat" | "minecraft:spruce_chest_boat"
        | "minecraft:birch_chest_boat" | "minecraft:jungle_chest_boat"
        | "minecraft:acacia_chest_boat" | "minecraft:dark_oak_chest_boat"
        | "minecraft:mangrove_chest_boat" | "minecraft:cherry_chest_boat"
        | "minecraft:pale_oak_chest_boat" | "minecraft:bamboo_chest_raft" => Some("chest_boat"),
        _ => None,
    }
}

fn fallback_dimension_fluid(water_evaporates: bool) -> BlockState {
    BlockState::new(if water_evaporates { "minecraft:lava" } else { "minecraft:water" })
        .with("level", "0")
}

fn items_survived(
    host: &dyn mod_api::ServerHost,
    expected: &[Tag],
    saved: Option<&Compound>,
) -> bool {
    let Some(Tag::List(actual)) = saved.and_then(|saved| saved.get(&"Items".into())) else {
        return false;
    };
    expected.iter().all(|item| {
        let Tag::Compound(original) = item else {
            return false;
        };
        let Some(slot) = original.get(&"Slot".into()) else {
            return false;
        };
        let Some(Tag::Compound(found)) = actual.iter().find(
            |item| matches!(item, Tag::Compound(stack) if stack.get(&"Slot".into()) == Some(slot)),
        ) else {
            return false;
        };
        let (Some(a), Some(b)) = (
            mod_api::ItemStack::from_nbt(host, original),
            mod_api::ItemStack::from_nbt(host, found),
        ) else {
            return false;
        };
        a.count() == b.count() && a.same_item(&b) && a.same_components(&b)
    })
}

/// Places one creative blueprint in already-loaded chunks. Earlier writes remain on
/// failure; unknown states, oversized structures and unloaded chunks fail preflight.
pub(crate) fn place(
    host: &mut dyn mod_api::ServerHost,
    level: mod_api::LevelRef,
    mut blueprint: structurize_blueprint::Blueprint,
    anchor: Pos,
    orientation: structurize_blueprint::RotationMirror,
    pretty: bool,
) -> Result<(), String> {
    if !blueprint.entities.is_empty() {
        return Err("blueprint entities are not supported".into());
    }
    let skip_multi = !host.is_loaded("multipiston");
    crate::migration::upgrade(host, &mut blueprint)?;
    blueprint.set_rotation_mirror(orientation);
    let (sx, sy, sz) = blueprint.size();
    let volume = u64::from(sx) * u64::from(sy) * u64::from(sz);
    if volume == 0 || volume > 100_000 {
        return Err(format!("invalid blueprint volume: {volume}"));
    }
    for state in &blueprint.palette {
        if skip_multi && state.name == crate::migration::MULTIPISTON {
            continue;
        }
        if host.block_state_id(&state.to_string()).is_none() {
            return Err(format!("unknown blueprint block state: {state}"));
        }
    }
    if skip_multi
        && blueprint
            .palette
            .iter()
            .any(|s| s.name == crate::migration::MULTIPISTON)
    {
        let count = blueprint
            .iter_blocks()
            .filter(|(_, _, _, state)| state.name == crate::migration::MULTIPISTON)
            .count();
        if count > 0 {
            host.messages().console_log("structurize", mod_api::ConsoleLevel::Warn,
                &format!("Multi-Piston is not loaded; skipping {count} multipiston:multipistonblock blocks, preserving existing world blocks"))
                .map_err(|e| format!("could not log Multi-Piston warning: {e:?}"))?;
        }
    }
    let offset = blueprint.primary_offset();
    let origin = [
        i64::from(anchor.x) - i64::from(offset.x),
        i64::from(anchor.y) - i64::from(offset.y),
        i64::from(anchor.z) - i64::from(offset.z),
    ];
    for x in 0..sx {
        for y in 0..sy {
            for z in 0..sz {
                let p = [
                    origin[0] + i64::from(x),
                    origin[1] + i64::from(y),
                    origin[2] + i64::from(z),
                ];
                let p = p.map(i32::try_from);
                let [Ok(x), Ok(y), Ok(z)] = p else {
                    return Err("position overflow".into());
                };
                if !level.is_loaded(host, [x, y, z]) {
                    return Err(format!(
                        "position {x} {y} {z} is outside loaded chunks or build height"
                    ));
                }
            }
        }
    }
    let mut world = ServerWorld {
        host,
        level,
        error: RefCell::new(None),
    };
    let outcome = run_placer(&mut world, &blueprint, anchor, pretty, skip_multi);
    if let Some(error) = world.error.into_inner() {
        return Err(error);
    }
    if outcome.block.kind != structurize_placement::ResultKind::Finished {
        return Err(format!(
            "placement stopped at {:?}: {:?}",
            outcome.block.world_pos, outcome.block.kind
        ));
    }
    Ok(())
}

fn run_placer(
    world: &mut dyn World,
    blueprint: &structurize_blueprint::Blueprint,
    anchor: Pos,
    pretty: bool,
    skip_missing_multipiston: bool,
) -> structurize_placement::placer::PhaseResult {
    use structurize_placement::placer::{Iteration, NULL_POS};
    use structurize_placement::{
        CreativeBuilder, HeuristicRules, Operation, Structure, StructurePlacer,
    };
    let rules = HeuristicRules;
    let structure = Structure::new(blueprint, anchor, &rules);
    let mut placer = StructurePlacer::new(&structure);
    let mut builder = CreativeBuilder {
        fancy: pretty,
        ..CreativeBuilder::default()
    };
    let iteration = Iteration {
        up: true,
        skip: Box::new(move |info, _, _, _, _| {
            skip_missing_multipiston && info.state.name == crate::migration::MULTIPISTON
        }),
    };
    placer.execute_step(
        world,
        &structure,
        &mut builder,
        NULL_POS,
        Operation::BlockPlacement,
        &iteration,
        false,
    )
}

pub(crate) fn requirements(
    host: &mut dyn mod_api::ServerHost,
    level: mod_api::LevelRef,
    blueprint: &structurize_blueprint::Blueprint,
    anchor: Pos,
) -> Result<Vec<structurize_placement::ItemStack>, String> {
    if blueprint.volume() == 0 || blueprint.volume() > 100_000 {
        return Err("invalid blueprint volume".into());
    }
    let offset = blueprint.primary_offset();
    let (sx, sy, sz) = blueprint.size();
    for (center, offset, size) in [(anchor.x, offset.x, sx), (anchor.y, offset.y, sy), (anchor.z, offset.z, sz)] {
        center.checked_sub(offset)
            .and_then(|origin| origin.checked_add(i32::from(size) - 1))
            .ok_or("blueprint position overflow")?;
    }
    let mut states = blueprint.palette.clone();
    states.push(BlockState::new("minecraft:dirt"));
    let origin = Pos::new(anchor.x - offset.x, anchor.y - offset.y, anchor.z - offset.z);
    for (x, y, z, state) in blueprint.iter_blocks() {
        if !matches!(state.name.as_str(),
            "minecraft:grass_block" | "minecraft:dirt" | "structurize:blocktagsubstitution" |
            "structurize:blockfluidsubstitution")
        {
            continue;
        }
        let pos = [origin.x + i32::from(x), origin.y + i32::from(y), origin.z + i32::from(z)];
        let world_state = level.block_state(host, pos)
            .and_then(|id| host.block_state_string(id))
            .and_then(|text| parse_state(&text))
            .ok_or_else(|| format!("block at {pos:?} is unavailable"))?;
        states.push(world_state);
    }
    for tile in &blueprint.tile_entities {
        if let Some(Value::Compound(replacement)) = tile.get("replacement")
            && let Some(Value::Compound(block)) = replacement.get("b")
            && let Some(Value::String(name)) = block.get("Name")
        {
            states.push(BlockState::new(name));
        }
    }
    let rules = crate::resource_rules::ResourceRules::load(host, states)?;
    let mut world = ServerWorld { host, level, error: RefCell::new(None) };
    let items = requirements_in_world(&mut world, blueprint, anchor, &rules)?;
    if let Some(error) = world.error.into_inner() { return Err(error); }
    if let Some(error) = rules.error() { return Err(error); }
    Ok(items)
}

fn requirements_in_world(
    world: &mut dyn World,
    blueprint: &structurize_blueprint::Blueprint,
    anchor: Pos,
    rules: &dyn structurize_placement::BlockRules,
) -> Result<Vec<structurize_placement::ItemStack>, String> {
    use structurize_placement::placer::{Iteration, NULL_POS};
    use structurize_placement::{Operation, ResultKind, Structure, StructurePlacer, WorkerBuilder};
    let structure = Structure::new(blueprint, anchor, rules);
    let mut placer = StructurePlacer::new(&structure);
    let mut builder = WorkerBuilder::default();
    let iteration = Iteration { up: true, skip: Box::new(|_, _, _, _, _| false) };
    let mut progress = NULL_POS;
    let mut items = Vec::new();
    for _ in 0..=blueprint.volume() {
        let result = placer.execute_step(world, &structure, &mut builder, progress, Operation::GetResRequirements, &iteration, true);
        items.extend(result.block.required_items);
        match result.block.kind {
            ResultKind::Finished => return Ok(items),
            ResultKind::LimitReached => progress = result.iterator_pos,
            other => return Err(format!("resource scan failed: {other:?}")),
        }
    }
    Err("resource scan exceeded blueprint size".into())
}

/// Convert blueprint NBT to the engine representation without losing numeric types.
fn to_tag(value: Value) -> Tag {
    match value {
        Value::Byte(v) => Tag::Byte(v),
        Value::Short(v) => Tag::Short(v),
        Value::Int(v) => Tag::Int(v),
        Value::Long(v) => Tag::Long(v),
        Value::Float(v) => Tag::Float(v.to_bits()),
        Value::Double(v) => Tag::Double(v.to_bits()),
        Value::ByteArray(v) => {
            Tag::ByteArray(v.into_inner().into_iter().map(|v| v as u8).collect())
        }
        Value::String(v) => Tag::String(v.as_str().into()),
        Value::List(v) => Tag::List(v.into_iter().map(to_tag).collect()),
        Value::Compound(v) => Tag::Compound(to_compound(v)),
        Value::IntArray(v) => Tag::IntArray(v.into_inner()),
        Value::LongArray(v) => Tag::LongArray(v.into_inner()),
    }
}

pub(crate) fn to_compound(value: structurize_blueprint::Compound) -> Compound {
    value
        .into_iter()
        .map(|(key, value)| (key.as_str().into(), to_tag(value)))
        .collect()
}

/// Reject malformed UTF-16 and TAG_End rather than silently corrupt saved data.
fn from_tag(value: Tag) -> Option<Value> {
    Some(match value {
        Tag::End => return None,
        Tag::Byte(v) => Value::Byte(v),
        Tag::Short(v) => Value::Short(v),
        Tag::Int(v) => Value::Int(v),
        Tag::Long(v) => Value::Long(v),
        Tag::Float(v) => Value::Float(f32::from_bits(v)),
        Tag::Double(v) => Value::Double(f64::from_bits(v)),
        Tag::ByteArray(v) => Value::ByteArray(fastnbt::ByteArray::new(
            v.into_iter().map(|v| v as i8).collect(),
        )),
        Tag::String(v) => Value::String(v.to_string().ok()?),
        Tag::List(v) => Value::List(v.into_iter().map(from_tag).collect::<Option<_>>()?),
        Tag::Compound(v) => Value::Compound(from_compound(v)?),
        Tag::IntArray(v) => Value::IntArray(fastnbt::IntArray::new(v)),
        Tag::LongArray(v) => Value::LongArray(fastnbt::LongArray::new(v)),
    })
}

pub(crate) fn from_compound(value: Compound) -> Option<structurize_blueprint::Compound> {
    value
        .into_iter()
        .map(|(key, value)| Some((key.to_string().ok()?, from_tag(value)?)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn entity_scan_counts_a_stand_only_when_absent() {
        use structurize_placement::World;
        let mut blueprint = structurize_blueprint::Blueprint::new(1, 1, 1);
        blueprint.stored_primary_offset = Some(Pos::new(0, 0, 0));
        let entity: structurize_blueprint::Compound = [
            ("id".into(), Value::String("minecraft:armor_stand".into())),
            ("Pos".into(), Value::List(vec![Value::Double(0.5), Value::Double(0.0), Value::Double(0.5)])),
        ].into();
        blueprint.entities.push(entity.clone());
        let anchor = Pos::new(10, 64, 10);
        let mut world = structurize_placement::MemoryWorld::new();
        let items = requirements_in_world(&mut world, &blueprint, anchor, &structurize_placement::HeuristicRules).unwrap();
        assert_eq!(items, vec![structurize_placement::ItemStack::of("minecraft:armor_stand")]);
        let mut existing = entity;
        existing.insert("Pos".into(), Value::List(vec![Value::Double(10.5), Value::Double(64.0), Value::Double(10.5)]));
        world.add_entity(existing);
        assert!(requirements_in_world(&mut world, &blueprint, anchor, &structurize_placement::HeuristicRules).unwrap().is_empty());
    }

    #[test]
    fn entity_class_groups_wood_variants_like_java() {
        assert_eq!(entity_class("minecraft:oak_chest_boat"), entity_class("minecraft:bamboo_chest_raft"));
        assert_ne!(entity_class("minecraft:oak_boat"), entity_class("minecraft:oak_chest_boat"));
        assert!(entity_class_matches("boat", "chest_boat"));
        assert!(!entity_class_matches("chest_boat", "boat"));
        assert_eq!(entity_class("example:unknown"), None);
    }
    #[test]
    fn fluid_fallback_tracks_ultrawarm_dimensions() {
        assert_eq!(fallback_dimension_fluid(false).name, "minecraft:water");
        assert_eq!(fallback_dimension_fluid(true).name, "minecraft:lava");
    }
    #[test]
    fn resource_scan_sums_blueprint_items_and_skips_existing_blocks() {
        use structurize_placement::World;
        let mut blueprint = structurize_blueprint::Blueprint::new(3, 1, 1);
        blueprint.stored_primary_offset = Some(Pos::new(0, 0, 0));
        blueprint.set_block(0, 0, 0, BlockState::new("minecraft:stone"));
        blueprint.set_block(1, 0, 0, BlockState::new("minecraft:stone"));
        blueprint.set_block(2, 0, 0, BlockState::new("minecraft:oak_slab").with("type", "double"));
        let mut world = structurize_placement::MemoryWorld::default();
        let anchor = Pos::new(0, 64, 0);
        world.set_block(anchor, BlockState::new("minecraft:stone"));
        let items = requirements_in_world(&mut world, &blueprint, anchor, &structurize_placement::HeuristicRules).unwrap();
        assert!(items.iter().any(|s| s.id == "minecraft:stone" && s.count == 1));
        assert!(items.iter().any(|s| s.id == "minecraft:oak_slab" && s.count == 2));
    }
    #[test]
    fn absent_multipiston_preserves_existing_block_and_places_neighbour() {
        use structurize_blueprint::Blueprint;
        use structurize_placement::{MemoryWorld, ResultKind};
        let mut bp = Blueprint::new(2, 1, 1);
        bp.stored_primary_offset = Some(Pos::new(0, 0, 0));
        bp.set_block(0, 0, 0, BlockState::new("multipiston:multipistonblock"));
        bp.set_block(1, 0, 0, BlockState::new("minecraft:dirt"));
        let origin = Pos::new(4, 64, 6);
        let neighbour = Pos::new(5, 64, 6);
        let mut world = MemoryWorld::new();
        world.set_block(origin, BlockState::new("minecraft:stone"));
        let saved = [("marker".to_owned(), Value::Int(42))].into();
        world.set_block_entity(origin, saved);
        let before = world.block_entity(origin);
        let result = run_placer(&mut world, &bp, origin, false, true);
        assert_eq!(result.block.kind, ResultKind::Finished);
        assert_eq!(world.block(origin).name, "minecraft:stone");
        assert_eq!(world.block_entity(origin), before);
        assert_eq!(world.block(neighbour).name, "minecraft:dirt");

        let mut installed = MemoryWorld::new();
        let result = run_placer(&mut installed, &bp, origin, false, false);
        assert_eq!(result.block.kind, ResultKind::Finished);
        assert_eq!(installed.block(origin).name, "multipiston:multipistonblock");
    }

    /// Offline smoke test only: MemoryWorld is not the 26.3 registry or datafixer.
    #[test]
    fn five_real_blueprints_are_loaded_and_visited_in_memory() {
        let Ok(root) = std::env::var("MINECOLONIES_BLUEPRINTS") else {
            eprintln!("MINECOLONIES_BLUEPRINTS not set; real-blueprint smoke test not run");
            return;
        };
        let files = [
            "medievaloak/fundamentals/builder1.blueprint",
            "medievaloak/fundamentals/townhall1.blueprint",
            "medievaloak/agriculture/horticulture/farmer1.blueprint",
            "medievaloak/craftsmanship/luxury/baker1.blueprint",
            "medievaloak/craftsmanship/storage/warehouse1.blueprint",
        ];
        for file in files {
            let bp =
                structurize_blueprint::Blueprint::read_file(std::path::Path::new(&root).join(file))
                    .unwrap_or_else(|e| panic!("{file}: {e}"));
            assert_eq!(bp.data_version, Some(3465), "{file}");
            let mut world = structurize_placement::MemoryWorld::new();
            let result = run_placer(&mut world, &bp, Pos::new(0, 64, 0), false, false);
            assert_eq!(
                result.block.kind,
                structurize_placement::ResultKind::Finished,
                "{file}: {result:?}"
            );
            assert!(world.writes > 0, "{file}: no blocks placed");
        }
    }

    /// Checks raw inventory retention only, not 26.3 codecs or the live registry.
    #[test]
    fn real_blueprint_inventory_is_retained_in_memory() {
        use structurize_placement::{HeuristicRules, MemoryWorld, ResultKind, Structure};
        let Ok(root) = std::env::var("MINECOLONIES_BLUEPRINTS") else {
            eprintln!("MINECOLONIES_BLUEPRINTS not set; real-inventory smoke test not run");
            return;
        };
        let files = [
            "acacia/craftsmanship/metallurgy/mechanic3.blueprint",
            "birch/craftsmanship/luxury/dyer1.blueprint",
            "birch/craftsmanship/masonry/crusher3.blueprint",
            "cavern/agriculture/husbandry/megahall/chickenherder3.blueprint",
            "sandstone/military/stable3.blueprint",
        ];
        for file in files {
            let bp =
                structurize_blueprint::Blueprint::read_file(std::path::Path::new(&root).join(file))
                    .unwrap_or_else(|e| panic!("{file}: {e}"));
            let anchor = Pos::new(0, 64, 0);
            let mut world = MemoryWorld::new();
            let result = run_placer(&mut world, &bp, anchor, false, false);
            assert_eq!(
                result.block.kind,
                ResultKind::Finished,
                "{file}: {result:?}"
            );
            let structure = Structure::new(&bp, anchor, &HeuristicRules);
            let mut matched = 0;
            for entity in &bp.tile_entities {
                for key in ["Items", "inventory"] {
                    let Some(Value::List(stacks)) = entity.get(key) else {
                        continue;
                    };
                    if !stacks.iter().any(|v| matches!(v, Value::Compound(stack) if matches!(stack.get("Count"), Some(Value::Byte(n)) if *n > 0))) {
                        continue;
                    }
                    let pos = structure.world_pos(structurize_blueprint::te_pos(entity).unwrap());
                    if world.block_entity(pos).as_ref().and_then(|v| v.get(key))
                        == Some(&Value::List(stacks.clone()))
                    {
                        matched += 1;
                    }
                }
            }
            assert!(matched > 0, "{file}: no populated raw inventory retained");
        }
    }

    #[test]
    fn rotated_blueprint_places_blocks_and_block_entity() {
        use structurize_blueprint::{Blueprint, Rotation, RotationMirror};
        use structurize_placement::{HeuristicRules, MemoryWorld, ResultKind, Structure};
        let mut blueprint = Blueprint::new(2, 1, 1);
        blueprint.stored_primary_offset = Some(Pos::new(0, 0, 0));
        blueprint.set_block(0, 0, 0, BlockState::new("minecraft:stone"));
        blueprint.set_block(1, 0, 0, BlockState::new("minecraft:chest"));
        blueprint
            .tile_entities
            .push(structurize_blueprint::Compound::from([
                ("id".into(), Value::String("minecraft:chest".into())),
                ("x".into(), Value::Short(1)),
                ("y".into(), Value::Short(0)),
                ("z".into(), Value::Short(0)),
                ("CustomName".into(), Value::String("test chest".into())),
            ]));
        blueprint.set_rotation_mirror(RotationMirror::new(Rotation::Clockwise90, true));
        let anchor = Pos::new(10, 70, 10);
        let structure = Structure::new(&blueprint, anchor, &HeuristicRules);
        let te_pos = structurize_blueprint::te_pos(&blueprint.tile_entities[0]).unwrap();
        let chest_pos = structure.world_pos(te_pos);
        let mut world = MemoryWorld::new();
        let result = run_placer(&mut world, &blueprint, anchor, false, false);
        assert_eq!(result.block.kind, ResultKind::Finished);
        assert_eq!(world.block(chest_pos).name, "minecraft:chest");
        assert_eq!(
            world.block_entity(chest_pos).unwrap().get("CustomName"),
            Some(&Value::String("test chest".into()))
        );
    }

    #[test]
    fn parses_canonical_block_state() {
        let state = parse_state("minecraft:oak_stairs[facing=east,half=bottom]").unwrap();
        assert_eq!(state.name, "minecraft:oak_stairs");
        assert_eq!(
            state.properties.get("facing").map(String::as_str),
            Some("east")
        );
        assert!(parse_state("minecraft:stone[invalid]").is_none());
    }

    #[test]
    fn nbt_roundtrip_preserves_arrays_numbers_and_nested_compounds() {
        let data = structurize_blueprint::Compound::from([
            (
                "bytes".into(),
                Value::ByteArray(fastnbt::ByteArray::new(vec![-1, 0, 1])),
            ),
            ("float".into(), Value::Float(-1.25)),
            (
                "nested".into(),
                Value::List(vec![Value::Compound(
                    structurize_blueprint::Compound::from([(
                        "text".into(),
                        Value::String("дом".into()),
                    )]),
                )]),
            ),
        ]);
        assert_eq!(from_compound(to_compound(data.clone())), Some(data));
    }
}
