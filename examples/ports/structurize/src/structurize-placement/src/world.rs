//! The world placement writes into.

use std::collections::HashMap;

use fastnbt::Value;
use structurize_blueprint::{BlockState, Compound, Pos};

/// The level operations placement needs (`Level` in Java). Positions are world coordinates.
pub trait World {
    fn block(&self, pos: Pos) -> BlockState;
    /// Sets a block (Structurize uses update flag 3). Returns `false` if nothing was changed.
    fn set_block(&mut self, pos: Pos, state: BlockState) -> bool;
    fn remove_block(&mut self, pos: Pos) {
        self.set_block(pos, BlockState::air());
    }
    fn block_entity(&self, pos: Pos) -> Option<Compound>;
    fn set_block_entity(&mut self, pos: Pos, data: Compound);
    fn is_outside_build_height(&self, pos: Pos) -> bool;
    /// `BlockUtils.getFluidForDimension`: water, or lava where water cannot exist.
    fn dimension_fluid(&self) -> BlockState {
        BlockState::new("minecraft:water").with("level", "0")
    }
    fn has_neighbor_signal(&self, _pos: Pos) -> bool {
        false
    }
    /// Whether an entity of this type already stands at exactly this position.
    fn has_entity_at(&self, id: &str, pos: [f64; 3]) -> bool;
    fn add_entity(&mut self, entity: Compound);
    /// Removes non-living, non-item entities inside the block (`AirPlacementHandler`).
    fn remove_non_living_entities_in(&mut self, _pos: Pos) {}
}

/// A sparse in-memory world for tests and tools. Unset positions are air.
#[derive(Debug, Clone)]
pub struct MemoryWorld {
    pub blocks: HashMap<Pos, BlockState>,
    pub block_entities: HashMap<Pos, Compound>,
    pub entities: Vec<Compound>,
    pub min_y: i32,
    pub max_y: i32,
    /// Number of successful `set_block` calls.
    pub writes: usize,
}

impl Default for MemoryWorld {
    fn default() -> Self {
        Self {
            blocks: HashMap::new(),
            block_entities: HashMap::new(),
            entities: Vec::new(),
            min_y: -64,
            max_y: 319,
            writes: 0,
        }
    }
}

impl MemoryWorld {
    pub fn new() -> Self {
        Self::default()
    }

    /// Fills the box `[from, to]` (inclusive) with one block.
    pub fn fill(&mut self, from: Pos, to: Pos, state: &BlockState) {
        for x in from.x.min(to.x)..=from.x.max(to.x) {
            for y in from.y.min(to.y)..=from.y.max(to.y) {
                for z in from.z.min(to.z)..=from.z.max(to.z) {
                    self.set_block(Pos::new(x, y, z), state.clone());
                }
            }
        }
    }
}

/// Vanilla blocks that always carry a block entity, with the block entity id.
pub fn default_block_entity_id(name: &str) -> Option<String> {
    let path = name.strip_prefix("minecraft:")?;
    let id = if path.ends_with("_bed") {
        "bed"
    } else if path.ends_with("_hanging_sign") {
        "hanging_sign"
    } else if path.ends_with("_sign") {
        "sign"
    } else if path.ends_with("_banner") {
        "banner"
    } else if path.ends_with("shulker_box") {
        "shulker_box"
    } else if path.ends_with("_head") || path.ends_with("_skull") {
        "skull"
    } else {
        match path {
            "chest"
            | "trapped_chest"
            | "barrel"
            | "furnace"
            | "smoker"
            | "blast_furnace"
            | "hopper"
            | "dispenser"
            | "dropper"
            | "brewing_stand"
            | "lectern"
            | "campfire"
            | "beehive"
            | "bee_nest"
            | "jukebox"
            | "enchanting_table"
            | "beacon"
            | "bell"
            | "spawner"
            | "ender_chest"
            | "conduit"
            | "comparator"
            | "daylight_detector"
            | "chiseled_bookshelf"
            | "decorated_pot"
            | "end_gateway"
            | "end_portal"
            | "soul_campfire"
            | "command_block"
            | "structure_block"
            | "jigsaw"
            | "sculk_sensor"
            | "calibrated_sculk_sensor"
            | "sculk_catalyst"
            | "sculk_shrieker"
            | "suspicious_sand"
            | "suspicious_gravel" => path,
            _ => return None,
        }
    };
    let id = match id {
        "trapped_chest" => "trapped_chest",
        "soul_campfire" => "campfire",
        "calibrated_sculk_sensor" => "calibrated_sculk_sensor",
        "suspicious_sand" | "suspicious_gravel" => "brushable_block",
        "repeating_command_block" | "chain_command_block" => "command_block",
        other => other,
    };
    Some(format!("minecraft:{id}"))
}

fn entity_pos(e: &Compound) -> Option<[f64; 3]> {
    let Some(Value::List(l)) = e.get("Pos") else {
        return None;
    };
    let v: Vec<f64> = l
        .iter()
        .filter_map(|v| {
            if let Value::Double(d) = v {
                Some(*d)
            } else {
                None
            }
        })
        .collect();
    (v.len() == 3).then(|| [v[0], v[1], v[2]])
}

impl World for MemoryWorld {
    fn block(&self, pos: Pos) -> BlockState {
        self.blocks
            .get(&pos)
            .cloned()
            .unwrap_or_else(BlockState::air)
    }

    fn set_block(&mut self, pos: Pos, state: BlockState) -> bool {
        if self.is_outside_build_height(pos) {
            return false;
        }
        let old = self.block(pos);
        if old == state {
            return false;
        }
        if old.name != state.name {
            self.block_entities.remove(&pos);
        }
        if state.is_air() {
            self.blocks.remove(&pos);
        } else {
            // Like `Level.setBlock`: an `EntityBlock` gets a fresh block entity.
            if old.name != state.name
                && let Some(id) = default_block_entity_id(&state.name)
            {
                let mut te = Compound::new();
                te.insert("id".into(), Value::String(id));
                self.set_block_entity(pos, te);
            }
            self.blocks.insert(pos, state);
        }
        self.writes += 1;
        true
    }

    fn block_entity(&self, pos: Pos) -> Option<Compound> {
        self.block_entities.get(&pos).cloned()
    }

    fn set_block_entity(&mut self, pos: Pos, mut data: Compound) {
        data.insert("x".into(), Value::Int(pos.x));
        data.insert("y".into(), Value::Int(pos.y));
        data.insert("z".into(), Value::Int(pos.z));
        self.block_entities.insert(pos, data);
    }

    fn is_outside_build_height(&self, pos: Pos) -> bool {
        pos.y < self.min_y || pos.y > self.max_y
    }

    fn has_entity_at(&self, id: &str, pos: [f64; 3]) -> bool {
        self.entities.iter().any(|e| {
            matches!(e.get("id"), Some(Value::String(i)) if i == id) && entity_pos(e) == Some(pos)
        })
    }

    fn add_entity(&mut self, entity: Compound) {
        self.entities.push(entity);
    }
}
