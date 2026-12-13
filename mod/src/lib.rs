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
pub mod key_mapping;
pub mod screens;
pub mod screen_input;
pub mod menu_screens;
pub mod world_render;
pub mod particles;
pub mod colors;
pub mod client_lifecycle;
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
    fn screen_key_pressed_post(&self, host: &dyn ClientHost, event: &mut mod_api::ScreenKeyPressedPostEvent<'_>) -> mod_api::Flow { screen_input::key_pressed_post(host, event) }
    fn screen_key_released_post(&self, host: &dyn ClientHost, event: &mut mod_api::ScreenKeyReleasedPostEvent<'_>) -> mod_api::Flow { screen_input::key_released_post(host, event) }
    fn screen_char_typed_post(&self, host: &dyn ClientHost, event: &mut mod_api::ScreenCharTypedPostEvent<'_>) -> mod_api::Flow { screen_input::char_typed_post(host, event) }
    fn screen_mouse_button_pressed_post(&self, host: &dyn ClientHost, event: &mut mod_api::ScreenMouseButtonPressedPostEvent<'_>) { screen_input::mouse_pressed_post(host, event); }
    fn screen_mouse_button_released_post(&self, host: &dyn ClientHost, event: &mut mod_api::ScreenMouseButtonReleasedPostEvent<'_>) { screen_input::mouse_released_post(host, event); }
    fn screen_mouse_scrolled_post(&self, host: &dyn ClientHost, event: &mut mod_api::ScreenMouseScrolledPostEvent<'_>) { screen_input::mouse_scrolled_post(host, event); }
    fn screen_mouse_dragged_post(&self, host: &dyn ClientHost, event: &mut mod_api::ScreenMouseDraggedPostEvent<'_>) { screen_input::mouse_dragged_post(host, event); }

    fn screen_opening(&self, host: &dyn ClientHost, event: &mut mod_api::ScreenOpeningEvent<'_>) -> Option<mod_api::ScreenOpening> {
        use forge::event::screen::{OpeningArgs, ScreenEvent};
        let mut args = OpeningArgs { host, current: event.current, new: event.new, cancelled: false };
        NeoForge::EVENT_BUS.post::<ScreenEvent::Opening>(&mut args);
        if args.cancelled { Some(mod_api::ScreenOpening::Cancel) } else { None }
    }
    fn screen_render_pre(&self, host: &dyn ClientHost, event: &mut mod_api::ScreenRenderPreEvent<'_>) -> mod_api::Flow {
        use forge::event::screen::{RenderArgs, ScreenEvent};
        let mut args = RenderArgs { host, screen: event.screen, draw: event.draw, cancelled: event.cancelled };
        NeoForge::EVENT_BUS.post::<ScreenEvent::Render::Pre>(&mut args);
        event.cancelled = args.cancelled;
        if event.cancelled { mod_api::Flow::Cancel } else { mod_api::Flow::Continue }
    }
    fn screen_render_background(&self, host: &dyn ClientHost, event: &mut mod_api::ScreenRenderBackgroundEvent<'_>) {
        use forge::event::screen::{RenderArgs, ScreenEvent};
        post::<ScreenEvent::Render::Background>(RenderArgs { host, screen: event.screen, draw: event.draw, cancelled: false });
    }
    fn screen_render_foreground(&self, host: &dyn ClientHost, event: &mut mod_api::ScreenRenderForegroundEvent<'_>) {
        use forge::event::screen::{RenderArgs, ScreenEvent};
        post::<ScreenEvent::Render::Foreground>(RenderArgs { host, screen: event.screen, draw: event.draw, cancelled: false });
    }

    fn block_highlight(&self, host: &dyn ClientHost, event: &mut mod_api::BlockHighlightEvent) -> mod_api::Flow {
        if event.cancelled || world_render::BLOCK_OUTLINE.any_listener(|callback| matches!(callback(host, event), mod_api::Flow::Cancel) || event.cancelled) {
            mod_api::Flow::Cancel
        } else {
            mod_api::Flow::Continue
        }
    }

    fn render_player_pre(&self, host: &dyn ClientHost, event: &mut mod_api::RenderPlayerPreEvent<'_>) -> mod_api::Flow {
        use forge::render::{PlayerPreArgs, RenderPlayerEvent};
        let mut args = PlayerPreArgs { host, player: event.player, who: event.who, draw: event.draw, hidden: event.hidden, cancelled: event.cancelled };
        NeoForge::EVENT_BUS.post::<RenderPlayerEvent::Pre>(&mut args);
        event.cancelled = args.cancelled;
        if event.cancelled { mod_api::Flow::Cancel } else { mod_api::Flow::Continue }
    }
    fn render_player_post(&self, host: &dyn ClientHost, event: &mut mod_api::RenderPlayerPostEvent<'_>) {
        use forge::render::{PlayerPostArgs, RenderPlayerEvent};
        post::<RenderPlayerEvent::Post>(PlayerPostArgs { host, player: event.player, who: event.who, parts: event.parts, draw: event.draw });
    }
    fn render_hand(&self, host: &dyn ClientHost, event: &mut mod_api::RenderHandEvent<'_, '_>) -> mod_api::Flow {
        use forge::render::{HandArgs, RenderHandEvent};
        let mut args = HandArgs { host, hand: event.render.hand, translation: &mut event.render.translation, rotation: &mut event.render.rotation, scale: &mut event.render.scale, draw: event.draw, cancelled: event.cancelled };
        NeoForge::EVENT_BUS.post::<RenderHandEvent>(&mut args);
        event.cancelled = args.cancelled;
        if event.cancelled { mod_api::Flow::Cancel } else { mod_api::Flow::Continue }
    }

    fn compute_fov_modifier(&self, host: &dyn ClientHost, event: &mut mod_api::ComputeFovModifierEvent<'_>) {
        use forge::viewport::{ComputeFovModifierEvent, FovArgs};
        post::<ComputeFovModifierEvent>(FovArgs { host, player: event.player, base: event.base, modifier: &mut event.modifier });
    }
    fn compute_fog_color(&self, host: &dyn ClientHost, event: &mut mod_api::ComputeFogColorEvent<'_>) {
        use forge::viewport::{ComputeFogColor, FogColorArgs};
        post::<ComputeFogColor>(FogColorArgs { host, partial: event.partial, camera: event.camera, fog_type: event.fog_type, rgb: event.rgb });
    }
    fn camera_pose(&self, host: &dyn ClientHost, event: &mut mod_api::CameraPoseEvent<'_>) {
        use forge::viewport::{CameraPose, CameraPoseArgs};
        post::<CameraPose>(CameraPoseArgs { host, partial: event.partial, position: event.position, yaw: &mut event.yaw, pitch: &mut event.pitch });
    }
    fn camera_roll(&self, host: &dyn ClientHost, event: &mut mod_api::CameraRollEvent) {
        use forge::viewport::{CameraRoll, CameraRollArgs};
        post::<CameraRoll>(CameraRollArgs { host, partial: event.partial, roll: &mut event.roll });
    }

    fn client_setup(&self, host: &mut dyn ClientHost, _: &mut mod_api::ClientSetupEvent) {
        for callback in client_lifecycle::STARTED.listeners() { callback(&mut *host); }
    }
    fn client_player_logging_in(&self, host: &mut dyn ClientHost, event: &mut mod_api::ClientPlayerLoggingInEvent) {
        for callback in client_lifecycle::JOIN.listeners() { callback(&mut *host, event); }
    }
    fn client_player_logging_out(&self, host: &mut dyn ClientHost, event: &mut mod_api::ClientPlayerLoggingOutEvent) {
        for callback in client_lifecycle::DISCONNECT.listeners() { callback(&mut *host, event); }
    }

    fn register_block_tint_sources(&self, context: &mod_api::RegistrationContext, event: &mut mod_api::RegisterBlockTintSourcesEvent<'_>) {
        for callback in colors::REGISTER_BLOCK.listeners() { callback(context, event); }
        post::<colors::RegisterBlockTintSources>(colors::BlockArgs { context, sources: event.sources });
    }

    fn register_particle_providers(&self, context: &mod_api::RegistrationContext, event: &mut mod_api::RegisterParticleProvidersEvent<'_>) {
        for callback in particles::REGISTER.listeners() { callback(context, event); }
        post::<particles::RegisterParticleProviders>(particles::RegisterArgs { context, providers: event.providers });
    }

    fn render_level_stage(&self, host: &dyn ClientHost, event: &mut mod_api::RenderLevelStageEvent<'_>) {
        for callback in world_render::STAGE.listeners() { callback(host, event); }
        if event.stage == mod_api::RenderLevelStage::AfterLevel {
            for callback in world_render::LAST.listeners() { callback(host, event); }
        }
        post::<world_render::RenderLevelStageEventBus>(world_render::RenderLevelStageArgs {
            host, stage: event.stage, view: event.view, draw: event.draw,
        });
    }

    fn screen_key_pressed_pre(&self, host: &dyn ClientHost, event: &mut mod_api::ScreenKeyPressedPreEvent<'_>) -> mod_api::Flow { screen_input::key_pressed(host, event) }
    fn screen_key_released_pre(&self, host: &dyn ClientHost, event: &mut mod_api::ScreenKeyReleasedPreEvent<'_>) -> mod_api::Flow { screen_input::key_released(host, event) }
    fn screen_char_typed_pre(&self, host: &dyn ClientHost, event: &mut mod_api::ScreenCharTypedPreEvent<'_>) -> mod_api::Flow { screen_input::char_typed(host, event) }
    fn screen_mouse_button_pressed_pre(&self, host: &dyn ClientHost, event: &mut mod_api::ScreenMouseButtonPressedPreEvent<'_>) -> mod_api::Flow { screen_input::mouse_pressed(host, event) }
    fn screen_mouse_button_released_pre(&self, host: &dyn ClientHost, event: &mut mod_api::ScreenMouseButtonReleasedPreEvent<'_>) -> mod_api::Flow { screen_input::mouse_released(host, event) }
    fn screen_mouse_scrolled_pre(&self, host: &dyn ClientHost, event: &mut mod_api::ScreenMouseScrolledPreEvent<'_>) -> mod_api::Flow { screen_input::mouse_scrolled(host, event) }
    fn screen_mouse_dragged_pre(&self, host: &dyn ClientHost, event: &mut mod_api::ScreenMouseDraggedPreEvent<'_>) -> mod_api::Flow { screen_input::mouse_dragged(host, event) }

    fn screen_init_post(&self, host: &dyn ClientHost, event: &mut mod_api::ScreenInitPostEvent<'_>) {
        for callback in screens::AFTER_INIT.listeners() { callback(host, event); }
        post::<forge::event::screen::ScreenEvent::Init::Post>(forge::event::screen::InitArgs { host, event });
    }

    fn screen_closing(&self, host: &dyn ClientHost, event: &mut mod_api::ScreenClosingEvent<'_>) {
        for callback in screens::REMOVE.listeners() { callback(host, event); }
        post::<forge::event::screen::ScreenEvent::Closing>(forge::event::screen::ClosingArgs { host, event });
    }

    fn input_key(&self, host: &mut dyn ClientHost, event: &mut mod_api::InputKeyEvent<'_>) {
        use forge::input::{InputEvent, KeyArgs};
        post::<InputEvent::Key>(KeyArgs { host, event });
    }

    fn mouse_button_pre(&self, host: &mut dyn ClientHost, event: &mut mod_api::MouseButtonPreEvent) -> mod_api::Flow {
        use forge::input::{InputEvent, MouseButtonPreArgs};
        let cancelled = event.cancelled;
        let mut args = MouseButtonPreArgs { host, event, cancelled };
        NeoForge::EVENT_BUS.post::<InputEvent::MouseButton::Pre>(&mut args);
        let cancelled = args.cancelled;
        event.cancelled = cancelled;
        if cancelled { mod_api::Flow::Cancel } else { mod_api::Flow::Continue }
    }

    fn mouse_button_post(&self, host: &mut dyn ClientHost, event: &mut mod_api::MouseButtonPostEvent) {
        use forge::input::{InputEvent, MouseButtonPostArgs};
        post::<InputEvent::MouseButton::Post>(MouseButtonPostArgs { host, event });
    }

    fn mouse_scrolling(&self, host: &mut dyn ClientHost, event: &mut mod_api::MouseScrollingEvent) -> mod_api::Flow {
        use forge::input::{InputEvent, MouseScrollingArgs};
        let cancelled = event.cancelled;
        let mut args = MouseScrollingArgs { host, event, cancelled };
        NeoForge::EVENT_BUS.post::<InputEvent::MouseScrollingEvent>(&mut args);
        let cancelled = args.cancelled;
        event.cancelled = cancelled;
        if cancelled { mod_api::Flow::Cancel } else { mod_api::Flow::Continue }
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
    }

    fn screen_render_post(&self, host: &dyn ClientHost, event: &mut mod_api::ScreenRenderPostEvent<'_>) {
        for callback in client::SCREEN_RENDER_POST.listeners() { callback(host, event); }
        use forge::event::screen::{RenderArgs, ScreenEvent};
        post::<ScreenEvent::Render::Post>(RenderArgs { host, screen: event.screen, draw: event.draw, cancelled: false });
    }

    fn gui_layer_draw(&self, host: &dyn ClientHost, event: &mut mod_api::GuiLayerDrawEvent<'_>) {
        for callback in client::GUI_LAYER_DRAW.listeners() { callback(host, event); }
    }

    fn register_gui_layers(&self, host: &mod_api::RegistrationContext, event: &mut mod_api::RegisterGuiLayersEvent<'_>) {
        for callback in client::REGISTER_GUI_LAYERS.listeners() { callback(host, event); }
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
