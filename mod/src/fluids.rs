//! Register world fluids with the owning consumer's registrar.
pub use crate::pure::fluids::*;
use mod_api::{FluidKey, FluidModel, Registrar, WorldFluid};
use std::collections::BTreeMap;
use std::sync::{LazyLock, RwLock};
pub use mod_api::{FluidResource as FluidVariant, FluidStack};
use mod_api::{HostTransaction, ResourceHandler, ServerHost};
pub use mod_api::fluid_util::{try_pickup_world_fluid, try_place_fluid};

/// Read the actual replacement decision, including vanilla fluid rules.
pub fn can_be_replaced_with(host: &dyn mod_api::Host, level: mod_api::LevelRef,
    pos: [i32; 3], incoming: FluidKey, direction: mod_api::Direction) -> Option<bool> {
    level.fluid_can_be_replaced_with(host, pos, incoming, direction)
}

impl FluidInteractionRegistry {
    /// Apply a rule between two standalone liquid blocks, by block id. Call from
    /// a server callback with known positions. Never replace a waterlogged host.
    pub fn try_interact(&self, host: &mut dyn ServerHost, level: mod_api::LevelRef,
        pos: [i32; 3], neighbor: [i32; 3], flags: mod_api::BlockUpdateFlags)
        -> Result<bool, mod_api::LevelWriteError> {
        let Some(first) = level.block_state(host, pos) else { return Ok(false) };
        let Some(second) = level.block_state(host, neighbor) else { return Ok(false) };
        let a = first.block().id(host);
        let b = second.block().id(host);
        let Some(result) = self.result(&a, pos, &b, neighbor) else { return Ok(false) };
        if host.fluid_key(&a).is_none() || host.fluid_key(&b).is_none() { return Ok(false); }
        let Some(state) = host.block_state_id(result) else { return Ok(false) };
        level.set_block(host, pos, state, flags)
    }
}

pub trait IFluidHandler {
    fn fill(&mut self, stack: &FluidStack, simulate: bool) -> u32;
    fn drain(&mut self, amount: u32, simulate: bool) -> Option<FluidStack>;
}

pub struct FluidTank(crate::pure::fluids::FluidTank<FluidVariant>);
pub type SingleFluidStorage = crate::pure::fluids::SingleFluidStorage<FluidVariant>;

impl FluidTank {
    pub fn new(capacity: u32) -> Self { Self(crate::pure::fluids::FluidTank::new(capacity)) }
    pub fn capacity(&self) -> u32 { self.0.capacity() }
    pub fn amount(&self) -> u32 { self.0.amount() }
    pub fn fluid(&self) -> Option<FluidStack> {
        self.0.fluid().map(|variant| variant.to_stack(self.amount()))
    }
}

impl IFluidHandler for FluidTank {
    fn fill(&mut self, stack: &FluidStack, simulate: bool) -> u32 {
        self.0.fill(&FluidVariant::of(stack), stack.amount, simulate)
    }
    fn drain(&mut self, amount: u32, simulate: bool) -> Option<FluidStack> {
        self.0.drain(amount, simulate).map(|(variant, n)| variant.to_stack(n))
    }
}

/// One tank of a live SDK capability. Simulated calls roll back the host transaction.
pub struct HandlerTank<'a> {
    pub host: &'a mut dyn ServerHost,
    pub handler: &'a dyn ResourceHandler<FluidVariant>,
    pub index: usize,
}
impl IFluidHandler for HandlerTank<'_> {
    fn fill(&mut self, stack: &FluidStack, simulate: bool) -> u32 {
        let variant = FluidVariant::of(stack);
        if simulate {
            return crate::transfer::simulate_insert(self.host, self.handler, self.index, &variant, stack.amount);
        }
        self.host.transaction(|host, tx| {
            Ok::<_, ()>(self.handler.insert(host, tx, self.index, &variant, stack.amount))
        }).unwrap_or(0)
    }
    fn drain(&mut self, amount: u32, simulate: bool) -> Option<FluidStack> {
        let variant = self.handler.resource(self.host, self.index)?;
        let moved = self.host.transaction(|host, tx| {
            let n = self.handler.extract(host, tx, self.index, &variant, amount);
            if simulate { Err(n) } else { Ok(n) }
        }).unwrap_or_else(|n| n);
        (moved != 0).then(|| variant.to_stack(moved))
    }
}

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
