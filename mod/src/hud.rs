//! HUD layer registration and event-bus adapters.
use mod_api::{ClientHost, DrawContext, GuiLayer, GuiLayerDrawEvent, GuiLayerPlacement, RegistrationContext};
use crate::forge::BusEvent;

pub struct VanillaGuiLayers;
impl VanillaGuiLayers { pub const HOTBAR: &'static str = "minecraft:hotbar"; }

pub struct RegisterArgs<'a> {
    pub context: &'a RegistrationContext,
    pub layers: &'a mut Vec<GuiLayer>,
}
impl RegisterArgs<'_> {
    /// Register a layer and its callback once during `register_gui_layers`.
    pub fn register_above(
        &mut self, target: &str, id: &str,
        callback: impl Fn(&dyn ClientHost, &mut GuiLayerDrawEvent<'_>) + Send + Sync + 'static,
    ) -> bool {
        if self.layers.iter().any(|layer| layer.id == id) { return false; }
        self.layers.push(GuiLayer { id: id.to_owned(), placement: GuiLayerPlacement::Above(target.to_owned()) });
        let id = id.to_owned();
        crate::client::GUI_LAYER_DRAW.register(move |host, event| {
            if event.layer == id { callback(host, event); }
        });
        true
    }
}
pub struct RegisterGuiLayersEvent;
impl BusEvent for RegisterGuiLayersEvent { type Args<'a> = RegisterArgs<'a>; }

pub struct LayerArgs<'a> {
    pub host: &'a dyn ClientHost,
    pub layer: &'a str,
    pub draw: &'a mut dyn DrawContext,
    pub cancelled: bool,
}
#[allow(non_snake_case)]
pub mod RenderGuiLayerEvent {
    pub struct Pre;
    impl crate::forge::BusEvent for Pre {
        type Args<'a> = super::LayerArgs<'a>;
        fn is_cancelled(args: &Self::Args<'_>) -> bool { args.cancelled }
    }
    pub struct Post;
    impl crate::forge::BusEvent for Post { type Args<'a> = super::LayerArgs<'a>; }
}

pub type HudCallback = dyn Fn(&dyn ClientHost, &mut mod_api::GuiRenderPostEvent<'_>) + Send + Sync;
pub static HUD_RENDER: crate::pure::event::Event<HudCallback> = crate::pure::event::Event::new();
impl crate::pure::event::Event<HudCallback> {
    pub fn register(&self, callback: impl Fn(&dyn ClientHost, &mut mod_api::GuiRenderPostEvent<'_>) + Send + Sync + 'static) {
        self.register_arc(std::sync::Arc::new(callback));
    }
}
