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
