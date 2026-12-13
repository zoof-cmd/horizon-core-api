//! Register in the consuming mod's `Hooks::register`, so the SDK owns IDs in its namespace.
pub use crate::pure::worldgen::*;
use mod_api::{DatapackEntry, DatapackField, FeatureContext, FeatureError, FeatureType, feature::RandomSource, Registrar};
use std::marker::PhantomData;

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
