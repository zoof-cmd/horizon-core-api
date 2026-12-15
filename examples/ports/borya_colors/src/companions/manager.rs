//! CompanionManager — lifecycle: spawn, ensure, placeNear, save, tick, prompts, ambient dialogue.
use crate::companions::{
    action::Action, companion::CompanionExt, CompanionStore, Dialogue, Names, SocialEngine,
};
use mod_api::{
    EntityRef, Host, Item, Level, Player, Registrar, ServerHost, SpawnReason, Text, Vec3,
};
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

type Uuid = u128;
static LIVE: LazyLock<Mutex<HashMap<Uuid, u32>>> = LazyLock::new(|| Mutex::new(HashMap::new()));
static GRACE: LazyLock<Mutex<HashMap<Uuid, i64>>> = LazyLock::new(|| Mutex::new(HashMap::new()));
static LAST_PROMPT: LazyLock<Mutex<HashMap<Uuid, i64>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));
static AMBIENT: LazyLock<Mutex<HashMap<Uuid, i64>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

/// Register all companion manager hooks.
pub fn register(registrar: &mut dyn Registrar) {
    // Server lifecycle
    registrar.hook_server_starting(|server| {
        LIVE.lock().unwrap().clear();
        GRACE.lock().unwrap().clear();
        LAST_PROMPT.lock().unwrap().clear();
        AMBIENT.lock().unwrap().clear();
        SocialEngine::clear();
        Dialogue::load();
    });

    registrar.hook_server_stopping(|server| {
        let live = LIVE.lock().unwrap().clone();
        for (_, eid) in live {
            if let Some(entity) = server.entity(eid) {
                save(server, entity);
            }
        }
    });

    registrar.hook_server_stopped(|_server| {
        LIVE.lock().unwrap().clear();
        GRACE.lock().unwrap().clear();
        SocialEngine::clear();
    });

    // Entity load/unload
    registrar.hook_entity_load(|host, entity| {
        if let Some(owner) = entity.buddy_owner(host) {
            let store = CompanionStore::of(host);
            let mut entry = store.entries.get(&owner).cloned().unwrap_or_default();
            if let Some(stored_eid) = entry.entity {
                if stored_eid != entity.id() {
                    entity.discard(host);
                } else {
                    entry.entity = Some(entity.id());
                    if host.player(owner).is_none() {
                        entry.snapshot = entity.save_nbt(host).unwrap_or_default();
                        store.mark_dirty(host);
                        entity.discard(host);
                    } else {
                        LIVE.lock().unwrap().insert(owner, entity.id());
                    }
                }
            } else {
                entry.entity = Some(entity.id());
                if host.player(owner).is_some() {
                    LIVE.lock().unwrap().insert(owner, entity.id());
                }
            }
        }
    });

    registrar.hook_entity_unload(|host, entity| {
        if let Some(owner) = entity.buddy_owner(host) {
            let mut live = LIVE.lock().unwrap();
            if live.get(&owner) == Some(&entity.id()) {
                save(host, entity);
                live.remove(&owner);
            }
        }
    });

    // Player join/disconnect
    registrar.hook_player_join(|server, player| {
        let owner = player.uuid();
        let mut store = CompanionStore::of_mut(server);
        store.entry(owner); // ensure entry exists
        if let Some(who) = ensure(server, player) {
            place_near(server, who, player);
            if !pending(server, owner) {
                who.buddy_animate(server, Action::Wave);
                Dialogue::say(server, who.id(), "rejoin", None, Action::Wave, None);
            }
        }
        prompt(server, player, "");
    });

    registrar.hook_player_disconnect(|server, player| {
        let owner = player.uuid();
        if let Some(who) = current(server, owner) {
            SocialEngine::cancel(who);
            save(server, who);
            who.discard(server);
        }
        LIVE.lock().unwrap().remove(&owner);
        LAST_PROMPT.lock().unwrap().remove(&owner);
        GRACE.lock().unwrap().remove(&owner);
    });

    // Player change dimension
    registrar.hook_player_changed_dimension(|server, player| {
        ensure(server, player);
    });

    // Naming packet receiver (C2S)
    registrar.hook_packet_receiver(
        crate::companions::buddy_packets::NamePacket::ID,
        |server, packet, player| {
            confirm_name(server, player, &packet.value);
        },
    );

    // Server tick
    registrar.hook_server_tick(server_tick);

    tracing::debug!("borya_colors: CompanionManager registered");
}

/// Check if a player has a pending naming.
pub fn pending(server: &dyn ServerHost, owner: Uuid) -> bool {
    let store = CompanionStore::of(server);
    store
        .entries
        .get(&owner)
        .map(|e| e.name.is_empty())
        .unwrap_or(false)
}

/// Check if a player is protected (pending naming or grace period).
pub fn protected_player(player: &Player) -> bool {
    let server = player.server();
    let owner = player.uuid();
    pending(server, owner)
        || GRACE
            .lock()
            .unwrap()
            .get(&owner)
            .map(|&t| t > server.game_time())
            .unwrap_or(false)
}

/// Get current companion for a player (by UUID).
pub fn current(server: &dyn ServerHost, owner: Uuid) -> Option<EntityRef> {
    let eid = LIVE.lock().unwrap().get(&owner).copied()?;
    server
        .entity(eid)
        .filter(|e| e.is_alive(server) && !e.is_removed(server))
}

/// Get current companion for a player (by Player).
pub fn current_for_player(server: &dyn ServerHost, player: &Player) -> Option<EntityRef> {
    current(server, player.uuid())
}

/// Get all live companions.
pub fn live(server: &dyn ServerHost) -> Vec<EntityRef> {
    LIVE.lock()
        .unwrap()
        .values()
        .filter_map(|&eid| server.entity(eid))
        .collect()
}

/// Ensure a companion exists for the player (spawn or recall).
pub fn ensure(server: &mut dyn ServerHost, player: &Player) -> Option<EntityRef> {
    if player.is_creative(server) {
        return None;
    }
    let owner = player.uuid();
    let world = player.level(server).ok()?;

    if let Some(existing) = current(server, owner) {
        if existing.level(server) == Some(world) {
            return Some(existing);
        } else {
            SocialEngine::cancel(existing);
            save(server, existing);
            existing.discard(server);
        }
    }

    let mut store = CompanionStore::of_mut(server);
    let entry = store.entry(owner).clone();

    // Try to find existing unattached Borya in world
    let mut who = None;
    if entry.snapshot.has_key("UUID") && entry.entity.is_none() {
        // Search for existing entity with matching data
        // Simplified: just spawn new for now
    }

    let fresh = who.is_none();
    if fresh {
        // Spawn new Borya (marked cat)
        let entity_type = "minecraft:cat"; // mcfriend uses marked cat
        who = world.spawn_mob(
            server,
            entity_type,
            player.position(server),
            SpawnReason::Event,
        );
        let who = who?;

        if !who.set_persistence(server) {
            who.discard(server);
            return None;
        }

        // Initialize Borya attachment with owner
        who.set_buddy_owner(server, Some(owner));
        who.set_custom_name(server, Some(Text::literal("Боря")));
        who.set_health(server, 20.0);
        who.set_max_health(server, 20.0);
        who.set_movement_speed(server, 0.27738461538461534);
        who.set_step_height(server, 0.6);
    }

    who.as_ref()?.buddy_owner(server); // ensure attachment exists

    let who = who?;
    who.set_custom_name(
        server,
        Some(if entry.name.is_empty() {
            Text::translate("borya_colors.companion.new")
        } else {
            Text::literal(&entry.name)
        }),
    );
    who.set_custom_name_visible(server, true);

    let mut entry = store.entry(owner);
    entry.entity = Some(who.id());
    place_near(server, who, player);
    LIVE.lock().unwrap().insert(owner, who.id());

    if fresh {
        world.add_entity(server, who);
    }

    store.mark_dirty(server);

    if entry.name.is_empty() {
        Dialogue::say(server, who.id(), "first", None, Action::Intro, None);
    }

    save(server, who);
    Some(who)
}

/// Place companion near player.
pub fn place_near(server: &mut dyn ServerHost, who: EntityRef, player: &Player) {
    let world = player.level(server).ok().flatten().unwrap();
    let origin = player.position(server);

    let mut chosen = origin;
    'outer: for radius in 2..=4 {
        for (dx, dz) in [(radius, 0), (-radius, 0), (0, radius), (0, -radius)] {
            for dy in [0, 1, -1, 2, -2] {
                let p = origin + Vec3::new(dx as f64, dy as f64, dz as f64);
                if safe_spot(server, world, who, p) {
                    chosen = p;
                    break 'outer;
                }
            }
        }
    }

    who.stop(server);
    who.set_no_ai(server, true); // temporary
    let yaw = (player.position(server).z - chosen.z)
        .atan2(player.position(server).x - chosen.x)
        .to_degrees()
        - 90.0;
    who.teleport_to(server, chosen);
    who.set_rotation(server, yaw, 0.0);
    who.set_head_rotation(server, yaw);
}

/// Check if a spot is safe for spawning.
fn safe_spot(server: &dyn ServerHost, world: &Level, who: EntityRef, pos: Vec3) -> bool {
    let block_pos = pos.floor().as_block_pos();
    if !world.is_block_empty(server, block_pos) {
        return false;
    }
    let below = block_pos.down();
    let floor = world.block_state(server, below);
    if floor.is_air() || floor.is_liquid() || floor.is_fire() || floor.is_cactus() {
        return false;
    }
    // Check collision
    who.collision_box(server)
        .map(|b| b.offset(pos).is_clear(server))
        .unwrap_or(false)
}

/// Save companion to store.
pub fn save(server: &mut dyn ServerHost, who: EntityRef) {
    if who
        .level(server)
        .map(|l| l.is_client(server))
        .unwrap_or(true)
    {
        return;
    }
    let Some(owner) = who.buddy_owner(server) else {
        return;
    };

    let mut store = CompanionStore::of_mut(server);
    let entry = store.entry(owner);
    if entry.entity.is_none() || entry.entity == Some(who.id()) {
        entry.entity = Some(who.id());
        entry.snapshot = who.save_nbt(server).unwrap_or_default();
        store.mark_dirty(server);
    }
}

/// Confirm a name from the naming screen.
pub fn confirm_name(server: &mut dyn ServerHost, player: &Player, value: &str) -> bool {
    if !pending(server, player.uuid()) {
        return false;
    }
    if !Names::valid(value) {
        prompt(server, player, "borya_colors.naming.invalid");
        return false;
    }

    let Some(who) = ensure(server, player) else {
        prompt(server, player, "borya_colors.naming.approaching");
        return false;
    };

    rename(server, player, value);
    GRACE
        .lock()
        .unwrap()
        .insert(player.uuid(), server.game_time() + 100);
    player.reset_fall_distance(server);
    player.set_velocity(server, Vec3::ZERO);

    if ServerPlayNetworking::can_send(player, crate::companions::buddy_packets::NamingPacket::ID) {
        ServerPlayNetworking::send(
            player,
            crate::companions::buddy_packets::NamingPacket {
                required: false,
                message: String::new(),
            },
        );
    }

    Dialogue::say(server, who.id(), "named", None, Action::Joy, None);
    true
}

/// Rename companion.
pub fn rename(server: &mut dyn ServerHost, player: &Player, value: &str) -> bool {
    if !Names::valid(value) {
        return false;
    }
    let Some(who) = current(server, player.uuid()) else {
        return false;
    };
    let name = Names::normalize(value);
    let mut store = CompanionStore::of_mut(server);
    store.entry(player.uuid()).name = name.clone();
    who.set_custom_name(server, Some(Text::literal(&name)));
    who.set_custom_name_visible(server, true);
    save(server, who);
    true
}

/// Send naming prompt to player.
fn prompt(server: &mut dyn ServerHost, player: &Player, message: &str) {
    if !pending(server, player.uuid()) {
        return;
    }
    LAST_PROMPT
        .lock()
        .unwrap()
        .insert(player.uuid(), server.game_time());
    if ServerPlayNetworking::can_send(player, crate::companions::buddy_packets::NamingPacket::ID) {
        ServerPlayNetworking::send(
            player,
            crate::companions::buddy_packets::NamingPacket {
                required: true,
                message: message.to_string(),
            },
        );
    }
}

/// Main server tick.
fn server_tick(server: &mut dyn ServerHost) {
    // Clean up grace periods
    let now = server.game_time();
    GRACE.lock().unwrap().retain(|_, &mut t| t > now);

    // Per-player checks
    for player in server.players() {
        if player.is_creative(server) {
            continue;
        }
        let owner = player.uuid();

        // Periodic ensure (every 20 ticks)
        if now % 20 == 0 {
            if current(server, owner).is_none()
                || current(server, owner)
                    .map(|e| e.level(server) != player.level(server))
                    .unwrap_or(true)
            {
                ensure(server, player);
            }
        }

        // Pending naming handling
        if pending(server, owner) {
            player.reset_fall_distance(server);
            player.set_velocity(server, Vec3::ZERO);
            player.set_no_ai(server, true);

            let last_prompt = LAST_PROMPT
                .lock()
                .unwrap()
                .get(&owner)
                .copied()
                .unwrap_or(-1000);
            if now - last_prompt >= 60 {
                prompt(server, player, "");
            }

            // Intro animation after delay
            if let Some(who) = current(server, owner) {
                let action_start = who.buddy_action_start(server);
                if now - action_start >= Action::Intro.ticks() as i64 + 40 {
                    who.buddy_animate(server, Action::Intro);
                }
            }
        }
    }

    // Social engine tick
    SocialEngine::tick(server);

    // Ambient dialogue (every 100 ticks)
    if now % 100 == 0 {
        for who in live(server) {
            if !who.is_alive(server) {
                continue;
            }
            let Some(owner) = who.buddy_owner(server) else {
                continue;
            };
            if pending(server, owner)
                || SocialEngine::active(who)
                || !SocialEngine::idle(server, who)
            {
                continue;
            }
            // TODO: Check bubble speaking state

            if let Some(player) = server.player(owner) {
                if player.distance_to(server, who) > 18.0 {
                    continue;
                }

                // Check for visitors
                let mut met_visitor = false;
                for visitor in server.players() {
                    if visitor.uuid() != owner
                        && !visitor.is_creative(server)
                        && visitor.level(server) == who.level(server)
                        && visitor.distance_to(server, who) < 7.0
                        && who.can_see(server, visitor)
                        && who.add_buddy_player(server, visitor.uuid())
                    {
                        Dialogue::say(
                            server,
                            who.id(),
                            "other_player",
                            None,
                            Action::Curious,
                            Some(visitor.uuid()),
                        );
                        save(server, who);
                        met_visitor = true;
                        break;
                    }
                }

                if !met_visitor {
                    let ambient_next = AMBIENT
                        .lock()
                        .unwrap()
                        .get(&owner)
                        .copied()
                        .unwrap_or(now + 200);
                    if now >= ambient_next {
                        let item = player.held_item(server);
                        let is_fish = matches!(
                            item.item_id(server).as_str(),
                            "minecraft:cod"
                                | "minecraft:salmon"
                                | "minecraft:tropical_fish"
                                | "minecraft:pufferfish"
                        );
                        let event = if is_fish {
                            "fish"
                        } else if player.health(server) < 10.0 {
                            "worry"
                        } else if player
                            .level(server)
                            .and_then(|l| l.is_raining(server))
                            .unwrap_or(false)
                        {
                            "rain"
                        } else if player
                            .level(server)
                            .and_then(|l| l.is_night(server))
                            .unwrap_or(false)
                        {
                            "night"
                        } else {
                            "idle"
                        };
                        Dialogue::say(server, who.id(), event, None, Action::Curious, None);
                        AMBIENT
                            .lock()
                            .unwrap()
                            .insert(owner, now + 600 + (rand::random::<i64>() % 600));
                    } else {
                        AMBIENT
                            .lock()
                            .unwrap()
                            .entry(owner)
                            .or_insert(now + 300 + (rand::random::<i64>() % 400));
                    }
                }
            }
        }
    }
}
