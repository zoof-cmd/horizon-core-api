//! World fluid declarations. Simulation limits match Horizon's `WorldFluid`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Properties {
    pub density: i32,
    pub viscosity: i32,
    pub temperature: i32,
    pub light_level: u8,
    pub can_swim: bool,
    pub can_drown: bool,
}

impl Default for Properties {
    fn default() -> Self {
        Self { density: 1000, viscosity: 1000, temperature: 300, light_level: 0,
            can_swim: true, can_drown: true }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FluidType(pub Properties);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LiquidBlock(pub String);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BucketItem(pub String);

#[derive(Clone, Debug)]
pub struct FlowingFluid {
    source: String,
    flowing: String,
    pub fluid_type: FluidType,
    pub tick_delay: i32,
    pub drop_off: i32,
    pub slope_find_distance: i32,
    pub source_conversion: bool,
    pub bucket: bool,
}

impl FlowingFluid {
    pub fn new(namespace: &str, path: &str) -> Self {
        Self {
            source: format!("{namespace}:{path}"),
            flowing: format!("{namespace}:flowing_{path}"),
            fluid_type: FluidType::default(),
            tick_delay: 5, drop_off: 1, slope_find_distance: 4,
            source_conversion: false, bucket: true,
        }
    }
    pub fn get_source(&self) -> &str { &self.source }
    pub fn get_flowing(&self) -> &str { &self.flowing }
    pub fn get_tick_delay(&self) -> i32 { self.tick_delay }
    pub fn get_drop_off(&self) -> i32 { self.drop_off }
    pub fn get_slope_find_distance(&self) -> i32 { self.slope_find_distance }
    pub fn block(&self) -> LiquidBlock { LiquidBlock(self.source.clone()) }
    pub fn bucket_item(&self) -> Option<BucketItem> {
        self.bucket.then(|| BucketItem(format!("{}_bucket", self.source)))
    }
    /// BaseFlowingFluid's downward replacement rule, for callers doing their own placement.
    pub fn can_be_replaced_with(&self, incoming: &str, downward: bool) -> bool {
        downward && incoming != self.source && incoming != self.flowing
    }
    pub fn check(&self) -> Result<(), &'static str> {
        let (namespace, path) = self.source.split_once(':').ok_or("missing namespace")?;
        let valid = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b"_.-".contains(&b);
        if namespace.is_empty() || !namespace.bytes().all(valid) ||
            path.is_empty() || !path.bytes().all(|b| valid(b) || b == b'/') {
            return Err("invalid fluid id");
        }
        if self.tick_delay < 1 { return Err("tick delay must be positive"); }
        if !(1..=7).contains(&self.drop_off) { return Err("drop off outside 1..=7"); }
        if !(1..=4).contains(&self.slope_find_distance) { return Err("slope search outside 1..=4"); }
        if self.fluid_type.0.light_level > 15 { return Err("light exceeds 15"); }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FluidRenderHandler {
    pub still: String,
    pub flowing: String,
    pub overlay: Option<String>,
    /// ARGB metadata. The world renderer takes tint from the resource pack.
    pub tint: u32,
}
pub type IClientFluidTypeExtensions = FluidRenderHandler;

/// Directed contact rules. The block at the first position is the reaction site.
#[derive(Default)]
pub struct FluidInteractionRegistry {
    rules: std::collections::BTreeMap<String, std::collections::BTreeMap<String, String>>,
}

impl FluidInteractionRegistry {
    pub fn add_interaction(&mut self, fluid: &str, neighbor: &str, block: &str) {
        self.rules.entry(fluid.into()).or_default().insert(neighbor.into(), block.into());
    }
    pub fn result(&self, fluid: &str, pos: [i32; 3], other: &str, neighbor: [i32; 3]) -> Option<&str> {
        let distance: u64 = pos.into_iter().zip(neighbor).map(|(a, b)| u64::from(a.abs_diff(b))).sum();
        if distance != 1 { return None; }
        self.rules.get(fluid)?.get(other).map(String::as_str)
    }
}

pub struct FluidConstants;
impl FluidConstants {
    pub const BUCKET: u64 = 81_000;
    pub const DROPLETS_PER_MB: u64 = Self::BUCKET / 1000;
}

pub fn to_droplets(mb: u32) -> u64 { u64::from(mb) * FluidConstants::DROPLETS_PER_MB }

/// Whole mB only. The caller retains any fractional remainder.
pub fn to_millibuckets(droplets: u64) -> Option<u32> {
    (droplets / FluidConstants::DROPLETS_PER_MB).try_into().ok()
}

/// A single variant, including its components, stored in Fabric droplets.
#[derive(Clone, Debug)]
pub struct SingleFluidStorage<R> {
    capacity: u64,
    fluid: Option<R>,
    amount: u64,
}
impl<R: Clone + Eq> SingleFluidStorage<R> {
    pub fn new(capacity: u64) -> Self { Self { capacity, fluid: None, amount: 0 } }
    pub fn capacity(&self) -> u64 { self.capacity }
    pub fn amount(&self) -> u64 { self.amount }
    pub fn fluid(&self) -> Option<&R> { self.fluid.as_ref() }
    pub fn insert(&mut self, resource: &R, amount: u64, simulate: bool) -> u64 {
        if self.fluid().is_some_and(|stored| stored != resource) { return 0; }
        let moved = amount.min(self.capacity - self.amount);
        if moved != 0 && !simulate {
            self.fluid.get_or_insert_with(|| resource.clone());
            self.amount += moved;
        }
        moved
    }
    pub fn extract(&mut self, resource: &R, amount: u64, simulate: bool) -> u64 {
        if self.fluid() != Some(resource) { return 0; }
        let moved = amount.min(self.amount);
        if !simulate {
            self.amount -= moved;
            if self.amount == 0 { self.fluid = None; }
        }
        moved
    }
}

/// Millibucket view. Only whole mB ever enter the backing store.
#[derive(Clone, Debug)]
pub struct FluidTank<R>(SingleFluidStorage<R>);
impl<R: Clone + Eq> FluidTank<R> {
    pub fn new(capacity: u32) -> Self { Self(SingleFluidStorage::new(to_droplets(capacity))) }
    pub fn capacity(&self) -> u32 { to_millibuckets(self.0.capacity()).expect("u32 capacity") }
    pub fn amount(&self) -> u32 { to_millibuckets(self.0.amount()).expect("bounded by capacity") }
    pub fn fluid(&self) -> Option<&R> { self.0.fluid() }
    pub fn fill(&mut self, fluid: &R, amount: u32, simulate: bool) -> u32 {
        to_millibuckets(self.0.insert(fluid, to_droplets(amount), simulate)).expect("bounded by request")
    }
    pub fn drain(&mut self, amount: u32, simulate: bool) -> Option<(R, u32)> {
        let fluid = self.fluid()?.clone();
        let moved = self.0.extract(&fluid, to_droplets(amount), simulate);
        (moved != 0).then_some((fluid, to_millibuckets(moved)?))
    }
}
