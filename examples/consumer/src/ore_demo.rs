//! A short horizontal copper seam; frequency, height and target biomes come from the pack.
use horizon_core_api::worldgen::{self, Feature, FeatureConfiguration, FeaturePlaceContext};
use mod_api::{BlockKey, BlockUpdateFlags, DatapackEntry, DatapackField, DatapackFieldKind,
    DatapackValue, FeatureError, Registrar};

struct Seam { stone: BlockKey, ore: BlockKey }
struct Size(i32);
impl FeatureConfiguration for Size {
    fn schema() -> Vec<DatapackField> {
        vec![DatapackField::with_default("size", DatapackFieldKind::Int { min: 1, max: 8 }, DatapackValue::Int(3))]
    }
    fn decode(entry: &DatapackEntry) -> Result<Self, FeatureError> {
        match entry.get("size") {
            Some(&DatapackValue::Int(n @ 1..=8)) => Ok(Self(n as i32)),
            _ => Err(FeatureError::new(std::io::Error::other("invalid copper seam size"))),
        }
    }
}

impl Feature<Size> for Seam {
    fn place(&self, mut ctx: FeaturePlaceContext<'_, Size>) -> Result<bool, FeatureError> {
        let axis = if ctx.random().next_int_bound(2) == 0 { 0 } else { 2 };
        let stone = ctx.level.state(self.stone);
        let ore = ctx.level.state(self.ore);
        let mut placed = false;
        for i in 0..ctx.config.0 {
            let mut pos = ctx.origin;
            pos[axis] += i - ctx.config.0 / 2;
            if ctx.level.ensure_can_write(pos) && ctx.level.block(pos) == Some(stone) {
                placed |= ctx.level.set_block(pos, ore, BlockUpdateFlags::CLIENTS);
            }
        }
        Ok(placed)
    }
}
pub fn register(r: &mut dyn Registrar) {
    let seam = Seam { stone: r.block_key("minecraft:stone"), ore: r.block_key("minecraft:copper_ore") };
    worldgen::register_feature(r, "seam", seam);
}
