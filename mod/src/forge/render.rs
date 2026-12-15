//! NeoForge-shaped player and first-person hand render phases.
use crate::forge::BusEvent;
use mod_api::{BlockEntityDrawContext, ClientHost, Hand, HiddenParts, MobRender, PlayerRender, PosedParts};

pub struct PlayerPreArgs<'a> {
    pub host: &'a dyn ClientHost,
    pub player: &'a MobRender<'a>,
    pub who: &'a PlayerRender<'a>,
    pub draw: &'a mut dyn BlockEntityDrawContext,
    pub hidden: &'a mut HiddenParts,
    pub cancelled: bool,
}
pub struct PlayerPostArgs<'a> {
    pub host: &'a dyn ClientHost,
    pub player: &'a MobRender<'a>,
    pub who: &'a PlayerRender<'a>,
    pub parts: Option<&'a PosedParts>,
    pub draw: &'a mut dyn BlockEntityDrawContext,
}
/// Before a living entity is rendered. Cancelling also suppresses name, shadow,
/// leash, outline and all later entity render passes.
pub struct LivingPreArgs<'a> {
    pub host: &'a dyn ClientHost,
    pub entity: &'a MobRender<'a>,
    pub draw: &'a mut dyn BlockEntityDrawContext,
    pub hidden: &'a mut HiddenParts,
    pub cancelled: bool,
}

/// Draw text in the current entity pose. This is not a camera-facing vanilla
/// name tag; callers must position, scale and orient it themselves.
pub fn draw_entity_name(draw: &mut dyn BlockEntityDrawContext, name: &str) -> Result<f32, mod_api::TextFormError> {
    let text = mod_api::Text::literal(name);
    let width = draw.text_width(&text)?;
    draw.text(&text, [-width / 2.0, 0.0], 0xffffff, false, None)
}

#[allow(non_snake_case)]
pub mod RenderLivingEvent {
    use super::*;
    pub struct Pre;
    impl BusEvent for Pre {
        type Args<'a> = LivingPreArgs<'a>;
        fn is_cancelled(args: &Self::Args<'_>) -> bool { args.cancelled }
    }
}
pub struct HandArgs<'a> {
    pub host: &'a dyn ClientHost,
    pub hand: Hand,
    pub translation: &'a mut [f32; 3],
    pub rotation: &'a mut [f32; 3],
    pub scale: &'a mut f32,
    pub draw: &'a mut dyn BlockEntityDrawContext,
    pub cancelled: bool,
}

#[allow(non_snake_case)]
pub mod RenderPlayerEvent {
    use super::*;
    pub struct Pre;
    impl BusEvent for Pre {
        type Args<'a> = PlayerPreArgs<'a>;
        fn is_cancelled(args: &Self::Args<'_>) -> bool { args.cancelled }
    }
    pub struct Post;
    impl BusEvent for Post { type Args<'a> = PlayerPostArgs<'a>; }
}
pub struct RenderHandEvent;
impl BusEvent for RenderHandEvent {
    type Args<'a> = HandArgs<'a>;
    fn is_cancelled(args: &Self::Args<'_>) -> bool { args.cancelled }
}
