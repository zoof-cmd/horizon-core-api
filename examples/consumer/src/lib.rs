//! Horizon Core API's test consumer: the same moments heard through both layers, reported in chat.
//!
//! Every server and client tick is counted once through the Fabric layer and once through the NeoForge
//! layer. When a player joins (heard through both layers too), the next server tick broadcasts the
//! counts, and so does every 600th tick. Equal pairs show both layers see every tick.

mod pig;
mod block_render_demo;
mod client_demo;
mod transfer_demo;
mod item_relay;
mod lifecycle_demo;
mod damage_demo;
mod reload_demo;
mod resource_index_demo;
mod rewards_demo;
mod network_demo;
mod registry_demo;
mod attachment_demo;
mod attack_demo;
mod entity_menu_demo;
mod interaction_demo;
mod component_demo;
mod command_demo;
mod accessories_demo;
mod world_demo;
mod level_reads_demo;
mod max_air_demo;
mod food_demo;
mod nbt_hash_demo;
mod navigation_demo;
mod drop_stack_demo;
mod spawn_unfinalized_demo;
mod level_event_demo;
mod ore_demo;
mod boss_demo;
mod entity_events_demo;
mod saved_demo;
mod config_demo;
mod world_items_demo;
mod living_render_demo;
mod template_cat_demo;

use horizon_core_api::fabric::{ClientTickEvents, ServerPlayConnectionEvents, ServerTickEvents};
use horizon_core_api::forge::NeoForge;
use horizon_core_api::forge::event::entity::player::PlayerEvent;
use horizon_core_api::forge::event::tick::{ClientTickEvent, ServerTickEvent};
use mod_api::{Hooks, Registrar, RegistrationContext, ServerHost, Text};
use std::sync::Once;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};

static FABRIC_SERVER: AtomicU64 = AtomicU64::new(0);
static FORGE_SERVER: AtomicU64 = AtomicU64::new(0);
static FABRIC_CLIENT: AtomicU64 = AtomicU64::new(0);
static FORGE_CLIENT: AtomicU64 = AtomicU64::new(0);
static FABRIC_JOINS: AtomicU64 = AtomicU64::new(0);
static FORGE_JOINS: AtomicU64 = AtomicU64::new(0);
static REPORT: AtomicBool = AtomicBool::new(false);

fn report(host: &mut dyn ServerHost) {
    let line = format!(
        "hca_consumer: server ticks fabric={} forge={}; client ticks fabric={} forge={}; joins fabric={} forge={}",
        FABRIC_SERVER.load(Relaxed),
        FORGE_SERVER.load(Relaxed),
        FABRIC_CLIENT.load(Relaxed),
        FORGE_CLIENT.load(Relaxed),
        FABRIC_JOINS.load(Relaxed),
        FORGE_JOINS.load(Relaxed),
    );
    let _ = host.messages().broadcast(Text::literal(line));
}

fn listen() {
    template_cat_demo::listen();
    living_render_demo::register();
    client_demo::register();
    item_relay::register();
    lifecycle_demo::register();
    damage_demo::register();
    reload_demo::register();
    resource_index_demo::register();
    rewards_demo::register();
    attack_demo::register();
    interaction_demo::register();
    component_demo::register();
    command_demo::register();
    accessories_demo::register();
    world_demo::register();
    world_items_demo::register_content();
    entity_events_demo::register();
    // Fixture: cap damage to pigs at one health point. Other species keep vanilla damage.
    use horizon_core_api::forge::event::entity::living::LivingDamageEvent;
    NeoForge::EVENT_BUS.add_listener::<LivingDamageEvent::Pre>(|e| {
        if e.kind == "minecraft:pig" {
            e.container.set_new_damage(e.container.new_damage().min(1.0));
            println!("hca_damage: pig pre capped={}", e.container.new_damage());
        }
    });
    // This example mod protects armor stands without cancelling attacks on other entities.
    horizon_core_api::interaction::ATTACK_ENTITY.register(|_, event| {
        if event.kind == "minecraft:armor_stand" { mod_api::Flow::Cancel } else { mod_api::Flow::Continue }
    });
    // Fabric layer.
    ServerTickEvents::END_SERVER_TICK.register(|_| {
        FABRIC_SERVER.fetch_add(1, Relaxed);
    });
    ClientTickEvents::END_CLIENT_TICK.register(|host| {
        template_cat_demo::client_tick(host);
        network_demo::tick(host);
        config_demo::tick(host);
        FABRIC_CLIENT.fetch_add(1, Relaxed);
    });
    ServerPlayConnectionEvents::JOIN.register(|host, player, name| {
        reload_demo::join();
        config_demo::join();
        world_items_demo::join();
        if let Err(error) = attachment_demo::join(host, player, name) {
            let _ = host.messages().broadcast(Text::literal(format!("hca_consumer: attachment error {error:?}")));
        }
        if let Err(error) = saved_demo::join(host, player) {
            let _ = host.messages().broadcast(Text::literal(format!("hca_consumer: saveddata error {error:?}")));
        }
    });
    ServerPlayConnectionEvents::JOIN.register(|_, _, _| {
        FABRIC_JOINS.fetch_add(1, Relaxed);
        REPORT.store(true, Relaxed);
    });

    // NeoForge layer.
    // The library runs the Fabric listeners first, so by now both counts include this tick.
    NeoForge::EVENT_BUS.add_listener::<ServerTickEvent::Post>(|e| {
        template_cat_demo::server_tick(&mut *e.host);
        template_cat_demo::report_goal(&mut *e.host);
        living_render_demo::report(&mut *e.host);
        boss_demo::tick(&mut *e.host);
        attachment_demo::report(&mut *e.host);
        reload_demo::tick(&mut *e.host);
        transfer_demo::tick(&mut *e.host);
        entity_events_demo::tick(&mut *e.host);
        saved_demo::tick(&mut *e.host);
        world_items_demo::tick(&mut *e.host);
        world_demo::tick(&mut *e.host);
        level_reads_demo::tick(&mut *e.host);
        max_air_demo::tick(&mut *e.host);
        navigation_demo::tick(&mut *e.host);
        level_event_demo::tick(&mut *e.host);
        config_demo::tick_server(&mut *e.host);
        let n = FORGE_SERVER.fetch_add(1, Relaxed) + 1;
        if REPORT.swap(false, Relaxed) || n % 600 == 0 {
            report(&mut *e.host);
        }
    });
    NeoForge::EVENT_BUS.add_listener::<ClientTickEvent::Post>(|_| {
        FORGE_CLIENT.fetch_add(1, Relaxed);
    });
    NeoForge::EVENT_BUS.add_listener::<PlayerEvent::PlayerLoggedInEvent>(|_| {
        FORGE_JOINS.fetch_add(1, Relaxed);
    });
}

#[derive(Default)]
struct Consumer;

#[mod_api::horizon_mod]
impl Hooks for Consumer {
    fn finalize_spawn(&self, _host: &dyn mod_api::Host, event: &mut mod_api::FinalizeSpawnEvent<'_>) -> mod_api::Flow {
        spawn_unfinalized_demo::finalize_spawn(event)
    }
    fn player_start_tracking(&self, host: &mut dyn ServerHost, event: &mut mod_api::PlayerStartTrackingEvent<'_>) {
        if event.kind == "hca_consumer:probe_cat" {
            let _ = host.messages().broadcast(Text::literal(format!(
                "hca_sleep_diag: tracking viewer={} name={} entity={} uuid={}",
                event.player, event.name, event.entity, event.uuid
            )));
        }
    }
    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut mod_api::RegisterCommandsEvent<'_>) {
        event.commands.push(mod_api::Command::new("hca_boss"));
        event.commands.push(mod_api::Command::new("hca_wake"));
        event.commands.push(mod_api::Command::new("hca_max_air"));
        event.commands.push(mod_api::Command::new("hca_food"));
        event.commands.push(mod_api::Command::new("hca_resource_index"));
        event.commands.push(mod_api::Command::new("hca_nbt_hash"));
        event.commands.push(mod_api::Command::new("hca_navigation"));
        event.commands.push(mod_api::Command::new("hca_drop_stack"));
        event.commands.push(mod_api::Command::new("hca_spawn_count"));
        event.commands.push(mod_api::Command::new("hca_spawn_raw"));
        event.commands.push(mod_api::Command::new("hca_spawn_normal"));
    }

    fn run_mod_command(&self, host: &mut dyn ServerHost, event: &mut mod_api::RunModCommandEvent<'_>) -> mod_api::Flow {
        if resource_index_demo::run(host, event) == mod_api::Flow::Cancel { mod_api::Flow::Cancel }
        else if nbt_hash_demo::run(host, event) == mod_api::Flow::Cancel { mod_api::Flow::Cancel }
        else if food_demo::run(host, event) == mod_api::Flow::Cancel { mod_api::Flow::Cancel }
        else if drop_stack_demo::run(host, event) == mod_api::Flow::Cancel { mod_api::Flow::Cancel }
        else if navigation_demo::run(host, event) == mod_api::Flow::Cancel { mod_api::Flow::Cancel }
        else if max_air_demo::run(host, event) == mod_api::Flow::Cancel { mod_api::Flow::Cancel }
        else if spawn_unfinalized_demo::run(host, event) == mod_api::Flow::Cancel { mod_api::Flow::Cancel }
        else if template_cat_demo::wake(host, event) == mod_api::Flow::Cancel { mod_api::Flow::Cancel }
        else { boss_demo::run(host, event) }
    }
    fn blocks(&self, _: &RegistrationContext, event: &mut mod_api::BlocksEvent<'_>) {
        registry_demo::blocks(event);
    }
    fn items(&self, _: &RegistrationContext, event: &mut mod_api::ItemsEvent<'_>) {
        registry_demo::items(event);
    }
    fn register_configs(&self, _: mod_api::HostSide<'_>, event: &mut mod_api::RegisterConfigsEvent<'_>) {
        config_demo::SERVER.0.register(event);
    }

    fn register_entity_renderers(&self, _cx: &RegistrationContext, event: &mut mod_api::RegisterEntityRenderersEvent<'_>) {
        event.renderers.register("minecraft:pig".into(), std::sync::Arc::new(pig::PigRenderer));
        event.renderers.register("hca_consumer:probe_cat".into(), std::sync::Arc::new(template_cat_demo::CatRenderer));
    }

    fn entity_interact(&self, host: mod_api::HostSide, event: &mut mod_api::EntityInteractEvent<'_>) -> Option<mod_api::InteractionResult> {
        entity_menu_demo::interact(host, event)
    }

    fn register(&self, r: &mut dyn Registrar, _cx: &RegistrationContext) {
        template_cat_demo::register(r);
        horizon_core_api::fabric::HandledScreens::register(r, "hca_consumer:cow", entity_menu_demo::cow_screen);
        block_render_demo::register(r);
        network_demo::register(r);
        ore_demo::register(r);
        world_items_demo::register(r);
        saved_demo::register(r);
        // Registration may run more than once (each side, each world); listeners are added once.
        static LISTEN: Once = Once::new();
        LISTEN.call_once(listen);
    }
}
