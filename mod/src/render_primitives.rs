//! Narrow adapters to the drawing contexts supplied by the SDK.
pub use crate::pure::pose::{Axis, Matrix3f, Matrix4f, Pose, PoseStack, Quaternionf};
pub use crate::pure::render_primitives::{BufferError, LightTexture, MultiBufferSource, OverlayTexture, RenderType, VertexConsumer};

/// Mirrors operations onto the SDK stack. `last()` is relative to the SDK pose
/// at construction, which the SDK cannot read. Draw without changing transforms
/// through `draw()`. Unclosed pushes are popped on drop.
pub struct DrawPoseStack<'a> {
    draw: &'a mut dyn mod_api::BlockEntityDrawContext,
    pose: PoseStack,
    depth: usize,
}
impl<'a> DrawPoseStack<'a> {
    pub fn new(draw: &'a mut dyn mod_api::BlockEntityDrawContext) -> Self {
        Self { draw, pose: PoseStack::new(), depth: 0 }
    }
    /// Do not call SDK transform-stack methods through this reference.
    pub fn draw(&mut self) -> &mut dyn mod_api::BlockEntityDrawContext { self.draw }
    pub fn last(&self) -> &Pose { self.pose.last() }
    pub fn push_pose(&mut self) { self.draw.push(); self.pose.push_pose(); self.depth += 1; }
    pub fn pop_pose(&mut self) -> bool {
        if self.depth == 0 { return false; }
        self.draw.pop(); self.pose.pop_pose(); self.depth -= 1; true
    }
    pub fn translate(&mut self, x:f32, y:f32, z:f32) {
        self.draw.translate([x,y,z]); self.pose.translate(x,y,z);
    }
    pub fn scale(&mut self, x:f32, y:f32, z:f32) {
        self.draw.scale([x,y,z]); self.pose.scale(x,y,z);
    }
    /// Normalizes finite nonzero rotations; invalid input changes neither stack.
    pub fn mul_pose(&mut self, rotation: Quaternionf) -> bool {
        let Some((normalized, axis, degrees)) = rotation.normalized_axis_angle() else { return false; };
        self.draw.rotate_about(axis, degrees, [0.;3]);
        self.pose.mul_pose(normalized);
        true
    }
}
impl Drop for DrawPoseStack<'_> {
    fn drop(&mut self) { while self.depth > 0 { self.draw.pop(); self.depth -= 1; } }
}

/// Submit a validated line batch. Unsupported Java material/vertex attributes
/// are rejected before the SDK is called; on draw refusal the SDK is atomic.
pub fn submit_lines(draw: &mut dyn mod_api::WorldDrawContext, source: &MultiBufferSource, width: f32, depth: mod_api::WorldDepth) -> Result<(), SubmitLinesError> {
    let lines = source.lines().map_err(SubmitLinesError::Buffer)?;
    let lines: Vec<_> = lines.into_iter().map(|(a,b,color)| mod_api::WorldLine::new(a,b,color,width,depth)).collect();
    draw.lines(&lines).map_err(SubmitLinesError::Draw)
}
#[derive(Debug)]
pub enum SubmitLinesError { Buffer(BufferError), Draw(mod_api::DrawError) }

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
