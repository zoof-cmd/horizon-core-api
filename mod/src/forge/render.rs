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
