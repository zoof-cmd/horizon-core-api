//! Horizon Core API: a Fabric-API- and NeoForge-shaped library for Horizon native mods.
//!
//! A mod declares `horizon_core_api = "^0.1"` under `[dependencies]` in its `horizon-mod.toml` and calls
//! either layer:
//!
//! - [`fabric`]: Fabric API's names (`ServerTickEvents::END_SERVER_TICK.register(..)`);
//! - [`forge`]: NeoForge's names (`NeoForge::EVENT_BUS.add_listener::<ServerTickEvent::Post>(..)`).
//!
//! Both sit on one game-free core ([`pure`]). Only this library hooks into the game: a mod that uses it
//! needs no hooks or mixins of its own for what the library offers. What a call does not do yet is
//! listed in [`pure::support::SUPPORT`].

pub mod interaction;
pub mod components;
pub mod entity_menu;
pub mod client;
pub mod gui;
pub mod hud;
pub mod tooltips;
pub mod component;
pub mod item_models;
pub mod screens;
pub mod curios;
pub mod geckolib;
pub mod bedrock;
pub mod network;
pub mod resources;
pub mod attachments;
pub mod transfer;
pub mod fabric;
pub mod forge;
pub mod pure;
pub use pure::trinkets;

pub use pure::support::{SUPPORT, Support, SupportEntry, support_of};

use forge::event::entity::player::{PlayerArgs, PlayerEvent};
use forge::event::tick::{ClientTickArgs, ClientTickEvent, ServerTickArgs, ServerTickEvent};
use forge::{BusEvent, NeoForge};
use mod_api::{
    ClientHost, ClientTickPostEvent, ClientTickPreEvent, Hooks, PlayerLoggedInEvent, PlayerLoggedOutEvent,
    ServerHost, ServerTickPhase,
};

/// This library's mod id.
pub const MOD_ID: &str = "horizon_core_api";

/// Posts `E` on the game bus only when something listens, so an unused event costs one lookup.
fn post<'a, E: BusEvent>(mut args: E::Args<'a>) {
    if NeoForge::EVENT_BUS.has_listener::<E>() {
        NeoForge::EVENT_BUS.post::<E>(&mut args);
    }
}

#[derive(Default)]
struct HorizonCoreApi;

#[mod_api::horizon_mod]
impl Hooks for HorizonCoreApi {
    fn render_tooltip_texture(&self, host: &dyn ClientHost, event: &mut mod_api::RenderTooltipTextureEvent<'_>) {
        post::<tooltips::RenderTooltipEvent::Texture>(tooltips::TextureArgs {
            host, stack: event.stack, texture: event.texture, background: &mut event.background,
            border_top: &mut event.border_top, border_bottom: &mut event.border_bottom,
        });
    }
    fn screen_init_post(&self, host: &dyn ClientHost, event: &mut mod_api::ScreenInitPostEvent<'_>) {
        for cb in screens::INIT.listeners() { cb(host, event); }
    }
    fn screen_key_pressed_pre(&self, host: &dyn ClientHost, event: &mut mod_api::ScreenKeyPressedPreEvent<'_>) -> mod_api::Flow {
        if event.cancelled || screens::KEY.any_listener(|cb| matches!(cb(host, event), mod_api::Flow::Cancel) || event.cancelled) { mod_api::Flow::Cancel } else { mod_api::Flow::Continue }
    }
    fn screen_char_typed_pre(&self, host: &dyn ClientHost, event: &mut mod_api::ScreenCharTypedPreEvent<'_>) -> mod_api::Flow {
        if event.cancelled || screens::CHAR.any_listener(|cb| matches!(cb(host, event), mod_api::Flow::Cancel) || event.cancelled) { mod_api::Flow::Cancel } else { mod_api::Flow::Continue }
    }
    fn screen_mouse_button_pressed_pre(&self, host: &dyn ClientHost, event: &mut mod_api::ScreenMouseButtonPressedPreEvent<'_>) -> mod_api::Flow {
        if event.cancelled || screens::MOUSE.any_listener(|cb| matches!(cb(host, event), mod_api::Flow::Cancel) || event.cancelled) { mod_api::Flow::Cancel } else { mod_api::Flow::Continue }
    }
    fn screen_mouse_button_released_pre(&self, host: &dyn ClientHost, event: &mut mod_api::ScreenMouseButtonReleasedPreEvent<'_>) -> mod_api::Flow {
        if event.cancelled || screens::RELEASE.any_listener(|cb| matches!(cb(host, event), mod_api::Flow::Cancel) || event.cancelled) { mod_api::Flow::Cancel } else { mod_api::Flow::Continue }
    }
    fn screen_mouse_dragged_pre(&self, host: &dyn ClientHost, event: &mut mod_api::ScreenMouseDraggedPreEvent<'_>) -> mod_api::Flow {
        if event.cancelled || screens::DRAG.any_listener(|cb| matches!(cb(host, event), mod_api::Flow::Cancel) || event.cancelled) { mod_api::Flow::Cancel } else { mod_api::Flow::Continue }
    }

    fn register_range_select_item_model_property(&self, context: &mod_api::RegistrationContext, event: &mut mod_api::RegisterRangeSelectItemModelPropertyEvent<'_>) {
        for cb in item_models::REGISTER_RANGE.listeners() { cb(context, event); }
    }
    fn register_select_item_model_property(&self, context: &mod_api::RegistrationContext, event: &mut mod_api::RegisterSelectItemModelPropertyEvent<'_>) {
        for cb in item_models::REGISTER_SELECT.listeners() { cb(context, event); }
    }
    fn register_item_tint_sources(&self, context: &mod_api::RegistrationContext, event: &mut mod_api::RegisterItemTintSourcesEvent<'_>) {
        for cb in item_models::REGISTER_TINT.listeners() { cb(context, event); }
    }
    fn item_model_range_property(&self, host: &dyn ClientHost, event: &mut mod_api::ItemModelRangePropertyEvent<'_>) {
        for cb in item_models::RANGE.listeners() { cb(host, event); }
    }
    fn item_model_select_property(&self, host: &dyn ClientHost, event: &mut mod_api::ItemModelSelectPropertyEvent<'_>) {
        for cb in item_models::SELECT.listeners() { cb(host, event); }
    }
    fn item_model_property(&self, host: &dyn ClientHost, event: &mut mod_api::ItemModelPropertyEvent<'_>) {
        for cb in item_models::CONDITION.listeners() { cb(host, event); }
    }
    fn item_tint_source(&self, host: &dyn ClientHost, event: &mut mod_api::ItemTintSourceEvent<'_>) {
        for cb in item_models::TINT.listeners() { cb(host, event); }
    }

    fn render_tooltip_gather_components(&self, host: &dyn ClientHost, event: &mut mod_api::RenderTooltipGatherComponentsEvent<'_>) -> mod_api::Flow {
        use tooltips::{GatherArgs, RenderTooltipEvent};
        let mut args = GatherArgs {
            host, stack: event.stack, screen_width: event.screen_width, screen_height: event.screen_height,
            elements: event.elements, max_width: &mut event.max_width, cancelled: event.cancelled,
        };
        NeoForge::EVENT_BUS.post::<RenderTooltipEvent::GatherComponents>(&mut args);
        event.cancelled = args.cancelled;
        if event.cancelled { mod_api::Flow::Cancel } else { mod_api::Flow::Continue }
    }
    fn render_tooltip_pre(&self, host: &dyn ClientHost, event: &mut mod_api::RenderTooltipPreEvent<'_>) -> mod_api::Flow {
        use tooltips::{PreArgs, RenderTooltipEvent};
        let mut args = PreArgs {
            host, draw: event.draw, stack: event.stack, screen_width: event.screen_width, screen_height: event.screen_height,
            elements: event.elements, place: event.place, cancelled: event.cancelled,
        };
        NeoForge::EVENT_BUS.post::<RenderTooltipEvent::Pre>(&mut args);
        event.cancelled = args.cancelled;
        if event.cancelled { mod_api::Flow::Cancel } else { mod_api::Flow::Continue }
    }

    fn gui_layer_pre(&self, host: &dyn ClientHost, event: &mut mod_api::GuiLayerPreEvent<'_>) -> mod_api::Flow {
        let mut args = hud::LayerArgs { host, layer: event.layer, draw: event.draw, cancelled: event.cancelled };
        NeoForge::EVENT_BUS.post::<hud::RenderGuiLayerEvent::Pre>(&mut args);
        event.cancelled = args.cancelled;
        if event.cancelled { mod_api::Flow::Cancel } else { mod_api::Flow::Continue }
    }
    fn gui_layer_post(&self, host: &dyn ClientHost, event: &mut mod_api::GuiLayerPostEvent<'_>) {
        post::<hud::RenderGuiLayerEvent::Post>(hud::LayerArgs { host, layer: event.layer, draw: event.draw, cancelled: false });
    }
    fn gui_render_post(&self, host: &dyn ClientHost, event: &mut mod_api::GuiRenderPostEvent<'_>) {
        for callback in hud::HUD_RENDER.listeners() { callback(host, event); }
    }
    fn right_click_item(&self, mut host: mod_api::HostSide, event: &mut mod_api::RightClickItemEvent<'_>) -> mod_api::Flow {
        if interaction::RIGHT_CLICK_ITEM.any_listener(|listener| matches!(listener(&mut host, event), mod_api::Flow::Cancel) || event.cancelled) {
            mod_api::Flow::Cancel
        } else {
            mod_api::Flow::Continue
        }
    }

    fn right_click_block(&self, mut host: mod_api::HostSide, event: &mut mod_api::RightClickBlockEvent<'_>) -> mod_api::Flow {
        if interaction::RIGHT_CLICK_BLOCK.any_listener(|listener| matches!(listener(&mut host, event), mod_api::Flow::Cancel) || event.cancelled) {
            mod_api::Flow::Cancel
        } else {
            mod_api::Flow::Continue
        }
    }

    fn entity_interact(&self, mut host: mod_api::HostSide, event: &mut mod_api::EntityInteractEvent<'_>) -> Option<mod_api::InteractionResult> {
        for callback in interaction::USE_ENTITY.listeners() {
            if let Some(result) = callback(&mut host, event) {
                if result != mod_api::InteractionResult::Pass { return Some(result); }
            }
        }
        use forge::event::entity::player::{EntityInteractArgs, PlayerInteractEvent};
        let mut args = EntityInteractArgs { host: host.reborrow(), dimension: event.dimension, hand: event.hand, entity: event.entity, kind: event.kind, stack: event.stack, cancelled: false, cancellation_result: mod_api::InteractionResult::Pass };
        NeoForge::EVENT_BUS.post::<PlayerInteractEvent::EntityInteract>(&mut args);
        if args.cancelled { Some(args.cancellation_result) } else { None }
    }

    fn left_click_block(&self, host: &mut dyn ServerHost, event: &mut mod_api::LeftClickBlockEvent) -> mod_api::Flow {
        let cancelled = interaction::ATTACK_BLOCK.any_listener(|callback| matches!(callback(&mut *host, event), mod_api::Flow::Cancel) || event.cancelled);
        event.cancelled = cancelled;
        use forge::event::entity::player::{LeftClickBlockArgs, PlayerInteractEvent};
        NeoForge::EVENT_BUS.post::<PlayerInteractEvent::LeftClickBlock>(&mut LeftClickBlockArgs { host, event });
        if event.cancelled { mod_api::Flow::Cancel } else { mod_api::Flow::Continue }
    }

    fn break_block(&self, host: &mut dyn ServerHost, event: &mut mod_api::BreakBlockEvent<'_>) -> mod_api::Flow {
        let cancelled = interaction::BEFORE_BLOCK_BREAK.any_listener(|callback| !callback(&mut *host, event) || event.cancelled);
        use forge::event::block::{BlockEvent, BreakArgs};
        let mut args = BreakArgs { host, pos: event.pos, state: &event.state, exp_to_drop: event.exp_to_drop, cancelled };
        NeoForge::EVENT_BUS.post::<BlockEvent::BreakEvent>(&mut args);
        event.cancelled = args.cancelled;
        if event.cancelled { mod_api::Flow::Cancel } else { mod_api::Flow::Continue }
    }

    fn component_types(&self, context: &mod_api::RegistrationContext, event: &mut mod_api::ComponentTypesEvent<'_>) {
        for listener in components::COMPONENT_TYPES.listeners() { listener(context, event); }
        post::<forge::event::RegisterEvent>(forge::event::RegisterComponentTypesArgs { context, types: event.types });
    }

    fn add_server_reload_listeners(&self, host: &dyn mod_api::Host, event: &mut mod_api::AddServerReloadListenersEvent<'_>) {
        for callback in resources::SERVER_RELOAD_LISTENERS.listeners() { callback(host, event); }
    }

    fn mod_slot_will_change(&self, host: &dyn mod_api::Host, event: &mut mod_api::ModSlotWillChangeEvent<'_>) -> mod_api::Flow {
        if curios::RULES.any_listener(|rule| !rule(host, event)) { mod_api::Flow::Cancel } else { mod_api::Flow::Continue }
    }
    fn mod_slot_changed(&self, host: &dyn mod_api::Host, event: &mut mod_api::ModSlotChangedEvent<'_>) {
        for listener in curios::CHANGED.listeners() { listener(host, event); }
    }

    fn item_tooltip(&self, host: &dyn ClientHost, event: &mut mod_api::ItemTooltipEvent<'_>) {
        for callback in client::ITEM_TOOLTIP.listeners() { callback(host, event); }
        post::<tooltips::ItemTooltipEvent>(tooltips::ItemTooltipArgs {
            host, player: event.player, player_entity_id: event.player_entity_id,
            stack: event.stack, display: event.display, advanced: event.advanced,
            creative: event.creative, lines: event.lines,
        });
    }

    fn screen_render_post(&self, host: &dyn ClientHost, event: &mut mod_api::ScreenRenderPostEvent<'_>) {
        for callback in client::SCREEN_RENDER_POST.listeners() { callback(host, event); }
    }

    fn gui_layer_draw(&self, host: &dyn ClientHost, event: &mut mod_api::GuiLayerDrawEvent<'_>) {
        for callback in client::GUI_LAYER_DRAW.listeners() { callback(host, event); }
    }

    fn register_gui_layers(&self, host: &mod_api::RegistrationContext, event: &mut mod_api::RegisterGuiLayersEvent<'_>) {
        for callback in client::REGISTER_GUI_LAYERS.listeners() { callback(host, event); }
        post::<hud::RegisterGuiLayersEvent>(hud::RegisterArgs { context: host, layers: event.layers });
    }

    fn attack_entity(&self, host: &mut dyn ServerHost, event: &mut mod_api::AttackEntityEvent<'_>) -> mod_api::Flow {
        use forge::event::entity::player::{AttackArgs, AttackEntityEvent};
        let mut cancelled = interaction::ATTACK_ENTITY.any_listener(|listener| matches!(listener(&mut *host, event), mod_api::Flow::Cancel) || event.cancelled);
        if NeoForge::EVENT_BUS.has_listener::<AttackEntityEvent>() {
            let mut args = AttackArgs { host, dimension: event.dimension, entity: event.entity, kind: event.kind, pos: event.pos, cancelled };
            NeoForge::EVENT_BUS.post::<AttackEntityEvent>(&mut args);
            cancelled = args.cancelled;
        }
        event.cancelled = cancelled;
        if cancelled { mod_api::Flow::Cancel } else { mod_api::Flow::Continue }
    }

    fn server_starting(&self, host: &mut dyn ServerHost, _: &mut mod_api::ServerStartingEvent) {
        fabric::ServerLifecycleEvents::SERVER_STARTING.invoke(&mut *host);
        post::<forge::event::server::ServerStartingEvent>(host);
    }

    fn server_started(&self, host: &mut dyn ServerHost, _: &mut mod_api::ServerStartedEvent) {
        fabric::ServerLifecycleEvents::SERVER_STARTED.invoke(&mut *host);
        post::<forge::event::server::ServerStartedEvent>(host);
    }

    fn server_stopping(&self, host: &mut dyn ServerHost, _: &mut mod_api::ServerStoppingEvent) {
        fabric::ServerLifecycleEvents::SERVER_STOPPING.invoke(&mut *host);
        post::<forge::event::server::ServerStoppingEvent>(host);
    }

    fn server_stopped(&self, host: &mut dyn ServerHost, _: &mut mod_api::ServerStoppedEvent) {
        fabric::ServerLifecycleEvents::SERVER_STOPPED.invoke(&mut *host);
        post::<forge::event::server::ServerStoppedEvent>(host);
    }

    fn level_save(&self, host: &mut dyn ServerHost, event: &mut mod_api::LevelSaveEvent<'_>) {
        use forge::event::level::{LevelEvent, SaveArgs};
        post::<LevelEvent::Save>(SaveArgs { host, dimension: event.dimension });
    }

    fn living_damage_pre(&self, level: &mut dyn mod_api::LevelRandomHost, event: &mut mod_api::LivingDamagePreEvent<'_>) {
        use forge::event::entity::living::{DamagePreArgs, LivingDamageEvent};
        post::<LivingDamageEvent::Pre>(DamagePreArgs { level, entity: event.entity, kind: event.kind, source: event.source, container: event.container });
    }

    fn living_damage_post(&self, level: &mut dyn mod_api::LevelRandomHost, event: &mut mod_api::LivingDamagePostEvent<'_>) {
        use forge::event::entity::living::{DamageArgs, LivingDamageEvent};
        post::<LivingDamageEvent::Post>(DamageArgs { level, entity: event.entity, kind: event.kind, source: event.source, container: event.container });
    }

    fn menu_closed(&self, _host: &mut dyn ServerHost, event: &mut mod_api::MenuClosedEvent) {
        entity_menu::closed(event.uuid, event.window);
    }

    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut mod_api::ServerTickEvent<'_>) {
        #[allow(unreachable_patterns)]
        match event.phase {
            ServerTickPhase::ServerTickStart { world_running } => {
                fabric::ServerTickEvents::START_SERVER_TICK.invoke(&mut *host);
                post::<ServerTickEvent::Pre>(ServerTickArgs { host, world_running });
            }
            ServerTickPhase::ServerTickEnd { world_running } => {
                entity_menu::tick(&mut *host);
                fabric::ServerTickEvents::END_SERVER_TICK.invoke(&mut *host);
                post::<ServerTickEvent::Post>(ServerTickArgs { host, world_running });
            }
            _ => {}
        }
    }

    fn client_tick_pre(&self, host: &mut dyn ClientHost, _event: &mut ClientTickPreEvent) {
        fabric::ClientTickEvents::START_CLIENT_TICK.invoke(&mut *host);
        post::<ClientTickEvent::Pre>(ClientTickArgs { host });
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _event: &mut ClientTickPostEvent) {
        fabric::ClientTickEvents::END_CLIENT_TICK.invoke(&mut *host);
        post::<ClientTickEvent::Post>(ClientTickArgs { host });
    }

    fn player_logged_in(&self, host: &mut dyn ServerHost, event: &mut PlayerLoggedInEvent<'_>) {
        fabric::ServerPlayConnectionEvents::JOIN.invoke(&mut *host, event.player, event.name);
        post::<PlayerEvent::PlayerLoggedInEvent>(PlayerArgs { host, player: event.player, name: event.name });
    }

    fn player_logged_out(&self, host: &mut dyn ServerHost, event: &mut PlayerLoggedOutEvent<'_>) {
        fabric::ServerPlayConnectionEvents::DISCONNECT.invoke(&mut *host, event.player, event.name);
        post::<PlayerEvent::PlayerLoggedOutEvent>(PlayerArgs { host, player: event.player, name: event.name });
    }
}
