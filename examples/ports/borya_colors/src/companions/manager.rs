//! Companion lifecycle and persistent owner/name associations.
use super::{
    action::Action,
    companion::{BORYA, CompanionExt, companion_data, set_companion_data},
    dialogue, names,
    store::CompanionStore,
};
use horizon_core_api::attachments::Holder;
use horizon_core_api::fabric::{
    ServerEntityEvents, ServerLifecycleEvents, ServerPlayConnectionEvents, ServerTickEvents,
};
use horizon_core_api::mob_ai::TamableAnimal;
use mod_api::{
    Compound, EntityRef, Hand, Host, PlayerRef, RandomSource, ServerHost, SpawnReason, Tag, Text,
};
use std::collections::HashMap;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{LazyLock, Mutex};

static LIVE: LazyLock<Mutex<HashMap<u128, u32>>> = LazyLock::new(|| Mutex::new(HashMap::new()));
static GRACE: LazyLock<Mutex<HashMap<u128, i64>>> = LazyLock::new(|| Mutex::new(HashMap::new()));
static LAST_PROMPT: LazyLock<Mutex<HashMap<u128, i64>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));
static TICK: AtomicI64 = AtomicI64::new(0);
static AMBIENT: LazyLock<Mutex<HashMap<u128, i64>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

pub fn tick_count() -> i64 {
    TICK.load(Ordering::Relaxed)
}

pub fn register() {
    ServerLifecycleEvents::SERVER_STARTING.register(|_| {
        LIVE.lock().unwrap_or_else(|e| e.into_inner()).clear();
        GRACE.lock().unwrap_or_else(|e| e.into_inner()).clear();
        LAST_PROMPT
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clear();
        TICK.store(0, Ordering::Relaxed);
        AMBIENT.lock().unwrap_or_else(|e| e.into_inner()).clear();
        super::social_engine::clear();
    });
    ServerLifecycleEvents::SERVER_STOPPING.register(|host| {
        for entity in live(host) {
            save(host, entity);
        }
    });
    ServerEntityEvents::ENTITY_LOAD.register(|host, _, id, _| {
        let Some(entity) = host.entity(id) else {
            return;
        };
        let Some(owner) = entity.buddy_owner(host) else {
            return;
        };
        let Some(uuid) = entity.known_uuid(host) else {
            return;
        };
        let mut store = CompanionStore::of_mut(host);
        let entry = store.entry(owner);
        if entry.entity.is_some_and(|stored| stored != uuid) {
            entity.discard(host);
            return;
        }
        entry.entity = Some(uuid);
        store.mark_dirty(host);
        if host.player(owner).is_some() {
            LIVE.lock()
                .unwrap_or_else(|e| e.into_inner())
                .insert(owner, id);
        } else {
            if save(host, entity) {
                entity.discard(host);
            }
        }
    });
    ServerEntityEvents::ENTITY_UNLOAD.register(|host, _, id, _| {
        let Some(entity) = host.entity(id) else {
            // TODO(Library): unload notifications can arrive after the entity is unavailable.
            LIVE.lock()
                .unwrap_or_else(|e| e.into_inner())
                .retain(|_, live| *live != id);
            return;
        };
        let Some(owner) = entity.buddy_owner(host) else {
            return;
        };
        let was_live = LIVE.lock().unwrap_or_else(|e| e.into_inner()).get(&owner) == Some(&id);
        if was_live {
            save(host, entity);
            LIVE.lock()
                .unwrap_or_else(|e| e.into_inner())
                .remove(&owner);
        }
    });
    ServerPlayConnectionEvents::JOIN.register(|host, uuid, _| {
        let Some(player) = host.player(uuid) else {
            return;
        };
        let mut store = CompanionStore::of_mut(host);
        store.entry(uuid);
        store.mark_dirty(host);
        if let Some(entity) = ensure(host, player) {
            place_near(host, entity, player);
            if !pending(host, uuid) {
                let _ = dialogue::say(host, entity.id(), "rejoin", None, Action::Wave, None);
            }
        }
        prompt(host, player, "");
    });
    ServerPlayConnectionEvents::DISCONNECT.register(|host, uuid, _| {
        if let Some(entity) = current(host, uuid) {
            super::social_engine::cancel(host, entity, TICK.load(Ordering::Relaxed));
            if save(host, entity) {
                entity.discard(host);
            }
        }
        LIVE.lock().unwrap_or_else(|e| e.into_inner()).remove(&uuid);
        GRACE
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(&uuid);
        LAST_PROMPT
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(&uuid);
    });
    ServerTickEvents::END_SERVER_TICK.register(tick);
}

pub fn pending(host: &mut dyn ServerHost, owner: u128) -> bool {
    CompanionStore::of(host)
        .entries
        .get(&owner)
        .is_some_and(|entry| entry.name.is_empty())
}

pub fn protected_player(host: &mut dyn ServerHost, player: PlayerRef) -> bool {
    pending(host, player.uuid())
        || GRACE
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(&player.uuid())
            .is_some_and(|&until| until > TICK.load(Ordering::Relaxed))
}

pub fn current(host: &dyn Host, owner: u128) -> Option<EntityRef> {
    let id = *LIVE.lock().unwrap_or_else(|e| e.into_inner()).get(&owner)?;
    let entity = host.entity(id)?;
    if entity.buddy_owner(host) != Some(owner) || host.living(entity)?.alive(host) != Some(true) {
        return None;
    }
    Some(entity)
}

pub fn live(host: &dyn Host) -> Vec<EntityRef> {
    let owners: Vec<_> = LIVE
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .keys()
        .copied()
        .collect();
    owners
        .into_iter()
        .filter_map(|owner| current(host, owner))
        .collect()
}

fn new_data(owner: u128) -> Compound {
    let mut tracked = Compound::new();
    tracked.insert("FACE".into(), Tag::Compound(Compound::new()));
    let mut says = Compound::new();
    says.insert("т".into(), Tag::String("".into()));
    says.insert("как".into(), Tag::String("спокойно".into()));
    says.insert("н".into(), Tag::Int(0));
    tracked.insert("SAYS".into(), Tag::Compound(says));
    tracked.insert("VEIN".into(), Tag::Int(0));
    tracked.insert("VEIN_HOLD".into(), Tag::Float(0f32.to_bits()));
    tracked.insert("LIE".into(), Tag::Int(-1));
    for key in ["SHOWS", "LOOKS", "TIGHT"] {
        tracked.insert(key.into(), Tag::Byte(0));
    }
    tracked.insert("HUNT".into(), Tag::Float(0f32.to_bits()));
    let mut nbt = Compound::new();
    for key in [
        "Обморок",
        "Погиб",
        "ПроводыОтказ",
        "ПроводыБросили",
        "РазбудилиДоУтра",
        "РазбудилиБезСил",
        "ОбидаЗаСтену",
        "НораСтоя",
        "УДома",
        "ДомойПоКнопке",
        "ДомойРазошлись",
        "Поздороваться",
        "БылРядом",
        "ЗаМнойДалеко",
        "ПешкомПослеСмерти",
    ] {
        nbt.insert(key.into(), Tag::Byte(0));
    }
    nbt.insert("Проводы".into(), Tag::Int(0));
    nbt.insert("ТвоихСмертей".into(), Tag::Int(-1));
    nbt.insert("УдаровВоСне".into(), Tag::Int(0));
    nbt.insert("ЗаМнойС".into(), Tag::Long(0));
    for key in ["РазбудилиВ", "ОбиделсяДо", "УдарыВоСнеС"] {
        nbt.insert(key.into(), Tag::Long(-1));
    }
    for key in ["НораОткрыть", "НораВход"] {
        nbt.insert(key.into(), Tag::LongArray(Vec::new()));
    }
    nbt.insert("ДроваОтказ".into(), Tag::String("".into()));
    nbt.insert("ДомНочей".into(), Tag::Int(0));
    nbt.insert("ДомДругойX".into(), Tag::Double(0f64.to_bits()));
    nbt.insert("ДомДругойZ".into(), Tag::Double(0f64.to_bits()));
    nbt.insert("ДомДень".into(), Tag::Long(-1));
    nbt.insert("Инвентарь".into(), Tag::Compound(Compound::new()));
    nbt.insert("Выключатели".into(), Tag::Compound(Compound::new()));
    let mut data = Compound::new();
    data.insert(
        "owner".into(),
        Tag::LongArray(vec![(owner >> 64) as i64, owner as i64]),
    );
    data.insert("name".into(), Tag::String("Боря".into()));
    data.insert("nbt".into(), Tag::Compound(nbt));
    data.insert("tracked".into(), Tag::Compound(tracked));
    // TODO(Library): share mcfriend's Borya factory rather than duplicating its initial data.
    data
}

pub fn ensure(host: &mut dyn ServerHost, player: PlayerRef) -> Option<EntityRef> {
    if player.is_spectator(host) != Some(false) {
        return None;
    }
    let owner = player.uuid();
    let level = player.entity().level(host)?;
    if let Some(existing) = current(host, owner) {
        if existing.level(host) == Some(level) {
            return Some(existing);
        }
        if !save(host, existing) {
            return None;
        }
        existing.discard(host);
        LIVE.lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(&owner);
    }
    let mut store = CompanionStore::of_mut(host);
    let entry = store.entry(owner).clone();
    let position = player.entity().position(host)?;
    let adopt = if entry.entity.is_none() && entry.snapshot.is_empty() {
        level
            .entities_in(host, position.map(|v| v - 32.0), position.map(|v| v + 32.0))?
            .into_iter()
            .filter(|entity| {
                companion_data(host, *entity).is_some() && entity.buddy_owner(host).is_none()
            })
            .filter_map(|entity| {
                let pos = entity.position(host)?;
                let distance = (0..3).map(|i| (pos[i] - position[i]).powi(2)).sum::<f64>();
                (distance < 1024.0).then_some((distance, entity))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, entity)| entity)
    } else {
        None
    };
    let fresh = adopt.is_none();
    let entity = match adopt {
        Some(entity) => entity,
        None => level.spawn_mob(host, "minecraft:cat", position, SpawnReason::Event)?,
    };
    let Some(living) = host.living(entity) else {
        entity.discard(host);
        return None;
    };
    let Some(mob) = host.mob(entity) else {
        entity.discard(host);
        return None;
    };
    if !mob.set_persistence_required(host) || TamableAnimal(living).tame(host, player).is_err() {
        if fresh {
            entity.discard(host);
        }
        return None;
    }
    let mut snapshot = entry.snapshot.clone();
    let attachment = match snapshot.remove(&"borya_colors:attachment".into()) {
        Some(Tag::Compound(data)) => data,
        _ => companion_data(host, entity).unwrap_or_else(|| new_data(owner)),
    };
    for key in ["UUID", "Passengers", "Leash"] {
        snapshot.remove(&key.into());
    }
    if fresh && !snapshot.is_empty() && !entity.merge_nbt(host, snapshot) {
        entity.discard(host);
        return None;
    }
    if BORYA
        .set(host, Holder::Entity(entity.id()), attachment)
        .is_err()
        || !entity.set_buddy_owner(host, Some(owner))
    {
        if fresh {
            entity.discard(host);
        }
        return None;
    }
    if fresh && entry.snapshot.is_empty() {
        let _ = living.set_attribute_base(host, "minecraft:max_health", 20.0);
        let _ = living.set_health(host, 20.0);
        let _ = living.set_attribute_base(host, "minecraft:movement_speed", 0.27738461538461534);
        let _ = living.set_attribute_base(host, "minecraft:step_height", 0.6);
        // TODO(port mcfriend): initialize the original Borya starter inventory.
    }
    let title = if entry.name.is_empty() {
        Text::translate("borya_colors.companion.new", vec![])
    } else {
        Text::literal(&entry.name)
    };
    let _ = entity.set_custom_name(host, Some(title));
    let uuid = entity.known_uuid(host)?;
    store.entry(owner).entity = Some(uuid);
    store.mark_dirty(host);
    LIVE.lock()
        .unwrap_or_else(|e| e.into_inner())
        .insert(owner, entity.id());
    place_near(host, entity, player);
    if entry.name.is_empty() {
        let _ = dialogue::say(host, entity.id(), "first", None, Action::Intro, None);
    }
    save(host, entity);
    Some(entity)
}

pub fn place_near(host: &mut dyn ServerHost, entity: EntityRef, player: PlayerRef) {
    let Some(position) = player.entity().position(host) else {
        return;
    };
    let origin = position.map(|value| value.floor() as i32);
    let mut chosen = None;
    'search: for radius in 2..=4 {
        for (dx, dz) in [(radius, 0), (-radius, 0), (0, radius), (0, -radius)] {
            for dy in [0, 1, -1, 2, -2] {
                let pos = [origin[0] + dx, origin[1] + dy, origin[2] + dz];
                if safe_spot(host, entity, pos) {
                    chosen = Some(pos);
                    break 'search;
                }
            }
        }
    }
    let pos = chosen.unwrap_or(origin);
    let destination = [pos[0] as f64 + 0.5, pos[1] as f64, pos[2] as f64 + 0.5];
    let yaw = ((position[2] - destination[2])
        .atan2(position[0] - destination[0])
        .to_degrees()
        - 90.0) as f32;
    if let Some(mob) = host.mob(entity) {
        let _ = mob.stop(host);
    }
    let _ = entity.teleport_to(host, destination, Some([yaw, 0.0]));
}

pub fn safe_spot(host: &dyn Host, entity: EntityRef, pos: [i32; 3]) -> bool {
    let (Some(level), Some(current), Some(bounds)) = (
        entity.level(host),
        entity.position(host),
        entity.bounding_box(host),
    ) else {
        return false;
    };
    if !level.is_loaded(host, pos)
        || level.in_world_bounds(host, pos) != Some(true)
        || !level
            .fluid_state(host, pos)
            .is_some_and(|fluid| fluid.is_empty())
    {
        return false;
    }
    let below = [pos[0], pos[1] - 1, pos[2]];
    let Some(floor) = level.block_state(host, below) else {
        return false;
    };
    if matches!(
        floor.block().id(host).as_str(),
        "minecraft:magma_block"
            | "minecraft:campfire"
            | "minecraft:soul_campfire"
            | "minecraft:cactus"
    ) {
        return false;
    }
    let at = [pos[0] as f64 + 0.5, pos[1] as f64, pos[2] as f64 + 0.5];
    let delta = std::array::from_fn::<_, 3, _>(|i| at[i] - current[i]);
    let aabb = [
        bounds[0][0] + delta[0],
        bounds[0][1] + delta[1],
        bounds[0][2] + delta[2],
        bounds[1][0] + delta[0],
        bounds[1][1] + delta[1],
        bounds[1][2] + delta[2],
    ];
    let floor_box = [
        at[0] - 0.1,
        at[1] - 0.1,
        at[2] - 0.1,
        at[0] + 0.1,
        at[1],
        at[2] + 0.1,
    ];
    // TODO(Library): exact vanilla full-top-face check; a collision below the
    // landing point is conservative but not equivalent for partial blocks.
    level.has_collisions(host, aabb) == Some(false)
        && level.has_collisions(host, floor_box) == Some(true)
}

pub fn save(host: &mut dyn ServerHost, entity: EntityRef) -> bool {
    let Some(owner) = entity.buddy_owner(host) else {
        return false;
    };
    let Some(uuid) = entity.known_uuid(host) else {
        return false;
    };
    let Some(data) = companion_data(host, entity) else {
        return false;
    };
    let Some(mut snapshot) = entity.nbt(host) else {
        return false;
    };
    snapshot.insert("borya_colors:attachment".into(), Tag::Compound(data));
    let Ok(mut store) = CompanionStore::try_of(host) else {
        return false;
    };
    let entry = store.entry(owner);
    if entry.entity.is_none() || entry.entity == Some(uuid) {
        entry.entity = Some(uuid);
        entry.snapshot = snapshot;
        return store.mark_dirty(host);
    }
    false
}

pub fn rename(host: &mut dyn ServerHost, player: PlayerRef, value: &str) -> bool {
    if !names::valid(value) {
        return false;
    }
    let Some(entity) = current(host, player.uuid()) else {
        return false;
    };
    let name = names::normalize(value);
    if entity
        .set_custom_name(host, Some(Text::literal(&name)))
        .ok()
        != Some(true)
    {
        return false;
    }
    let mut store = CompanionStore::of_mut(host);
    store.entry(player.uuid()).name = name;
    store.mark_dirty(host);
    save(host, entity);
    true
}

pub fn confirm_name(host: &mut dyn ServerHost, player: PlayerRef, value: &str) -> bool {
    if !pending(host, player.uuid()) {
        return false;
    }
    if !names::valid(value) {
        prompt(host, player, "borya_colors.naming.invalid");
        return false;
    }
    let Some(entity) = ensure(host, player) else {
        prompt(host, player, "borya_colors.naming.approaching");
        return false;
    };
    if !rename(host, player, value) {
        return false;
    }
    GRACE
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .insert(player.uuid(), TICK.load(Ordering::Relaxed) + 100);
    let _ = player.entity().reset_fall_distance(host);
    let _ = player.set_velocity(host, [0.0; 3]);
    let _ = super::buddy_packets::send_naming(
        host,
        player,
        super::buddy_packets::NamingPacket {
            required: false,
            message: String::new(),
        },
    );
    let _ = dialogue::say(host, entity.id(), "named", None, Action::Joy, None);
    true
}

fn prompt(host: &mut dyn ServerHost, player: PlayerRef, message: &str) {
    if !pending(host, player.uuid()) {
        return;
    }
    LAST_PROMPT
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .insert(player.uuid(), TICK.load(Ordering::Relaxed));
    let _ = super::buddy_packets::send_naming(
        host,
        player,
        super::buddy_packets::NamingPacket {
            required: true,
            message: message.to_owned(),
        },
    );
    if !message.is_empty() {
        let _ = horizon_core_api::server_ui::send_action_bar(
            host,
            player,
            Text::translate(message, vec![]),
        );
    }
}

fn tick(host: &mut dyn ServerHost) {
    let now = TICK.fetch_add(1, Ordering::Relaxed) + 1;
    GRACE
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .retain(|_, until| *until > now);
    for player in host.players().server_players() {
        if player.is_spectator(host) != Some(false) {
            continue;
        }
        if now % 20 == 0
            && current(host, player.uuid())
                .is_none_or(|e| e.level(host) != player.entity().level(host))
        {
            let _ = ensure(host, player);
        }
        if pending(host, player.uuid()) {
            // TODO(Fork): freeze player movement and prevent damage while naming.
            let _ = player.entity().reset_fall_distance(host);
            let last = LAST_PROMPT
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .get(&player.uuid())
                .copied()
                .unwrap_or(-1000);
            if now - last >= 60 {
                prompt(host, player, "");
            }
            if let Some(entity) = current(host, player.uuid()) {
                if let Some(time) = entity.level(host).and_then(|level| level.game_time(host)) {
                    if time - entity.buddy_action_start(host)
                        >= i64::from(Action::Intro.ticks() + 40)
                    {
                        let _ = entity.buddy_animate(host, Action::Intro);
                    }
                }
            }
        }
    }
    if now % 100 == 0 {
        for entity in live(host) {
            save(host, entity);
            ambient(host, entity, now);
        }
    }
    super::social_engine::tick(host, now);
}

fn distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    (0..3).map(|index| (a[index] - b[index]).powi(2)).sum()
}

fn ambient(host: &mut dyn ServerHost, entity: EntityRef, now: i64) {
    let Some(owner_id) = entity.buddy_owner(host) else {
        return;
    };
    if pending(host, owner_id)
        || super::social_engine::active(host, entity)
        || !super::social_engine::idle(host, entity)
        || super::social_engine::speaking(host, entity)
    {
        return;
    }
    let Some(owner) = host.player(owner_id) else {
        return;
    };
    let Some(pos) = entity.position(host) else {
        return;
    };
    if owner
        .entity()
        .position(host)
        .is_none_or(|p| distance(p, pos) > 324.0)
    {
        return;
    }
    for visitor in host.players().server_players() {
        if visitor.uuid() == owner_id
            || visitor.is_spectator(host) != Some(false)
            || visitor.entity().level(host) != entity.level(host)
            || visitor
                .entity()
                .position(host)
                .is_none_or(|p| distance(p, pos) > 49.0)
            || host
                .living(entity)
                .and_then(|e| e.has_line_of_sight(host, visitor.entity()))
                != Some(true)
            || entity.buddy_players(host).contains(&visitor.uuid())
        {
            continue;
        }
        if entity.add_buddy_player(host, visitor.uuid()) {
            let _ = dialogue::say(
                host,
                entity.id(),
                "other_player",
                None,
                Action::Curious,
                Some(visitor.uuid()),
            );
            save(host, entity);
            return;
        }
    }
    let deadline = AMBIENT
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get(&owner_id)
        .copied();
    let Some(level) = entity.level(host) else {
        return;
    };
    if deadline.is_some_and(|deadline| now >= deadline) {
        let held = host
            .living(owner.entity())
            .and_then(|e| e.hand_item(host, Hand::Main))
            .map(|stack| stack.item().id(host))
            .unwrap_or_default();
        let fish = matches!(
            held.as_str(),
            "minecraft:cod"
                | "minecraft:salmon"
                | "minecraft:tropical_fish"
                | "minecraft:pufferfish"
        );
        let health = host.living(owner.entity()).and_then(|e| e.health(host));
        let event = if fish {
            "fish"
        } else if health.is_some_and(|health| health < 10.0) {
            "worry"
        } else if level.is_raining(host) == Some(true) {
            "rain"
        } else if level
            .day_time(host)
            .is_some_and(|time| (13000..23000).contains(&time.rem_euclid(24000)))
        {
            "night"
        } else {
            "idle"
        };
        let _ = dialogue::say(host, entity.id(), event, None, Action::Curious, None);
        if let Some(Ok(delay)) = level.with_random(host, |r| r.next_int_bound(600)) {
            AMBIENT
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .insert(owner_id, now + 600 + i64::from(delay));
        }
    } else if deadline.is_none() {
        if let Some(Ok(delay)) = level.with_random(host, |r| r.next_int_bound(400)) {
            AMBIENT
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .insert(owner_id, now + 300 + i64::from(delay));
        }
    }
}
