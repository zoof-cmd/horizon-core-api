//! Narrow adapters to the drawing contexts supplied by the SDK.
pub use crate::pure::pose::{Axis, Matrix3f, Matrix4f, Pose, PoseStack, Quaternionf};
pub use crate::pure::render_primitives::{LightTexture, OverlayTexture};

pub struct LevelRenderer;
impl LevelRenderer {
    /// World-space line box; SDK submission validates the whole batch atomically.
    pub fn render_line_box(draw: &mut dyn mod_api::WorldDrawContext, min: [f64;3], max: [f64;3], color: u32, width: f32, depth: mod_api::WorldDepth) -> Result<(), mod_api::DrawError> {
        let lines = crate::pure::render_primitives::line_box(min,max).map(|(a,b)| mod_api::WorldLine::new(a,b,color,width,depth));
        draw.lines(&lines)
    }
}
pub struct ItemRenderer;
impl ItemRenderer {
    pub fn render_static(draw: &mut dyn mod_api::BlockEntityDrawContext, stack: &mod_api::ItemStack, display: mod_api::ItemDisplayContext, owner_yaw: Option<f32>, seed: i32) -> bool {
        draw.item(stack, display, owner_yaw, seed)
    }
}
pub struct BlockRenderDispatcher;
impl BlockRenderDispatcher {
    pub fn render_single_block(draw: &mut dyn mod_api::BlockEntityDrawContext, block: mod_api::BlockKey, properties: &[(&str,&str)]) -> bool {
        draw.block(block, properties)
    }
}
