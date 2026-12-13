//! Register in the consuming mod's `Hooks::register`, so the SDK owns IDs in its namespace.
pub use crate::pure::worldgen::*;
use mod_api::{DatapackEntry, DatapackField, FeatureContext, FeatureError, FeatureType, feature::RandomSource, Registrar};
use std::marker::PhantomData;
pub use mod_api::{StructureType, StructurePiece, StructureMirror, StructureRotation, StructureTemplateSnapshot};
use mod_api::{BlockUpdateFlags, LevelRef, ServerHost};
pub use mod_api::{BiomeSource, ChunkGenerator, DimensionSettings};

pub fn register_dimension(r: &mut dyn Registrar, name: &str, settings: DimensionSettings) {
    r.register_dimension(name, settings);
}
pub fn register_chunk_generator(r: &mut dyn Registrar, name: &str, generator: impl ChunkGenerator) {
    r.register_chunk_generator(name, generator);
}
pub fn register_biome_source(r: &mut dyn Registrar, name: &str, source: impl BiomeSource) {
    r.register_biome_source(name, source);
}

impl ResourceKey<Level> {
    pub fn resolve(&self, host: &dyn ServerHost) -> Option<LevelRef> { host.level(self.location()) }
}

/// `true` means the SDK accepted the request, not that travel has completed.
pub fn change_dimension(host: &mut dyn ServerHost, entity: mod_api::EntityRef, target: &ResourceKey<Level>,
    pos: [f64; 3], rotation: Option<[f32; 2]>) -> bool {
    finite_destination(pos, rotation) && entity.teleport_to_level(host, target.location(), pos, rotation)
}
pub struct ServerPlayer(pub mod_api::PlayerRef);
impl ServerPlayer {
    pub fn teleport_to(&self, host: &mut dyn ServerHost, target: &ResourceKey<Level>,
        pos: [f64; 3], rotation: Option<[f32; 2]>) -> bool {
        change_dimension(host, self.0.entity(), target, pos, rotation)
    }
}

pub fn register_structure_type(r: &mut dyn Registrar, name: &str, ty: impl StructureType) {
    r.register_structure_type(name, ty);
}

pub struct StructureTemplateManager;
impl StructureTemplateManager {
    /// Resolve a saved or pack template. The returned positions are already absolute.
    pub fn get(host: &mut dyn ServerHost, key: &ResourceKey<StructureTemplate>, at: [i32; 3],
        rotation: StructureRotation, mirror: StructureMirror) -> Option<StructureTemplateSnapshot> {
        host.structure_template(key.location(), at, rotation, mirror)
    }

    /// Apply a snapshot once. Earlier writes remain on failure; entities and processors are absent.
    pub fn place_in_world(host: &mut dyn ServerHost, level: LevelRef, snapshot: StructureTemplateSnapshot,
        flags: BlockUpdateFlags) -> Result<usize, String> {
        place_snapshot(snapshot.blocks, |block| {
            let pos = block.pos;
            let mut changed = level.set_block(host, pos, block.state, flags)
                .map_err(|e| format!("template block {pos:?}: {e:?}"))?;
            if let Some(data) = block.nbt {
                let entity = host.block_entity(level, pos).ok_or_else(|| format!("missing block entity at {pos:?}"))?;
                changed |= entity.replace_data(host, data)
                    .map_err(|e| format!("template block entity {pos:?}: {e:?}"))?;
            }
            Ok(changed)
        })
    }
}

impl crate::fabric::BiomeModifications {
    /// Supply an explicit modifier ID in the registering mod's namespace.
    pub fn add_feature(r: &mut dyn Registrar, id: &str, selector: BiomeSelector, step: &str,
        key: ResourceKey<PlacedFeature>) -> Result<(), mod_api::BiomeModifierError> {
        let modifier = crate::forge::BiomeModifiers::AddFeaturesBiomeModifier::new(selector, step, &[key])?;
        r.declare_biome_modifier(id, modifier.0)
    }
}

/// The SDK validates schema bounds and supplies defaults before placement.
pub trait FeatureConfiguration: Sized + 'static {
    fn schema() -> Vec<DatapackField>;
    fn decode(entry: &DatapackEntry) -> Result<Self, FeatureError>;
}

pub struct FeaturePlaceContext<'a, FC> {
    pub level: &'a mut dyn FeatureContext,
    pub origin: [i32; 3],
    pub config: FC,
}
impl<FC> FeaturePlaceContext<'_, FC> {
    pub fn random(&mut self) -> &mut dyn RandomSource { self.level.random() }
}
pub trait Feature<FC>: Send + Sync + 'static {
    fn place(&self, context: FeaturePlaceContext<'_, FC>) -> Result<bool, FeatureError>;
}

struct Adapter<F, FC>(F, PhantomData<fn() -> FC>);
impl<FC: FeatureConfiguration, F: Feature<FC>> FeatureType for Adapter<F, FC> {
    fn place(&self, level: &mut dyn FeatureContext, origin: [i32; 3]) -> Result<bool, FeatureError> {
        let config = FC::decode(level.config())?;
        self.0.place(FeaturePlaceContext { level, origin, config })
    }
}
pub fn register_feature<FC: FeatureConfiguration>(r: &mut dyn Registrar, name: &str, feature: impl Feature<FC>) {
    r.register_feature_type(name, FC::schema(), Adapter::<_, FC>(feature, PhantomData));
}
