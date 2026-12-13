//! Attach a client renderer to a native block entity type during registration.
use mod_api::*;
use std::sync::OnceLock;

pub struct RenderBlockEntity<'a> {
    pub host: &'a dyn ClientHost,
    pub pos: [i32; 3],
    pub state: BlockState,
    pub nbt: &'a Compound,
}

pub trait BlockEntityRenderer: Send + Sync + 'static {
    /// The SDK combines the pose stack and buffers into `draw`.
    fn render(&self, be: RenderBlockEntity<'_>, partial_tick: f32,
        draw: &mut dyn BlockEntityDrawContext, light: u32);
    fn should_render_off_screen(&self) -> bool { false }
    fn get_view_distance(&self) -> f64 { 64.0 }
    fn on_chunk_unloaded(&self, _dimension: &str, _pos: [i32; 3]) {}
}

pub struct BlockEntityRenderers<'a>(&'a mut dyn Registrar);

/// Draw a previously baked Bedrock model with its feet at `origin` in block-local units.
/// Returns the SDK sprite lookup result. No animation or model cloning per frame.
pub fn draw_bedrock_model(draw: &mut dyn BlockEntityDrawContext, model: &ModelPart,
    sprite: &str, origin: [f32; 3], scale: f32, tint: u32) -> bool {
    let mut poses = crate::bedrock::DrawPoseStack::new(draw);
    poses.push_pose();
    draw_bedrock_in_pose(&mut poses, model, sprite, origin, scale, tint)
}

pub(crate) fn draw_bedrock_in_pose(poses: &mut crate::bedrock::DrawPoseStack<'_>, model: &ModelPart,
    sprite: &str, [x, y, z]: [f32; 3], scale: f32, tint: u32) -> bool {
    poses.translate(x, y, z);
    poses.scale(-scale, -scale, scale);
    // Bedrock ground is at y=24 model pixels in the baked Java pose.
    poses.translate(0.0, -1.5, 0.0);
    poses.draw().model_part(model, sprite, tint)
}

impl<'a> BlockEntityRenderers<'a> {
    pub fn new(registrar: &'a mut dyn Registrar) -> Self { Self(registrar) }
    pub fn register<R: BlockEntityRenderer>(&mut self, kind: &BlockEntityTypeKey,
        provider: impl Fn() -> R + Send + Sync + 'static) -> Result<(), BlockEntityPartError> {
        self.0.block_entity_part(kind, RendererPart {
            create: Box::new(move || Box::new(provider())),
            renderer: OnceLock::new(),
        })
    }
    pub fn register_block_entity_renderer<R: BlockEntityRenderer>(&mut self, kind: &BlockEntityTypeKey,
        provider: impl Fn() -> R + Send + Sync + 'static) -> Result<(), BlockEntityPartError> {
        self.register(kind, provider)
    }
}

struct RendererPart {
    create: Box<dyn Fn() -> Box<dyn BlockEntityRenderer> + Send + Sync>,
    renderer: OnceLock<Box<dyn BlockEntityRenderer>>,
}
impl RendererPart {
    fn get(&self) -> &dyn BlockEntityRenderer {
        self.renderer.get_or_init(|| (self.create)()).as_ref()
    }
}
#[mod_api::horizon_part]
impl BlockPart for RendererPart {}
#[mod_api::horizon_part]
impl BlockEntityPart for RendererPart {
    fn on_chunk_unloaded(&self, side: HostSide<'_>, event: &mut OnChunkUnloadedEvent<'_>) {
        if let (HostSide::Client(host), Some(renderer)) = (side, self.renderer.get()) {
            renderer.on_chunk_unloaded(host.dimension(), event.pos);
        }
    }
    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        let draw = &mut *event.draw;
        let be = RenderBlockEntity { host, pos: event.pos, state: event.state, nbt: &event.entity.nbt };
        let (partial, light) = (draw.partial(), draw.light());
        draw.push();
        self.get().render(be, partial, draw, light);
        draw.pop();
    }
    fn block_entity_view_distance(&self, _: &dyn ClientHost, event: &mut BlockEntityViewDistanceEvent<'_>) {
        event.distance = self.get().get_view_distance();
    }
    fn block_entity_render_bounding_box(&self, _: &dyn ClientHost, event: &mut BlockEntityRenderBoundingBoxEvent<'_>) {
        if self.get().should_render_off_screen() {
            *event.bounds = [f32::NEG_INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY,
                f32::INFINITY, f32::INFINITY, f32::INFINITY];
        }
    }
}
