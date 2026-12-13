//! Register world fluids with the owning consumer's registrar.
pub use crate::pure::fluids::*;
use mod_api::{FluidKey, FluidModel, Registrar, WorldFluid};
use std::collections::BTreeMap;
use std::sync::{LazyLock, RwLock};

static SWIM: LazyLock<RwLock<BTreeMap<String, bool>>> = LazyLock::new(RwLock::default);
static MODELS: LazyLock<RwLock<BTreeMap<String, FluidRenderHandler>>> = LazyLock::new(RwLock::default);

impl FlowingFluid {
    /// Horizon creates the source, flowing form, liquid block and optional bucket together.
    pub fn register(&self, registrar: &mut dyn Registrar) -> Result<FluidKey, &'static str> {
        self.check()?;
        let (_, path) = self.get_source().split_once(':').ok_or("missing namespace")?;
        let mut settings = WorldFluid::default();
        settings.tick_delay = self.tick_delay;
        settings.drop_off = self.drop_off;
        settings.slope_find_distance = self.slope_find_distance;
        settings.source_conversion = self.source_conversion;
        settings.bucket = self.bucket;
        let key = registrar.declare_world_fluid(path, settings);
        let mut rules = SWIM.write().expect("swim rules");
        for id in [self.get_source(), self.get_flowing()] {
            rules.insert(id.into(), self.fluid_type.0.can_swim);
        }
        Ok(key)
    }
}

pub(crate) fn swim(id: &str) -> Option<bool> {
    SWIM.read().expect("swim rules").get(id).copied()
}

pub struct FluidRenderHandlerRegistry;
impl FluidRenderHandlerRegistry {
    pub fn register(fluid: &FlowingFluid, handler: FluidRenderHandler) {
        MODELS.write().expect("fluid models").insert(fluid.get_source().into(), handler);
    }
    pub fn get(fluid: &FlowingFluid) -> Option<FluidRenderHandler> {
        MODELS.read().expect("fluid models").get(fluid.get_source()).cloned()
    }
}

pub(crate) fn models(out: &mut Vec<FluidModel>) {
    for (id, handler) in MODELS.read().expect("fluid models").iter() {
        let mut model = FluidModel::default();
        model.fluid = id.clone();
        model.still = Some(handler.still.clone());
        model.flowing = Some(handler.flowing.clone());
        model.overlay = handler.overlay.clone();
        out.push(model);
    }
}
