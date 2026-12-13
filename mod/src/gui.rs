//! Mojang-shaped GUI drawing over the SDK's hook-scoped drawing context.
use mod_api::{DrawContext, GuiClipRefusal, GuiDraw, ItemStack, Text, TextFormError};
use mod_api::client::hud_layout::Blend;

pub struct GuiGraphics<'a> {
    draw: &'a mut dyn DrawContext,
}
impl<'a> GuiGraphics<'a> {
    pub fn new(draw: &'a mut dyn DrawContext) -> Self { Self { draw } }
    /// Draw text and return the right edge measured by the SDK font.
    pub fn draw_string(&mut self, text: &str, x: f32, y: f32, argb: u32, shadow: bool) -> f32 {
        let end = x + self.draw.text_width(text);
        self.draw.text(text, [x, y], argb, shadow);
        end
    }
    pub fn draw_centered_string(&mut self, text: &str, center_x: f32, y: f32, argb: u32, shadow: bool) {
        let x = center_x - self.draw.text_width(text) / 2.0;
        self.draw.text(text, [x, y], argb, shadow);
    }
    /// Draw a styled or translatable SDK component without flattening it.
    pub fn draw_component(&mut self, text: &Text, x: i32, y: i32, argb: u32, shadow: bool) -> Result<(), TextFormError> {
        self.draw.gui_paint(&[GuiDraw::Text { text: text.clone(), x, y, color: argb, shadow }])
    }
    /// Measure using the client's language and font before drawing.
    pub fn draw_centered_component(&mut self, host: &dyn mod_api::ClientHost, text: &Text, center_x: i32, y: i32, argb: u32, shadow: bool) -> Result<(), TextFormError> {
        let width = host.text_width(text)?;
        self.draw_component(text, center_x.saturating_sub(width / 2), y, argb, shadow)
    }
    pub fn fill(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, argb: u32) {
        self.draw.fill(crate::pure::gui::fill_rect(x0, y0, x1, y1), argb);
    }
    /// Draw a GUI sprite; source and destination rectangles are `[x, y, width, height]`.
    pub fn blit_sprite(&mut self, sprite: &str, src: [f32; 4], dst: [f32; 4], tint: Option<u32>) -> bool {
        self.draw.sprite(sprite, src, dst, tint)
    }
    /// Draw a texture path under `textures/`, without `.png`.
    pub fn blit(&mut self, texture: &str, dst: [i32; 4], uv: [f32; 2], src: [i32; 2], tex: [i32; 2], color: u32) -> Result<(), TextFormError> {
        self.draw.gui_paint(&[GuiDraw::Blit {
            texture: texture.to_owned().into(), blend: Blend::Textured,
            x: dst[0], y: dst[1], w: dst[2], h: dst[3], uv, src, tex, color,
        }])
    }
    pub fn render_item(&mut self, stack: &ItemStack, x: f32, y: f32) -> bool {
        self.draw.item_stack(stack, [x, y], 16.0)
    }
    /// Draw only slot decorations. `None` uses the stack count; `Some("")`
    /// suppresses the count. Does not draw the item a second time.
    pub fn render_item_decorations(&mut self, stack: &ItemStack, x: f32, y: f32, text: Option<&str>) {
        crate::pure::gui::item_decorations(stack, [x, y], text, |stack, at, text| {
            self.draw.gui_draw_item_decorations_with(stack, at, text);
        });
    }
    pub fn render_tooltip(&mut self, lines: &[Text], x: f32, y: f32) -> Result<(), TextFormError> {
        self.draw.gui_tooltip(lines, [x, y])
    }
    pub fn enable_scissor(&mut self, x0: i32, y0: i32, x1: i32, y1: i32) -> Result<(), GuiClipRefusal> {
        self.draw.push_clip(crate::pure::gui::scissor_rect(x0, y0, x1, y1))
    }
    pub fn disable_scissor(&mut self) -> Result<(), GuiClipRefusal> { self.draw.pop_clip() }
    pub fn pose(&mut self) -> GuiPose<'_> { GuiPose { draw: self.draw } }
}

/// The SDK's translation-only GUI pose stack; save and restore it within a hook.
pub struct GuiPose<'a> { draw: &'a mut dyn DrawContext }
impl GuiPose<'_> {
    pub fn push(&mut self) -> bool { self.draw.push_translation() }
    pub fn pop(&mut self) -> bool { self.draw.pop_translation() }
    pub fn translate(&mut self, x: f32, y: f32) -> bool { self.draw.translate([x, y]) }
}
