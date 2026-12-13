//! Client render and tooltip callbacks. Register once from the consumer mod's register hook.
//! Callback arguments are borrowed only for this dispatch, in registration order.
use crate::pure::event::Event;
use mod_api::*;
use std::sync::Arc;

pub type ItemTooltipEventCallback = dyn Fn(&dyn ClientHost, &mut ItemTooltipEvent<'_>) + Send + Sync;
pub static ITEM_TOOLTIP: Event<ItemTooltipEventCallback> = Event::new();
impl Event<ItemTooltipEventCallback> {
    pub fn register(&self, listener: impl Fn(&dyn ClientHost, &mut ItemTooltipEvent<'_>) + Send + Sync + 'static) {
        self.register_arc(Arc::new(listener));
    }
}

pub type ScreenRenderPostEventCallback = dyn Fn(&dyn ClientHost, &mut ScreenRenderPostEvent<'_>) + Send + Sync;
pub static SCREEN_RENDER_POST: Event<ScreenRenderPostEventCallback> = Event::new();
impl Event<ScreenRenderPostEventCallback> {
    pub fn register(&self, listener: impl Fn(&dyn ClientHost, &mut ScreenRenderPostEvent<'_>) + Send + Sync + 'static) {
        self.register_arc(Arc::new(listener));
    }
}

pub type GuiLayerDrawEventCallback = dyn Fn(&dyn ClientHost, &mut GuiLayerDrawEvent<'_>) + Send + Sync;
pub static GUI_LAYER_DRAW: Event<GuiLayerDrawEventCallback> = Event::new();
impl Event<GuiLayerDrawEventCallback> {
    pub fn register(&self, listener: impl Fn(&dyn ClientHost, &mut GuiLayerDrawEvent<'_>) + Send + Sync + 'static) {
        self.register_arc(Arc::new(listener));
    }
}

pub type RegisterGuiLayersEventCallback = dyn Fn(&RegistrationContext, &mut RegisterGuiLayersEvent<'_>) + Send + Sync;
pub static REGISTER_GUI_LAYERS: Event<RegisterGuiLayersEventCallback> = Event::new();
impl Event<RegisterGuiLayersEventCallback> {
    pub fn register(&self, listener: impl Fn(&RegistrationContext, &mut RegisterGuiLayersEvent<'_>) + Send + Sync + 'static) {
        self.register_arc(Arc::new(listener));
    }
}

/// Append-only creative tab entries, dispatched on the client when a tab is built.
pub type CreativeTabCallback = dyn Fn(&dyn ClientHost, &mut BuildCreativeModeTabContentsEvent<'_>) + Send + Sync;
pub static CREATIVE_TAB_CONTENTS: Event<CreativeTabCallback> = Event::new();
impl Event<CreativeTabCallback> {
    pub fn register(&self, listener: impl Fn(&dyn ClientHost, &mut BuildCreativeModeTabContentsEvent<'_>) + Send + Sync + 'static) {
        self.register_arc(Arc::new(listener));
    }
}
