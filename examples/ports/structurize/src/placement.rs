//! Conversion and world adapter for blueprint placement.
use fastnbt::Value;
use mod_api::{Compound, Tag};
use std::cell::RefCell;
use structurize_blueprint::{BlockState, Pos};
use structurize_placement::World;

fn coords(pos: Pos) -> [i32; 3] {
    [pos.x, pos.y, pos.z]
}

fn parse_state(value: &str) -> Option<BlockState> {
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

struct ServerWorld<'a> {
    host: &'a mut dyn mod_api::ServerHost,
    level: mod_api::LevelRef,
    error: RefCell<Option<String>>,
}

impl ServerWorld<'_> {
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
        if let Err(error) = entity.replace_data(self.host, to_compound(data)) {
            self.fail(format!("block entity write at {pos:?}: {error:?}"));
        }
    }

    fn is_outside_build_height(&self, pos: Pos) -> bool {
        self.level.height(self.host).is_none_or(|(min, height)| {
            pos.y < min || i64::from(pos.y) >= i64::from(min) + i64::from(height)
        })
    }

    // TODO(Library) placement.rs::ServerWorld::has_entity_at: entity snapshots and
    // full NBT spawning are not connected; caller must reject entity-bearing blueprints.
    fn has_entity_at(&self, _: &str, _: [f64; 3]) -> bool {
        false
    }
    fn add_entity(&mut self, _: structurize_blueprint::Compound) {
        self.fail("blueprint entities are not supported".into());
    }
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
    blueprint.set_rotation_mirror(orientation);
    let (sx, sy, sz) = blueprint.size();
    let volume = u64::from(sx) * u64::from(sy) * u64::from(sz);
    if volume == 0 || volume > 100_000 {
        return Err(format!("invalid blueprint volume: {volume}"));
    }
    for state in &blueprint.palette {
        if host.block_state_id(&state.to_string()).is_none() {
            return Err(format!("unknown blueprint block state: {state}"));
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
    let outcome = run_placer(&mut world, &blueprint, anchor, pretty);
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
        skip: Box::new(|_, _, _, _, _| false),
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

fn to_compound(value: structurize_blueprint::Compound) -> Compound {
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

fn from_compound(value: Compound) -> Option<structurize_blueprint::Compound> {
    value
        .into_iter()
        .map(|(key, value)| Some((key.to_string().ok()?, from_tag(value)?)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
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
        let result = run_placer(&mut world, &blueprint, anchor, false);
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
