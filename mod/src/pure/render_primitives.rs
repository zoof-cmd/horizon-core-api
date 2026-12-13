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
