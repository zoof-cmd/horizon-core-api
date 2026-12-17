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
pub mod commands;
/// Strict JSON reader for config and translation resources, also available without the SDK.
pub use pure::bedrock::json;
pub mod messages;
pub mod entity_events;
pub mod world;
pub mod loot;
pub mod flammable;
pub mod strippable;
pub mod tillable;
pub use pure::fuel;
pub mod block_entity;
pub mod block_render;
pub mod item_render;
pub mod tags;
pub mod blocks;
pub mod recipes;
pub mod registry;
pub mod spawning;
pub mod entity_types;
pub mod items;
pub mod villagers;
pub mod wood;
pub mod abilities;
pub mod enchantments;
pub mod server_ui;
pub mod displays;
pub mod components;
pub mod config;
pub mod entity_menu;
pub mod menu;
pub mod client;
pub mod key_mapping;
pub mod screens;
pub mod screen_input;
pub mod menu_screens;
pub mod world_render;
pub mod particles;
pub mod colors;
pub mod client_lifecycle;
pub mod gui;
pub mod hud;
pub mod tooltips;
pub mod component;
pub mod item_models;
pub mod client_fx;
pub mod curios;
pub mod accessories;
pub mod geckolib;
pub mod bedrock;
pub mod worldgen;
pub mod network;
pub mod resources;
pub mod server;
pub mod attachments;
pub mod entity_data;
pub mod entity_nbt;
pub mod nbt_hash;
pub mod projectiles;
pub mod cca;
pub mod saved;
pub mod rules;
pub mod progress;
pub mod damage;
pub mod ticks;
pub mod transfer;
pub mod loader;
pub mod sound;
pub mod mob_effect;
pub mod brewing;
pub mod content_effects;
pub mod fluids;
pub mod mob_ai;
pub mod sleep_visual;
pub mod render_primitives;
pub mod energy;
pub mod fabric;
pub mod forge;
pub mod pure;
pub mod trinkets {
    pub use crate::pure::trinkets::*;
    pub use crate::accessories::{TrinketsApi, TrinketComponent, TrinketItem, Trinket, SlotContext};
}
pub use pure::resource_key;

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

static STARTUP: pure::setup::Startup = pure::setup::Startup::new();

#[mod_api::horizon_mod]
impl Hooks for HorizonCoreApi {
    fn living_knockback(&self, level: &mut dyn mod_api::LevelRandomHost, event: &mut mod_api::LivingKnockbackEvent<'_>) -> mod_api::Flow {
        use forge::event::entity::living::{KnockBackArgs, LivingKnockBackEvent};
        let mut args = KnockBackArgs {
            level, strength: event.strength, ratio_x: event.x, ratio_z: event.z,
            event, cancelled: false,
        };
        NeoForge::EVENT_BUS.post::<LivingKnockBackEvent>(&mut args);
        let (strength, x, z, cancelled) = (args.strength, args.ratio_x, args.ratio_z, args.cancelled);
        event.strength = strength;
        event.x = x;
        event.z = z;
        if cancelled { mod_api::Flow::Cancel } else { mod_api::Flow::Continue }
    }
    fn baby_entity_spawn(&self, host: &mut dyn ServerHost, event: &mut mod_api::BabyEntitySpawnEvent<'_>) -> mod_api::Flow {
        use forge::event::entity::{BabyEntitySpawnArgs, BabyEntitySpawnEvent};
        let mut args = BabyEntitySpawnArgs { host, event, cancelled: false };
        NeoForge::EVENT_BUS.post::<BabyEntitySpawnEvent>(&mut args);
        if args.cancelled { mod_api::Flow::Cancel } else { mod_api::Flow::Continue }
    }
    fn tags_updated(&self, _host: mod_api::HostSide<'_>, event: &mut mod_api::TagsUpdatedEvent) {
        post::<forge::event::TagsUpdatedEvent>(event.cause);
    }
    fn player_start_tracking(&self, host: &mut dyn ServerHost, event: &mut mod_api::PlayerStartTrackingEvent<'_>) {
        sleep_visual::start_tracking(host, event.player, event.entity, event.uuid);
        let mut args = entity_events::TrackingArgs { host, player: event.player, name: event.name, entity: event.entity, uuid: event.uuid, kind: event.kind };
        for callback in entity_events::START_TRACKING.listeners() { callback(&mut args); }
        NeoForge::EVENT_BUS.post::<forge::event::TrackingEvent::StartTracking>(&mut args);
    }
    fn player_stop_tracking(&self, host: &mut dyn ServerHost, event: &mut mod_api::PlayerStopTrackingEvent<'_>) {
        let mut args = entity_events::TrackingArgs { host, player: event.player, name: event.name, entity: event.entity, uuid: event.uuid, kind: event.kind };
        for callback in entity_events::STOP_TRACKING.listeners() { callback(&mut args); }
        NeoForge::EVENT_BUS.post::<forge::event::TrackingEvent::StopTracking>(&mut args);
    }
    fn living_entity_use_item_start(&self, mut host: mod_api::HostSide<'_>, event: &mut mod_api::LivingEntityUseItemStartEvent<'_>) -> mod_api::Flow {
        let host = match &mut host { mod_api::HostSide::Server(h) => mod_api::HostSide::Server(&mut **h), mod_api::HostSide::Client(h) => mod_api::HostSide::Client(&mut **h) };
        let mut args = forge::event::UseItemArgs { host, stack: event.stack, entity: event.entity, hand: event.hand, duration: event.duration, cancelled: event.cancelled };
        NeoForge::EVENT_BUS.post::<forge::event::LivingEntityUseItemEvent::Start>(&mut args);
        event.duration = args.duration;
        event.cancelled = args.cancelled;
        if args.cancelled { mod_api::Flow::Cancel } else { mod_api::Flow::Continue }
    }
    fn living_entity_use_item_tick(&self, mut host: mod_api::HostSide<'_>, event: &mut mod_api::LivingEntityUseItemTickEvent<'_>) -> mod_api::Flow {
        let host = match &mut host { mod_api::HostSide::Server(h) => mod_api::HostSide::Server(&mut **h), mod_api::HostSide::Client(h) => mod_api::HostSide::Client(&mut **h) };
        let mut args = forge::event::UseItemArgs { host, stack: event.stack, entity: event.entity, hand: event.hand, duration: event.duration, cancelled: event.cancelled };
        NeoForge::EVENT_BUS.post::<forge::event::LivingEntityUseItemEvent::Tick>(&mut args);
        event.duration = args.duration;
        event.cancelled = args.cancelled;
        if args.cancelled { mod_api::Flow::Cancel } else { mod_api::Flow::Continue }
    }
    fn living_entity_use_item_stop(&self, mut host: mod_api::HostSide<'_>, event: &mut mod_api::LivingEntityUseItemStopEvent<'_>) -> mod_api::Flow {
        let host = match &mut host { mod_api::HostSide::Server(h) => mod_api::HostSide::Server(&mut **h), mod_api::HostSide::Client(h) => mod_api::HostSide::Client(&mut **h) };
        let mut args = forge::event::UseItemArgs { host, stack: event.stack, entity: event.entity, hand: event.hand, duration: event.duration, cancelled: event.cancelled };
        NeoForge::EVENT_BUS.post::<forge::event::LivingEntityUseItemEvent::Stop>(&mut args);
        event.cancelled = args.cancelled;
        if args.cancelled { mod_api::Flow::Cancel } else { mod_api::Flow::Continue }
    }
    fn living_entity_use_item_finish(&self, mut host: mod_api::HostSide<'_>, event: &mut mod_api::LivingEntityUseItemFinishEvent<'_>) {
        let host = match &mut host { mod_api::HostSide::Server(h) => mod_api::HostSide::Server(&mut **h), mod_api::HostSide::Client(h) => mod_api::HostSide::Client(&mut **h) };
        post::<forge::event::LivingEntityUseItemEvent::Finish>(forge::event::UseItemFinishArgs { host, stack: event.stack, entity: event.entity, hand: event.hand, duration: event.duration, result: event.result });
    }
    fn item_stacked_on_other(&self, context: &dyn mod_api::LoopContext, event: &mut mod_api::ItemStackedOnOtherEvent<'_, '_>) -> mod_api::Flow {
        let mut args = forge::event::ItemStackedOnOtherArgs {
            context,
            event: event.event,
            cancelled: event.cancelled,
        };
        NeoForge::EVENT_BUS.post::<forge::event::ItemStackedOnOtherEvent>(&mut args);
        event.cancelled = args.cancelled;
        if args.cancelled { mod_api::Flow::Cancel } else { mod_api::Flow::Continue }
    }
    fn entity_tick_listened(&self, _: &mut dyn ServerHost, event: &mut mod_api::EntityTickListenedEvent) {
        event.listened |= accessories::listens();
    }
    fn entity_tick_post(&self, host: &mut dyn ServerHost, event: &mut mod_api::EntityTickPostEvent<'_>) {
        if let Some(entity) = host.entity(event.entity) { accessories::tick(host, entity); }
    }
    fn register(&self, r: &mut dyn mod_api::Registrar, _: &mod_api::RegistrationContext) {
        config::sync::register(r);
    }

    fn data_pack_files(&self, _: &mut dyn ServerHost, event: &mut mod_api::DataPackFilesEvent<'_>) {
        brewing::contribute(event.files);
    }

    fn config_loading(&self, _: mod_api::HostSide<'_>, event: &mut mod_api::ConfigLoadingEvent<'_>) {
        let c = event.config;
        config::dispatch(&c.mod_id, &c.file, c.kind, Some(&c.text), false);
    }

    fn config_reloading(&self, host: mod_api::HostSide<'_>, event: &mut mod_api::ConfigReloadingEvent<'_>) {
        let c = event.config;
        let loaded = config::dispatch(&c.mod_id, &c.file, c.kind, Some(&c.text), true);
        if let (mod_api::HostSide::Server(host), Some(config)) = (host, loaded) {
            config::sync::broadcast(host, config);
        }
    }

    fn config_unloading(&self, _: &mut dyn ServerHost, event: &mut mod_api::ConfigUnloadingEvent<'_>) {
        let c = event.config;
        config::dispatch(&c.mod_id, &c.file, c.kind, None, false);
    }

    fn server_chat(&self, _host: &mut dyn ServerHost, event: &mut mod_api::ServerChatEvent<'_>) -> mod_api::Flow {
        messages::server(event)
    }
    fn client_chat(&self, _host: &mut dyn ClientHost, event: &mut mod_api::ClientChatEvent<'_>) -> mod_api::Flow {
        messages::send(event)
    }
    fn client_chat_received(&self, _host: &mut dyn ClientHost, event: &mut mod_api::ClientChatReceivedEvent<'_>) -> mod_api::Flow {
        messages::receive(event)
    }
    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut mod_api::RegisterCommandsEvent<'_>) {
        commands::register(event);
    }

    fn run_mod_command(&self, host: &mut dyn ServerHost, event: &mut mod_api::RunModCommandEvent<'_>) -> mod_api::Flow {
        commands::run(host, event)
    }

    fn hears_projectile_impacts(&self, _: &dyn mod_api::Host, event: &mut mod_api::HearsProjectileImpactsEvent) {
        if NeoForge::EVENT_BUS.has_listener::<forge::event::entity::ProjectileImpactEvent>() { event.hears = true; }
    }
    fn projectile_impact(&self, host: &mut dyn ServerHost, event: &mut mod_api::ProjectileImpactEvent<'_>) -> mod_api::Flow {
        use forge::event::entity::{ProjectileImpactArgs, ProjectileImpactEvent};
        let mut args = ProjectileImpactArgs {
            host, projectile: event.projectile, kind: event.kind, owner: event.owner,
            dimension: event.dimension, entity: event.entity, entity_kind: event.entity_kind,
            block: event.block, face: event.face, at: event.at, cancelled: false,
        };
        NeoForge::EVENT_BUS.post::<ProjectileImpactEvent>(&mut args);
        if args.cancelled { mod_api::Flow::Cancel } else { mod_api::Flow::Continue }
    }
    fn mob_effect_applicable(&self, host: &mut dyn ServerHost, event: &mut mod_api::MobEffectApplicableEvent) -> Option<mod_api::EffectApplicable> {
        use forge::event::entity::living::{EffectApplicableArgs, MobEffectEvent};
        let mut args = EffectApplicableArgs { host, entity: event.entity, effect: event.effect, result: None };
        NeoForge::EVENT_BUS.post::<MobEffectEvent::Applicable>(&mut args);
        args.result
    }
    fn entity_place(&self, host: &mut dyn ServerHost, event: &mut mod_api::EntityPlaceEvent) -> mod_api::Flow {
        use forge::event::block::{BlockEvent, EntityPlaceArgs};
        let mut args = EntityPlaceArgs { host, placer: event.placer, pos: event.pos, state: &event.state, placed_against: &event.placed_against, placement: &event.placement, cancelled: false };
        NeoForge::EVENT_BUS.post::<BlockEvent::EntityPlaceEvent>(&mut args);
        if args.cancelled { mod_api::Flow::Cancel } else { mod_api::Flow::Continue }
    }
    fn farmland_trample(&self, context: &dyn mod_api::LoopContext, event: &mut mod_api::FarmlandTrampleEvent) -> mod_api::Flow {
        use forge::event::block::{BlockEvent, FarmlandTrampleArgs};
        let mut args = FarmlandTrampleArgs { context, entity: event.entity, pos: event.pos, state: event.state, distance: event.distance, cancelled: false };
        NeoForge::EVENT_BUS.post::<BlockEvent::FarmlandTrampleEvent>(&mut args);
        if args.cancelled { mod_api::Flow::Cancel } else { mod_api::Flow::Continue }
    }
    fn explosion_start(&self, host: &mut dyn ServerHost, event: &mut mod_api::ExplosionStartEvent<'_>) -> mod_api::Flow {
        use forge::event::explosion::{ExplosionEvent, StartArgs};
        let mut args = StartArgs { host, explosion: event.explosion, cancelled: false };
        NeoForge::EVENT_BUS.post::<ExplosionEvent::Start>(&mut args);
        if args.cancelled { mod_api::Flow::Cancel } else { mod_api::Flow::Continue }
    }
    fn explosion_detonate(&self, host: &mut dyn ServerHost, event: &mut mod_api::ExplosionDetonateEvent<'_>) {
        use forge::event::explosion::{DetonateArgs, ExplosionEvent};
        post::<ExplosionEvent::Detonate>(DetonateArgs { host, dimension: event.dimension, center: event.center, blocks: event.blocks, entities: event.entities });
    }
    fn player_xp_change(&self, host: &mut dyn ServerHost, event: &mut mod_api::PlayerXpChangeEvent<'_>) -> mod_api::Flow {
        use forge::event::entity::player::{PlayerXpEvent, XpChangeArgs};
        let mut args = XpChangeArgs { host, player: event.player, player_entity_id: event.player_entity_id, name: event.name, amount: &mut event.amount, cancelled: false };
        NeoForge::EVENT_BUS.post::<PlayerXpEvent::XpChange>(&mut args);
        if args.cancelled { mod_api::Flow::Cancel } else { mod_api::Flow::Continue }
    }
    fn player_xp_level_change(&self, host: &mut dyn ServerHost, event: &mut mod_api::PlayerXpLevelChangeEvent<'_>) -> mod_api::Flow {
        use forge::event::entity::player::{PlayerXpEvent, XpLevelArgs};
        let mut args = XpLevelArgs { host, player: event.player, name: event.name, levels: &mut event.levels, cancelled: false };
        NeoForge::EVENT_BUS.post::<PlayerXpEvent::LevelChange>(&mut args);
        if args.cancelled { mod_api::Flow::Cancel } else { mod_api::Flow::Continue }
    }
    fn mob_effect_added(&self, host: &mut dyn ServerHost, event: &mut mod_api::MobEffectAddedEvent) {
        for callback in mob_effect::ON_EFFECT_STARTED.listeners() { callback(&mut *host, event); }
    }
    fn mob_effect_added_detail(&self, host: &mut dyn ServerHost, event: &mut mod_api::MobEffectAddedDetailEvent<'_>) {
        use forge::event::entity::living::{EffectAddedArgs, MobEffectEvent};
        if let Some(effect) = host.effect_key(event.effect) {
            let entity = match event.entity {
                Some(id) => u32::try_from(id).ok().and_then(|id| host.entity(id)),
                None => host.players().acting_player().map(|player| player.entity()),
            };
            if let Some(entity) = entity { mob_effect::schedule(entity, Some(effect)); }
            post::<MobEffectEvent::Added>(EffectAddedArgs {
                host, effect, entity: event.entity, amplifier: event.amplifier,
                duration: event.duration, new: event.new, cause: event.cause,
            });
        }
    }
    fn mob_effect_remove(&self, host: &mut dyn ServerHost, event: &mut mod_api::MobEffectRemoveEvent) -> mod_api::Flow {
        use forge::event::entity::living::{EffectRemoveArgs, MobEffectEvent};
        mob_effect::schedule(event.entity.entity(), Some(event.effect));
        let mut args = EffectRemoveArgs { host, entity: event.entity, effect: event.effect, amplifier: event.amplifier, cancelled: false };
        NeoForge::EVENT_BUS.post::<MobEffectEvent::Remove>(&mut args);
        if args.cancelled { mod_api::Flow::Cancel } else { mod_api::Flow::Continue }
    }
    fn mob_effect_expired(&self, host: &dyn mod_api::Host, event: &mut mod_api::MobEffectExpiredEvent) -> mod_api::Flow {
        use forge::event::entity::living::{EffectExpiredArgs, MobEffectEvent};
        mob_effect::schedule(event.entity.entity(), Some(event.effect));
        let mut args = EffectExpiredArgs { host, entity: event.entity, effect: event.effect, amplifier: event.amplifier, cancelled: false };
        NeoForge::EVENT_BUS.post::<MobEffectEvent::Expired>(&mut args);
        if args.cancelled { mod_api::Flow::Cancel } else { mod_api::Flow::Continue }
    }
    fn critical_hit(&self, host: &mut dyn ServerHost, event: &mut mod_api::CriticalHitEvent<'_>) {
        use forge::event::entity::player::{CriticalHitArgs, CriticalHitEvent};
        post::<CriticalHitEvent>(CriticalHitArgs { host, target_kind: event.target_kind, vanilla_critical: event.vanilla_critical, critical: &mut event.critical, damage_multiplier: &mut event.damage_multiplier });
    }
    fn living_equipment_change(&self, host: &mut dyn ServerHost, event: &mut mod_api::LivingEquipmentChangeEvent<'_>) {
        use forge::event::entity::living::{EquipmentArgs, LivingEquipmentChangeEvent};
        for listener in entity_events::EQUIPMENT_CHANGE.listeners() { listener(host, event); }
        post::<LivingEquipmentChangeEvent>(EquipmentArgs { host, event });
    }

    fn can_continue_sleeping(&self, host: &mut dyn ServerHost, event: &mut mod_api::CanContinueSleepingEvent<'_>) -> Option<bool> {
        use forge::event::entity::living::{CanContinueSleepingEvent, ContinueSleepingArgs};
        let mut args = ContinueSleepingArgs { host, event, may_continue: None };
        NeoForge::EVENT_BUS.post::<CanContinueSleepingEvent>(&mut args);
        args.may_continue
    }

    fn can_player_sleep(&self, host: &mut dyn ServerHost, event: &mut mod_api::CanPlayerSleepEvent<'_>) {
        use forge::event::entity::player::{CanPlayerSleepArgs, CanPlayerSleepEvent};
        for listener in entity_events::ALLOW_SLEEPING.listeners() {
            if let Some(allow) = listener(&mut *host, event) {
                *event.problem = if allow { None } else { Some("other_problem".to_string()) };
                break;
            }
        }
        post::<CanPlayerSleepEvent>(CanPlayerSleepArgs { host, player: event.player, name: event.name, pos: event.pos, problem: &mut event.problem });
    }
    fn player_bed_leave(&self, host: &mut dyn ServerHost, event: &mut mod_api::PlayerBedLeaveEvent<'_>) {
        for listener in entity_events::STOP_SLEEPING.listeners() {
            listener(&mut *host, event.player, event.name, event.pos);
        }
    }
    fn living_jump(&self, context: &dyn mod_api::LoopContext, event: &mut mod_api::LivingJumpEvent<'_>) {
        use forge::event::entity::living::{JumpArgs, LivingEvent};
        post::<LivingEvent::LivingJumpEvent>(JumpArgs { context, entity: event.entity, kind: event.kind });
    }
    fn living_fall(&self, context: &dyn mod_api::LoopContext, event: &mut mod_api::LivingFallEvent<'_>) -> mod_api::Flow {
        use forge::event::entity::living::{FallArgs, LivingFallEvent};
        let mut args = FallArgs { context, entity: event.entity, kind: event.kind, distance: &mut event.distance, multiplier: &mut event.multiplier, cancelled: false };
        NeoForge::EVENT_BUS.post::<LivingFallEvent>(&mut args);
        if args.cancelled { mod_api::Flow::Cancel } else { mod_api::Flow::Continue }
    }
    fn living_heal(&self, context: &dyn mod_api::LoopContext, event: &mut mod_api::LivingHealEvent) -> mod_api::Flow {
        use forge::event::entity::living::{HealArgs, LivingHealEvent};
        let mut args = HealArgs { context, entity: event.entity, amount: &mut event.amount, cancelled: false };
        NeoForge::EVENT_BUS.post::<LivingHealEvent>(&mut args);
        if args.cancelled { mod_api::Flow::Cancel } else { mod_api::Flow::Continue }
    }
    fn player_tick_pre(&self, host: mod_api::HostSide, event: &mut mod_api::PlayerTickPreEvent) {
        use forge::event::tick::{PlayerTickArgs, PlayerTickEvent};
        post::<PlayerTickEvent::Pre>(PlayerTickArgs { host, player: event.player });
    }
    fn player_tick_post(&self, mut host: mod_api::HostSide, event: &mut mod_api::PlayerTickPostEvent) {
        if let mod_api::HostSide::Server(h) = host.reborrow() {
            accessories::tick(h, event.player.entity());
        }
        use forge::event::tick::{PlayerTickArgs, PlayerTickEvent};
        post::<PlayerTickEvent::Post>(PlayerTickArgs { host, player: event.player });
    }
    fn level_tick_pre(&self, host: mod_api::HostSide, event: &mut mod_api::LevelTickPreEvent) {
        use forge::event::tick::{LevelTickArgs, LevelTickEvent};
        post::<LevelTickEvent::Pre>(LevelTickArgs { host, level: event.level });
    }
    fn level_tick_post(&self, host: mod_api::HostSide, event: &mut mod_api::LevelTickPostEvent) {
        use forge::event::tick::{LevelTickArgs, LevelTickEvent};
        let mut host = host;
        if let mod_api::HostSide::Server(ref mut server) = host {
            mob_ai::process_follow_teleports(&mut **server, event.level);
            mob_effect::reconcile(&mut **server, event.level);
        }
        post::<LevelTickEvent::Post>(LevelTickArgs { host, level: event.level });
    }
    fn level_load(&self, host: &mut dyn ServerHost, event: &mut mod_api::LevelLoadEvent<'_>) {
        use forge::event::level::{LevelEvent, SaveArgs};
        for listener in entity_events::WORLD_LOAD.listeners() { listener(&mut *host, event.dimension); }
        post::<LevelEvent::Load>(SaveArgs { host, dimension: event.dimension });
    }

    fn level_unload(&self, host: &mut dyn ServerHost, event: &mut mod_api::LevelUnloadEvent<'_>) {
        use forge::event::level::{LevelEvent, SaveArgs};
        if let Some(level) = host.level(event.dimension) { mob_effect::forget_level(level); }
        for listener in entity_events::WORLD_UNLOAD.listeners() { listener(&mut *host, event.dimension); }
        post::<LevelEvent::Unload>(SaveArgs { host, dimension: event.dimension });
    }
    fn player_clone(&self, host: &mut dyn ServerHost, event: &mut mod_api::PlayerCloneEvent<'_>) {
        use forge::event::entity::player::CloneArgs;
        if !event.was_death {
            for reset in cca::RESET_ON_LOSSLESS.listeners() {
                if let Err(error) = reset(host, event.player) {
                    eprintln!("CCA lossless clone reset failed: {error:?}");
                }
            }
        }
        for listener in entity_events::COPY_FROM.listeners() { listener(&mut *host, event); }
        post::<PlayerEvent::Clone>(CloneArgs { host, player: event.player, name: event.name, was_death: event.was_death, original: event.original });
    }
    fn entity_join_level(&self, host: &mut dyn ServerHost, event: &mut mod_api::EntityJoinLevelEvent<'_>) -> mod_api::Flow {
        use forge::event::entity::{EntityJoinLevelEvent, JoinLevelArgs};
        if let Some(entity) = host.entity(event.entity) { mob_effect::schedule(entity, None); }
        let mut args = JoinLevelArgs { host, dimension: event.dimension, entity: event.entity, kind: event.kind, pos: event.pos, loaded_from_disk: event.loaded_from_disk, cancelled: false };
        NeoForge::EVENT_BUS.post::<EntityJoinLevelEvent>(&mut args);
        if args.cancelled { return mod_api::Flow::Cancel; }
        for listener in entity_events::ENTITY_LOAD.listeners() {
            listener(&mut *args.host, args.dimension, args.entity, args.kind);
        }
        mod_api::Flow::Continue
    }

    fn entity_leave_level(&self, host: &mut dyn ServerHost, event: &mut mod_api::EntityLeaveLevelEvent<'_>) {
        use forge::event::entity::{EntityLeaveLevelEvent, LeaveLevelArgs};
        server_ui::entity_left(host, event.dimension, event.entity);
        if let Some(level) = host.level(event.dimension) { mob_effect::forget_left(level, event.entity); }
        for listener in entity_events::ENTITY_UNLOAD.listeners() {
            listener(&mut *host, event.dimension, event.entity, event.kind);
        }
        post::<EntityLeaveLevelEvent>(LeaveLevelArgs { host, dimension: event.dimension, entity: event.entity, kind: event.kind });
    }
    fn living_death(&self, host: &mut dyn ServerHost, event: &mut mod_api::LivingDeathEvent<'_>) -> mod_api::Flow {
        use forge::event::entity::living::{DeathArgs, LivingDeathEvent};
        let cancelled = entity_events::ALLOW_DEATH.any_listener(|listener| !listener(&mut *host, event));
        let mut args = DeathArgs { host, entity: event.entity, kind: event.kind, source: event.source, weapon: event.weapon, cancelled };
        NeoForge::EVENT_BUS.post::<LivingDeathEvent>(&mut args);
        if args.cancelled { mod_api::Flow::Cancel } else { mod_api::Flow::Continue }
    }

    fn living_death_post(&self, host: &mut dyn ServerHost, event: &mut mod_api::LivingDeathPostEvent<'_>) {
        for listener in entity_events::AFTER_DEATH.listeners() { listener(&mut *host, event); }
    }

    fn living_drops(&self, host: &mut dyn ServerHost, event: &mut mod_api::LivingDropsEvent<'_>) -> mod_api::Flow {
        accessories::death(host, event);
        use forge::event::entity::living::{DropsArgs, LivingDropsEvent};
        let mut args = DropsArgs { host, entity: event.entity, kind: event.kind, player: event.player, source: event.source, recently_hit: event.recently_hit, drops: event.drops, cancelled: false };
        NeoForge::EVENT_BUS.post::<LivingDropsEvent>(&mut args);
        if args.cancelled { mod_api::Flow::Cancel } else { mod_api::Flow::Continue }
    }

    fn menu_extra_data(&self, _: &mut dyn ServerHost, event: &mut mod_api::MenuExtraDataEvent<'_>) -> Option<Vec<u8>> {
        menu::extra(event.player, event.pos)
    }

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

    fn render_tooltip_texture(&self, host: &dyn ClientHost, event: &mut mod_api::RenderTooltipTextureEvent<'_>) {
        post::<tooltips::RenderTooltipEvent::Texture>(tooltips::TextureArgs {
            host, stack: event.stack, texture: event.texture, background: &mut event.background,
            border_top: &mut event.border_top, border_bottom: &mut event.border_bottom,
        });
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
        if !args.cancelled && hud::apply_edit(args.host, args.layer, args.draw) { args.cancelled = true; }
        event.cancelled = args.cancelled;
        if event.cancelled { mod_api::Flow::Cancel } else { mod_api::Flow::Continue }
    }
    fn gui_layer_post(&self, host: &dyn ClientHost, event: &mut mod_api::GuiLayerPostEvent<'_>) {
        post::<hud::RenderGuiLayerEvent::Post>(hud::LayerArgs { host, layer: event.layer, draw: event.draw, cancelled: false });
    }
    fn gui_render_post(&self, host: &dyn ClientHost, event: &mut mod_api::GuiRenderPostEvent<'_>) {
        for callback in hud::HUD_RENDER.listeners() { callback(host, event); }
    }

    fn register_fluid_models(&self, _: &mod_api::RegistrationContext, event: &mut mod_api::RegisterFluidModelsEvent<'_>) {
        fluids::models(event.models);
    }

    fn can_swim_in_fluid(&self, _: &dyn mod_api::LoopContext, event: &mut mod_api::CanSwimInFluidEvent<'_>) {
        if let Some(allowed) = fluids::swim(event.fluid) { event.can_swim = allowed; }
    }

    fn get_enchantment_level(&self, event: &mut mod_api::GetEnchantmentLevelEvent<'_>) {
        NeoForge::EVENT_BUS.post::<forge::event::GetEnchantmentLevelEvent>(event);
    }

    fn item_fished(&self, _host: &mut dyn ServerHost, event: &mut mod_api::ItemFishedEvent<'_>) -> mod_api::Flow {
        NeoForge::EVENT_BUS.post::<forge::event::ItemFishedEvent>(event);
        if event.cancelled { mod_api::Flow::Cancel } else { mod_api::Flow::Continue }
    }

    fn living_experience_drop(&self, _host: &mut dyn ServerHost, event: &mut mod_api::LivingExperienceDropEvent) -> mod_api::Flow {
        NeoForge::EVENT_BUS.post::<forge::event::entity::living::LivingExperienceDropEvent>(event);
        if event.cancelled { mod_api::Flow::Cancel } else { mod_api::Flow::Continue }
    }

    fn block_tool_modification(&self, _host: &dyn mod_api::Host, event: &mut mod_api::BlockToolModificationEvent<'_>) -> mod_api::Flow {
        NeoForge::EVENT_BUS.post::<forge::event::block::BlockEvent::BlockToolModificationEvent>(event);
        if event.cancelled { mod_api::Flow::Cancel } else { mod_api::Flow::Continue }
    }

    fn item_crafted(&self, _host: &mut dyn ServerHost, event: &mut mod_api::ItemCraftedEvent<'_>) {
        NeoForge::EVENT_BUS.post::<PlayerEvent::ItemCraftedEvent>(event);
    }

    fn item_smelted(&self, _host: &mut dyn ServerHost, event: &mut mod_api::ItemSmeltedEvent<'_>) {
        NeoForge::EVENT_BUS.post::<PlayerEvent::ItemSmeltedEvent>(event);
    }

    fn anvil_update(&self, _host: mod_api::HostSide<'_>, event: &mut mod_api::AnvilUpdateEvent<'_>) -> mod_api::Flow {
        NeoForge::EVENT_BUS.post::<forge::event::AnvilUpdateEvent>(event);
        if event.cancelled { mod_api::Flow::Cancel } else { mod_api::Flow::Continue }
    }

    fn grindstone_place(&self, _host: &mut dyn ServerHost, event: &mut mod_api::GrindstonePlaceEvent<'_>) -> mod_api::Flow {
        NeoForge::EVENT_BUS.post::<forge::event::GrindstoneEvent::OnPlaceItem>(event);
        if event.cancelled { mod_api::Flow::Cancel } else { mod_api::Flow::Continue }
    }

    fn grindstone_take(&self, _host: &mut dyn ServerHost, event: &mut mod_api::GrindstoneTakeEvent<'_>) -> mod_api::Flow {
        NeoForge::EVENT_BUS.post::<forge::event::GrindstoneEvent::OnTakeItem>(event);
        if event.cancelled { mod_api::Flow::Cancel } else { mod_api::Flow::Continue }
    }

    fn raid_state_change(&self, host: &mut dyn ServerHost, event: &mut mod_api::RaidStateChangeEvent<'_>) {
        post::<forge::event::RaidStateChangeEvent>(forge::event::RaidStateChangeArgs {
            host, raid: event.raid, pos: event.pos, state: event.state,
        });
    }

    fn block_highlight(&self, host: &dyn ClientHost, event: &mut mod_api::BlockHighlightEvent) -> mod_api::Flow {
        if event.cancelled || world_render::BLOCK_OUTLINE.any_listener(|callback| matches!(callback(host, event), mod_api::Flow::Cancel) || event.cancelled) {
            mod_api::Flow::Cancel
        } else {
            mod_api::Flow::Continue
        }
    }

    fn render_living_pre(&self, host: &dyn ClientHost, event: &mut mod_api::RenderLivingPreEvent<'_>) -> mod_api::Flow {
        use forge::render::{LivingPreArgs, RenderLivingEvent};
        let mut args = LivingPreArgs { host, entity: event.entity, draw: event.draw, hidden: event.hidden, cancelled: event.cancelled };
        NeoForge::EVENT_BUS.post::<RenderLivingEvent::Pre>(&mut args);
        event.cancelled = args.cancelled;
        if event.cancelled { mod_api::Flow::Cancel } else { mod_api::Flow::Continue }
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
        STARTUP.start(&forge::MOD_BUS, false);
        for callback in client_lifecycle::STARTED.listeners() { callback(&mut *host); }
    }
    fn client_player_logging_in(&self, host: &mut dyn ClientHost, event: &mut mod_api::ClientPlayerLoggingInEvent) {
        for callback in client_lifecycle::JOIN.listeners() { callback(&mut *host, event); }
    }
    fn client_player_logging_out(&self, host: &mut dyn ClientHost, event: &mut mod_api::ClientPlayerLoggingOutEvent) {
        for callback in client_lifecycle::DISCONNECT.listeners() { callback(&mut *host, event); }
        config::sync::logout();
        resources::sync::clear(true);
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

    fn server_about_to_start(&self, host: &mut dyn ServerHost, event: &mut mod_api::ServerAboutToStartEvent) {
        if event.dedicated { STARTUP.start(&forge::MOD_BUS, true); }
        server::start();
        post::<forge::event::server::ServerAboutToStartEvent>(host);
    }

    fn enchant_effect(&self, host: &mut dyn ServerHost, event: &mut mod_api::EnchantEffectEvent<'_>) {
        for callback in content_effects::ENCHANT_EFFECT.listeners() { callback(&mut *host, event); }
    }
    fn consume_effect(&self, host: &mut dyn ServerHost, event: &mut mod_api::ConsumeEffectEvent<'_>) {
        for callback in content_effects::CONSUME_EFFECT.listeners() { callback(&mut *host, event); }
    }
    fn should_apply_effect_tick_this_tick(&self, host: &dyn mod_api::Host, event: &mut mod_api::ShouldApplyEffectTickThisTickEvent) {
        for callback in mob_effect::SHOULD_APPLY_EFFECT_TICK_THIS_TICK.listeners() { callback(host, event); }
    }
    fn apply_effect_tick(&self, host: &dyn mod_api::Host, event: &mut mod_api::ApplyEffectTickEvent<'_>) {
        for callback in mob_effect::APPLY_EFFECT_TICK.listeners() { callback(host, event); }
    }

    fn register_special_model_renderer(&self, _: &mod_api::RegistrationContext,
        event: &mut mod_api::RegisterSpecialModelRendererEvent<'_>) {
        item_render::install(event);
    }
    fn right_click_item(&self, mut host: mod_api::HostSide, event: &mut mod_api::RightClickItemEvent<'_>) -> mod_api::Flow {
        use forge::event::entity::player::PlayerInteractEvent::*;
        let cancelled = event.cancelled || interaction::RIGHT_CLICK_ITEM.any_listener(|listener| matches!(listener(&mut host, event), mod_api::Flow::Cancel) || event.cancelled);
        let mut args = RightClickArgs { host: host.reborrow(), hand: event.click.hand, stack: Some(event.click.stack), pos: None,
            cancelled, cancellation_result: *event.cancellation_result };
        NeoForge::EVENT_BUS.post::<RightClickItem>(&mut args);
        if !args.cancelled {
            if let mod_api::HostSide::Server(h) = &mut args.host {
                if let Some(player) = h.player(event.click.player) {
                    if let Some(living) = h.living(player.entity()) {
                        if let Ok(inv) = accessories::Inventory::of(&**h, living) {
                            if inv.equip_hand(*h, event.click.hand, None, Some(event.click.stack.item())).is_ok() {
                                args.cancelled = true;
                                args.cancellation_result = mod_api::InteractionResult::Success;
                            }
                        }
                    }
                }
            }
        }
        *event.cancellation_result = args.cancellation_result;
        event.cancelled = args.cancelled;
        if event.cancelled { mod_api::Flow::Cancel } else { mod_api::Flow::Continue }
    }

    fn right_click_block(&self, mut host: mod_api::HostSide, event: &mut mod_api::RightClickBlockEvent<'_>) -> mod_api::Flow {
        use forge::event::entity::player::PlayerInteractEvent::*;
        let cancelled = event.cancelled || interaction::RIGHT_CLICK_BLOCK.any_listener(|listener| matches!(listener(&mut host, event), mod_api::Flow::Cancel) || event.cancelled);
        let mut args = RightClickArgs { host: host.reborrow(), hand: event.click.hand, stack: event.click.stack, pos: Some(event.click.pos),
            cancelled, cancellation_result: *event.cancellation_result };
        NeoForge::EVENT_BUS.post::<RightClickBlock>(&mut args);
        *event.cancellation_result = args.cancellation_result;
        event.cancelled = args.cancelled;
        if event.cancelled { mod_api::Flow::Cancel } else { mod_api::Flow::Continue }
    }

    fn entity_interact_specific(&self, host: &mut dyn ServerHost, event: &mut mod_api::EntityInteractSpecificEvent<'_>) -> mod_api::Flow {
        use forge::event::entity::player::PlayerInteractEvent::*;
        let mut args = SpecificArgs { host, entity: event.entity, kind: event.kind, hit: event.location, cancelled: event.cancelled };
        NeoForge::EVENT_BUS.post::<EntityInteractSpecific>(&mut args);
        event.cancelled = args.cancelled;
        if args.cancelled { mod_api::Flow::Cancel } else { mod_api::Flow::Continue }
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

    fn data_map_types(&self, _host: &mut dyn ServerHost, event: &mut mod_api::DataMapTypesEvent<'_>) {
        NeoForge::EVENT_BUS.post::<forge::event::RegisterDataMapTypesEvent>(event);
    }

    fn loot_table_load(&self, _context: &dyn mod_api::DataLoadContext, event: &mut mod_api::LootTableLoadEvent<'_>) {
        for callback in loot::REPLACE.listeners() {
            let original = event.table.clone();
            if callback(event) { break; }
            *event.table = original;
        }
        for callback in loot::MODIFY.listeners() { callback(event); }
        NeoForge::EVENT_BUS.post::<forge::event::LootTableLoadEvent>(event);
    }

    fn modify_default_components(&self, _context: &dyn mod_api::DataLoadContext, event: &mut mod_api::ModifyDefaultComponentsEvent<'_>) {
        if let Some(ticks) = fuel::ticks(event.item) {
            if let Ok(value) = format!(r#"{{"burn_time":{ticks},"speed_multiplier":1.0}}"#).parse() {
                event.components.insert("minecraft:cooking_fuel".into(), value);
            }
        }
        if let Some(chance) = fuel::compost_chance(event.item) {
            let layers = fuel::compost_layers(chance);
            if let Ok(value) = format!(r#"{{"layers":{layers}}}"#).parse() {
                event.components.insert("minecraft:compostable".into(), value);
            }
        }
    }

    fn add_server_reload_listeners(&self, host: &dyn mod_api::Host, event: &mut mod_api::AddServerReloadListenersEvent<'_>) {
        server::track(event);
        accessories::reload(event);
        for callback in resources::SERVER_RELOAD_LISTENERS.listeners() { callback(host, event); }
        post::<forge::event::AddReloadListenerEvent>(event.listeners);
    }

    fn add_client_reload_listeners(&self, _: &dyn ClientHost, event: &mut mod_api::AddClientReloadListenersEvent<'_>) {
        for callback in resources::CLIENT_RELOAD_LISTENERS.listeners() { callback(event); }
        post::<forge::event::RegisterClientReloadListenersEvent>(event.listeners);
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

    fn build_creative_mode_tab_contents(&self, host: &mut dyn ClientHost, event: &mut mod_api::BuildCreativeModeTabContentsEvent<'_>) {
        for callback in client::CREATIVE_TAB_CONTENTS.listeners() { callback(&*host, event); }
        NeoForge::EVENT_BUS.post::<forge::event::BuildCreativeModeTabContentsEvent>(event);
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
        post::<hud::RegisterGuiLayersEvent>(hud::RegisterArgs { context: host, layers: event.layers });
    }

    fn register_entity_renderers(&self, context: &mod_api::RegistrationContext, event: &mut mod_api::RegisterEntityRenderersEvent<'_>) {
        for callback in client::ENTITY_RENDERERS.listeners() { callback(context, event); }
        use forge::event::client::{EntityRenderersEvent, RegisterRenderersArgs};
        forge::ModBus::EVENT_BUS.post::<EntityRenderersEvent::RegisterRenderers>(&mut RegisterRenderersArgs { context, renderers: &mut *event.renderers });
    }

    fn register_layer_definitions(&self, context: &mod_api::RegistrationContext, event: &mut mod_api::RegisterLayerDefinitionsEvent<'_>) {
        for callback in client::LAYER_DEFINITIONS.listeners() { callback(context, event); }
        use forge::event::client::{EntityRenderersEvent, RegisterLayerDefinitionsArgs};
        forge::ModBus::EVENT_BUS.post::<EntityRenderersEvent::RegisterLayerDefinitions>(&mut RegisterLayerDefinitionsArgs { context, layers: &mut *event.layers });
    }

    fn register_entity_layers(&self, context: &mod_api::RegistrationContext, event: &mut mod_api::RegisterEntityLayersEvent<'_>) {
        for callback in client::ENTITY_LAYERS.listeners() { callback(context, event); }
        use forge::event::client::{AddLayersArgs, EntityRenderersEvent};
        forge::ModBus::EVENT_BUS.post::<EntityRenderersEvent::AddLayers>(&mut AddLayersArgs { context, layers: &mut *event.layers });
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

    fn datapack_sync(&self, host: &mut dyn ServerHost, event: &mut mod_api::DatapackSyncEvent<'_>) {
        for callback in server::SYNC.listeners() { callback(host, event.player); }
        post::<forge::event::OnDatapackSyncEvent>(forge::event::SyncArgs {
            host, player: event.player, recipe_types: event.recipe_types,
        });
    }

    fn server_starting(&self, host: &mut dyn ServerHost, _: &mut mod_api::ServerStartingEvent) {
        config::sync::hosting(true);
        fabric::ServerLifecycleEvents::SERVER_STARTING.invoke(&mut *host);
        post::<forge::event::server::ServerStartingEvent>(host);
    }

    fn server_started(&self, host: &mut dyn ServerHost, _: &mut mod_api::ServerStartedEvent) {
        server_ui::cleanup_boss_bars(host);
        fabric::ServerLifecycleEvents::SERVER_STARTED.invoke(&mut *host);
        post::<forge::event::server::ServerStartedEvent>(host);
    }

    fn server_stopping(&self, host: &mut dyn ServerHost, _: &mut mod_api::ServerStoppingEvent) {
        server::stop();
        server_ui::remove_entity_bars(host);
        fabric::ServerLifecycleEvents::SERVER_STOPPING.invoke(&mut *host);
        post::<forge::event::server::ServerStoppingEvent>(host);
    }

    fn server_stopped(&self, host: &mut dyn ServerHost, _: &mut mod_api::ServerStoppedEvent) {
        sleep_visual::clear();
        config::sync::hosting(false);
        server::stop();
        resources::sync::clear(false);
        fabric::ServerLifecycleEvents::SERVER_STOPPED.invoke(&mut *host);
        post::<forge::event::server::ServerStoppedEvent>(host);
    }

    fn level_save(&self, host: &mut dyn ServerHost, event: &mut mod_api::LevelSaveEvent<'_>) {
        use forge::event::level::{LevelEvent, SaveArgs};
        post::<LevelEvent::Save>(SaveArgs { host, dimension: event.dimension });
    }

    fn living_incoming_damage(&self, level: &mut dyn mod_api::LevelRandomHost, event: &mut mod_api::LivingIncomingDamageEvent<'_>) -> mod_api::Flow {
        use forge::event::entity::living::{IncomingArgs, LivingIncomingDamageEvent};
        if fabric::ALLOW_DAMAGE.any_listener(|listener| !listener(event)) {
            return mod_api::Flow::Cancel;
        }
        let mut args = IncomingArgs { level, entity: event.entity, kind: event.kind,
            source: event.source, container: event.container, cancelled: false };
        NeoForge::EVENT_BUS.post::<LivingIncomingDamageEvent>(&mut args);
        if args.cancelled { mod_api::Flow::Cancel } else { mod_api::Flow::Continue }
    }

    fn living_damage_pre(&self, level: &mut dyn mod_api::LevelRandomHost, event: &mut mod_api::LivingDamagePreEvent<'_>) {
        use forge::event::entity::living::{DamagePreArgs, LivingDamageEvent};
        post::<LivingDamageEvent::Pre>(DamagePreArgs { level, entity: event.entity, kind: event.kind, source: event.source, container: event.container });
    }

    fn living_damage_post(&self, level: &mut dyn mod_api::LevelRandomHost, event: &mut mod_api::LivingDamagePostEvent<'_>) {
        use forge::event::entity::living::{DamageArgs, LivingDamageEvent};
        post::<LivingDamageEvent::Post>(DamageArgs { level, entity: event.entity, kind: event.kind, source: event.source, container: event.container });
    }

    fn menu_clicked(&self, host: &mut dyn ServerHost, event: &mut mod_api::MenuClickedEvent) {
        for listener in menu::CLICKED.listeners() { listener(host, event); }
    }

    fn menu_closed(&self, host: &mut dyn ServerHost, event: &mut mod_api::MenuClosedEvent) {
        entity_menu::closed(event.uuid, event.window);
        for listener in menu::CLOSED.listeners() { listener(host, event); }
    }

    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut mod_api::ServerTickEvent<'_>) {
        #[allow(unreachable_patterns)]
        match event.phase {
            ServerTickPhase::ServerTickStart { world_running } => {
                server::tick(host);
                fabric::ServerTickEvents::START_SERVER_TICK.invoke(&mut *host);
                post::<ServerTickEvent::Pre>(ServerTickArgs { host, world_running });
            }
            ServerTickPhase::ServerTickEnd { world_running } => {
                mob_ai::clear_follow_teleports();
                mob_effect::age_pending();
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
        if let Some(player) = host.player(event.player) { mob_effect::schedule(player.entity(), None); }
        config::sync::join(host, event.player);
        fabric::ServerPlayConnectionEvents::JOIN.invoke(&mut *host, event.player, event.name);
        post::<PlayerEvent::PlayerLoggedInEvent>(PlayerArgs { host, player: event.player, name: event.name });
    }

    fn player_logged_out(&self, host: &mut dyn ServerHost, event: &mut PlayerLoggedOutEvent<'_>) {
        if let Some(player) = host.player(event.player) { mob_effect::forget(player.entity()); }
        fabric::ServerPlayConnectionEvents::DISCONNECT.invoke(&mut *host, event.player, event.name);
        post::<PlayerEvent::PlayerLoggedOutEvent>(PlayerArgs { host, player: event.player, name: event.name });
    }

    fn player_respawned(&self, host: &mut dyn ServerHost, event: &mut mod_api::PlayerRespawnedEvent<'_>) {
        if let Some(player) = host.player(event.player) { mob_effect::schedule(player.entity(), None); }
        fabric::ServerPlayerEvents::AFTER_RESPAWN.invoke(&mut *host, event.player, event.name);
        post::<PlayerEvent::PlayerRespawnEvent>(PlayerArgs { host, player: event.player, name: event.name });
    }
}
