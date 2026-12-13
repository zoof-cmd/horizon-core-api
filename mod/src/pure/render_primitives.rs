//! Portable packing constants and line-box geometry, independent of the game.

pub struct LightTexture;
impl LightTexture {
    pub const FULL_BRIGHT: u32 = 0x00f000f0;
    /// Vanilla's packed block/sky light, with the same bit placement.
    pub const fn pack(block: u32, sky: u32) -> u32 { (block << 4) | (sky << 20) }
}
pub struct OverlayTexture;
impl OverlayTexture {
    pub const NO_OVERLAY: u32 = 10 << 16;
    pub const fn pack(u: u32, v: u32) -> u32 { u | (v << 16) }
}
/// Twelve edges in world coordinates; no implicit camera or pose transform.
pub fn line_box(min: [f64;3], max: [f64;3]) -> [([f64;3],[f64;3]);12] {
    let [x0,y0,z0]=min; let [x1,y1,z1]=max;
    let p=[[x0,y0,z0],[x1,y0,z0],[x1,y0,z1],[x0,y0,z1],[x0,y1,z0],[x1,y1,z0],[x1,y1,z1],[x0,y1,z1]];
    [(p[0],p[1]),(p[1],p[2]),(p[2],p[3]),(p[3],p[0]),(p[4],p[5]),(p[5],p[6]),(p[6],p[7]),(p[7],p[4]),(p[0],p[4]),(p[1],p[5]),(p[2],p[6]),(p[3],p[7])]
}

/// Captured vertices are not drawn until explicitly submitted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RenderType { Lines, EntityCutout, EntityTranslucent, EntitySolid }
impl RenderType {
    pub fn lines() -> Self { Self::Lines }
    pub fn entity_cutout() -> Self { Self::EntityCutout }
    pub fn entity_translucent() -> Self { Self::EntityTranslucent }
    pub fn entity_solid() -> Self { Self::EntitySolid }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Vertex {
    pub position: [f32;3],
    pub color: u32,
    pub uv: Option<[f32;2]>,
    pub overlay: Option<u32>,
    pub light: Option<u32>,
    pub normal: Option<[f32;3]>,
}
#[derive(Default, Debug)]
pub struct VertexConsumer { pub vertices: Vec<Vertex> }
impl VertexConsumer {
    pub fn add_vertex(&mut self, pose: &super::pose::Matrix4f, x:f32, y:f32, z:f32) -> &mut Self {
        self.vertices.push(Vertex { position: pose.transform_point([x,y,z]), color: 0xffffffff, uv: None, overlay: None, light: None, normal: None });
        self
    }
    pub fn set_color(&mut self, argb:u32) -> &mut Self { if let Some(v)=self.vertices.last_mut() { v.color=argb; } self }
    pub fn set_uv(&mut self, u:f32, v:f32) -> &mut Self { if let Some(vertex)=self.vertices.last_mut() { vertex.uv=Some([u,v]); } self }
    pub fn set_overlay(&mut self, value:u32) -> &mut Self { if let Some(v)=self.vertices.last_mut() { v.overlay=Some(value); } self }
    pub fn set_light(&mut self, value:u32) -> &mut Self { if let Some(v)=self.vertices.last_mut() { v.light=Some(value); } self }
    pub fn set_normal(&mut self, x:f32,y:f32,z:f32) -> &mut Self { if let Some(v)=self.vertices.last_mut() { v.normal=Some([x,y,z]); } self }
}
#[derive(Debug, PartialEq, Eq)]
pub enum BufferError { UnsupportedRenderType, IncompleteLine, UnsupportedAttributes, GradientLine }
/// A single render-type batch; unsupported attributes are refused, not ignored.
pub struct MultiBufferSource { pub render_type: RenderType, pub consumer: VertexConsumer }
impl MultiBufferSource {
    pub fn new(render_type: RenderType) -> Self { Self { render_type, consumer: VertexConsumer::default() } }
    pub fn get_buffer(&mut self) -> &mut VertexConsumer { &mut self.consumer }
    pub fn lines(&self) -> Result<Vec<([f64;3],[f64;3],u32)>, BufferError> {
        if self.render_type != RenderType::Lines { return Err(BufferError::UnsupportedRenderType); }
        if self.consumer.vertices.len() % 2 != 0 { return Err(BufferError::IncompleteLine); }
        let mut out=Vec::with_capacity(self.consumer.vertices.len()/2);
        for pair in self.consumer.vertices.chunks_exact(2) {
            if pair.iter().any(|v| v.uv.is_some() || v.overlay.is_some() || v.light.is_some() || v.normal.is_some()) { return Err(BufferError::UnsupportedAttributes); }
            if pair[0].color != pair[1].color { return Err(BufferError::GradientLine); }
            out.push((pair[0].position.map(f64::from),pair[1].position.map(f64::from),pair[0].color));
        }
        Ok(out)
    }
}
