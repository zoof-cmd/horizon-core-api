//! SocialEngine — social games between two Borya companions (meet, tag, hide, dance).
use crate::companions::{action::Action, CompanionManager, Dialogue};
use mod_api::{EntityRef, Level, Player, ServerHost, Vec3};
use std::collections::{HashMap, HashSet};
use std::sync::{LazyLock, Mutex};

type Uuid = u128;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Game {
    Meet,
    Tag,
    Hide,
    Dance,
}

#[derive(Debug)]
struct Session {
    a: u32, // Entity ID
    b: u32, // Entity ID
    game: Game,
    start: i64, // Game time
    center: Vec3,
    hide: Vec3,
    first_spoke: bool,
    reply_spoke: bool,
    started: bool,
    found: bool,
    runner: i32,
    tags: i32,
    last_tag: i64,
}

static PLAYING: LazyLock<Mutex<HashMap<Uuid, Session>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));
static NEXT_GAME: LazyLock<Mutex<HashMap<Uuid, i64>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

/// Clear all social state (server stop).
pub fn clear() {
    PLAYING.lock().unwrap().clear();
    NEXT_GAME.lock().unwrap().clear();
}

/// Check if a companion is currently in a social game.
pub fn active(entity: EntityRef) -> bool {
    let owner = entity.buddy_owner(entity.host()).unwrap_or_default();
    let playing = PLAYING.lock().unwrap();
    owner != Uuid::default()
        && (CompanionManager::pending(entity.host(), owner) || playing.contains_key(&owner))
}

/// Check if a companion is idle and available for social games.
pub fn idle(host: &dyn ServerHost, entity: EntityRef) -> bool {
    if !entity.is_alive(host)
        || entity.is_sleeping(host)
        || entity.is_in_lava(host)
        || entity.is_on_fire(host)
        || entity.hurt_time(host) > 0
        || entity.is_ordered_to_sit(host)
        || entity.is_fleeing(host)
        || crate::borya_colors::color_state::get_start(host, entity) >= 0
    {
        return false;
    }
    // Check current task rank (TODO: integrate with mcfriend task system)
    // For now, assume idle if no social game active
    !active(entity)
}

/// Try to begin a social game between two companions.
pub fn begin(a: EntityRef, b: EntityRef, requested: Game) -> bool {
    let host = a.host();

    if a.id() == b.id()
        || a.level(host) != b.level(host)
        || !idle(host, a)
        || !idle(host, b)
        || active(a)
        || active(b)
        || a.distance_to(host, b) > 10.0
    // TODO: Check bubble speaking state
    {
        return false;
    }

    let owner_a = a.buddy_owner(host).unwrap_or_default();
    let owner_b = b.buddy_owner(host).unwrap_or_default();

    if owner_a == Uuid::default()
        || owner_b == Uuid::default()
        || owner_a == owner_b
        || host.player(owner_a).is_none()
        || host.player(owner_b).is_none()
        || !a.can_see(host, b)
    {
        return false;
    }

    let game = if !a.buddy_friends(host).contains(&owner_b) {
        Game::Meet
    } else {
        requested
    };

    let session = Session {
        a: a.id(),
        b: b.id(),
        game,
        start: host
            .level(a.level(host).unwrap())
            .and_then(|l| l.game_time(host))
            .unwrap_or(0),
        center: a.position(host).midpoint(b.position(host)),
        hide: find_spot(host, a, b, 4.0, 2.0),
        first_spoke: false,
        reply_spoke: false,
        started: false,
        found: false,
        runner: 0,
        tags: 0,
        last_tag: 0,
    };

    let mut playing = PLAYING.lock().unwrap();
    playing.insert(owner_a, session);
    playing.insert(owner_b, session);

    a.stop(host);
    b.stop(host);

    true
}

/// Server tick — update all active social games.
pub fn tick(server: &mut dyn ServerHost) {
    // Check timeouts and validity
    let mut playing = PLAYING.lock().unwrap();
    let mut to_remove = Vec::new();

    for (owner, session) in playing.iter() {
        let Some(a) = server.entity(session.a) else {
            to_remove.push(*owner);
            continue;
        };
        let Some(b) = server.entity(session.b) else {
            to_remove.push(*owner);
            continue;
        };

        let owner_a = a.buddy_owner(server).unwrap_or_default();
        let owner_b = b.buddy_owner(server).unwrap_or_default();

        let player_a = server.player(owner_a);
        let player_b = server.player(owner_b);

        let game_time = server
            .level(a.level(server).unwrap())
            .and_then(|l| l.game_time(server))
            .unwrap_or(0);

        if player_a.is_none()
            || player_b.is_none()
            || !idle(server, a)
            || !idle(server, b)
            || a.level(server) != b.level(server)
            || player_a
                .as_ref()
                .map(|p| p.distance_to(server, a) > 32.0)
                .unwrap_or(true)
            || player_b
                .as_ref()
                .map(|p| p.distance_to(server, b) > 32.0)
                .unwrap_or(true)
            || game_time - session.start > 440
        {
            to_remove.push(*owner);
        }
    }

    for owner in to_remove {
        if let Some(session) = playing.remove(&owner) {
            cancel_entity(server, session.a);
            cancel_entity(server, session.b);
        }
    }

    // Spontaneous game initiation every 40 ticks
    if server.game_time() % 40 == 0 {
        let all: Vec<EntityRef> = CompanionManager::live(server).collect();
        let mut next_game = NEXT_GAME.lock().unwrap();

        for i in 0..all.len() {
            let a = all[i];
            let owner = a.buddy_owner(server).unwrap_or_default();
            if owner == Uuid::default() || active(a) {
                continue;
            }
            let server_time = server.game_time();
            if server_time < *next_game.get(&owner).unwrap_or(&0) {
                continue;
            }

            for j in (i + 1)..all.len() {
                let b = all[j];
                let owner_b = b.buddy_owner(server).unwrap_or_default();
                if owner_b == Uuid::default()
                    || server_time < *next_game.get(&owner_b).unwrap_or(&0)
                {
                    continue;
                }

                use rand::Rng;
                let mut rng = rand::rng();
                let game = match rng.random_range(0..3) {
                    0 => Game::Tag,
                    1 => Game::Hide,
                    _ => Game::Dance,
                };

                if begin(a, b, game) {
                    break;
                }
            }
        }
    }
}

/// Cancel a social game for a companion.
pub fn cancel(entity: EntityRef) {
    let host = entity.host();
    let owner = entity.buddy_owner(host).unwrap_or_default();
    let mut playing = PLAYING.lock().unwrap();
    if let Some(session) = playing.remove(&owner) {
        for &eid in &[session.a, session.b] {
            let other_owner = host
                .entity(eid)
                .ok()
                .flatten()
                .and_then(|e| e.buddy_owner(host))
                .unwrap_or_default();
            playing.remove(&other_owner);
            let mut next = NEXT_GAME.lock().unwrap();
            if let Some(player) = host.player(other_owner) {
                next.insert(
                    other_owner,
                    player.game_time() + 700 + rand::random::<i64>() % 500,
                );
            }
            if let Some(e) = host.entity(eid) {
                e.stop(host);
                e.set_sitting(host, false);
                e.buddy_animate(host, Action::None);
            }
        }
    }
}

fn cancel_entity(host: &mut dyn ServerHost, eid: u32) {
    if let Some(e) = host.entity(eid) {
        let owner = e.buddy_owner(host).unwrap_or_default();
        let mut next = NEXT_GAME.lock().unwrap();
        if let Some(player) = host.player(owner) {
            next.insert(
                owner,
                player.game_time() + 700 + rand::random::<i64>() % 500,
            );
        }
        e.stop(host);
        e.set_sitting(host, false);
        e.buddy_animate(host, Action::None);
    }
}

/// Per-entity step function called from SocialTask.
pub fn step(entity: EntityRef) {
    let host = entity.host();
    let owner = entity.buddy_owner(host).unwrap_or_default();

    if CompanionManager::pending(host, owner) {
        entity.stop(host);
        if let Some(player) = host.player(owner) {
            entity.look_at(host, player.position(host));
        }
        return;
    }

    let session = {
        let playing = PLAYING.lock().unwrap();
        playing.get(&owner).cloned()
    };

    if let Some(mut session) = session {
        let friend_id = if entity.id() == session.a {
            session.b
        } else {
            session.a
        };
        let Some(friend) = host.entity(friend_id) else {
            return;
        };

        entity.look_at(host, friend.position(host));

        // Blink occasionally
        if host.game_time() % 50 == 0 {
            entity.blink(host);
        }

        // Only the first entity (a) drives the game logic
        if entity.id() != session.a {
            return;
        }

        let game_time = host.game_time();
        let t = game_time - session.start;

        // First interaction
        if !session.first_spoke {
            session.first_spoke = Dialogue::say(
                host,
                session.a,
                if session.game == Game::Meet {
                    "meet"
                } else {
                    "invite"
                },
                Some(session.b),
                Action::Wave,
                None,
            );
            update_session(host, &session);
            return;
        }

        if session.first_spoke {
            // Reply from friend
            if t >= 70 && !session.reply_spoke {
                session.reply_spoke = Dialogue::say(
                    host,
                    session.b,
                    if session.game == Game::Meet {
                        "meet_reply"
                    } else {
                        "accept"
                    },
                    Some(session.a),
                    Action::Bow,
                    None,
                );
                update_session(host, &session);
            }

            match session.game {
                Game::Meet => {
                    if t >= 160 {
                        // Become friends
                        if let (Some(a_ent), Some(b_ent)) =
                            (host.entity(session.a), host.entity(session.b))
                        {
                            let owner_a = a_ent.buddy_owner(host).unwrap_or_default();
                            let owner_b = b_ent.buddy_owner(host).unwrap_or_default();
                            a_ent.add_buddy_friend(host, owner_b);
                            b_ent.add_buddy_friend(host, owner_a);
                            Dialogue::say(
                                host,
                                session.a,
                                "friends",
                                Some(session.b),
                                Action::Joy,
                                None,
                            );
                            CompanionManager::save(host, a_ent);
                            CompanionManager::save(host, b_ent);
                            finish(host, &session, false);
                        }
                    }
                }
                Game::Tag | Game::Hide | Game::Dance => {
                    if t >= 120 {
                        if !session.started {
                            session.started = true;
                            let (event, action) = match session.game {
                                Game::Tag => ("tag_start", Action::Tag),
                                Game::Hide => ("hide_start", Action::Seek),
                                Game::Dance => ("dance_start", Action::Dance),
                            };
                            Dialogue::say(host, session.a, event, Some(session.b), action, None);
                            friend.buddy_animate(host, action);
                            update_session(host, &session);
                        }

                        let play = t - 120;

                        match session.game {
                            Game::Dance => {
                                if play % 150 == 0 {
                                    if let (Some(a_ent), Some(b_ent)) =
                                        (host.entity(session.a), host.entity(session.b))
                                    {
                                        a_ent.buddy_animate(host, Action::Dance);
                                        b_ent.buddy_animate(host, Action::Dance);
                                    }
                                }
                                if play % 15 == 0 {
                                    // Spawn particles
                                    for &eid in &[session.a, session.b] {
                                        if let Some(e) = host.entity(eid) {
                                            let pos = e.position(host) + Vec3::new(0.0, 2.0, 0.0);
                                            host.level(e.level(host).unwrap()).map(|l| {
                                                l.send_particles(
                                                    host,
                                                    "minecraft:happy_villager",
                                                    pos,
                                                    1,
                                                    0.1,
                                                    0.1,
                                                    0.1,
                                                    0.0,
                                                );
                                            });
                                        }
                                    }
                                }
                            }
                            Game::Tag => {
                                let runner_id = if session.runner % 2 == 0 {
                                    session.b
                                } else {
                                    session.a
                                };
                                let seeker_id = if runner_id == session.a {
                                    session.b
                                } else {
                                    session.a
                                };
                                if play % 25 == 0 {
                                    if let (Some(runner), Some(seeker)) =
                                        (host.entity(runner_id), host.entity(seeker_id))
                                    {
                                        let angle = (play / 25) as f64 * 0.9;
                                        let spot = find_spot_offset(
                                            host,
                                            runner,
                                            angle.cos() * 4.0,
                                            angle.sin() * 4.0,
                                        );
                                        move_to(host, runner, spot);
                                        move_to(host, seeker, runner.position(host));
                                    }
                                }
                                if play - session.last_tag > 55 {
                                    if let (Some(runner), Some(seeker)) =
                                        (host.entity(runner_id), host.entity(seeker_id))
                                    {
                                        if runner.distance_to(host, seeker) < 2.8 {
                                            session.runner += 1;
                                            session.tags += 1;
                                            session.last_tag = play;
                                            Dialogue::say(
                                                host,
                                                seeker_id,
                                                "tag_caught",
                                                Some(runner_id),
                                                Action::Joy,
                                                None,
                                            );
                                            if let Some(runner_ent) = host.entity(runner_id) {
                                                runner_ent.buddy_animate(host, Action::Surprise);
                                            }
                                            update_session(host, &session);
                                        }
                                    }
                                }
                            }
                            Game::Hide => {
                                if play < 50 {
                                    if play == 0 {
                                        if let Some(b_ent) = host.entity(session.b) {
                                            move_to(host, b_ent, session.hide);
                                        }
                                    }
                                    if play == 0 {
                                        if let Some(a_ent) = host.entity(session.a) {
                                            a_ent.look_at_timed(host, 3, 2.5);
                                        }
                                    }
                                } else if !session.found {
                                    if play % 25 == 0 {
                                        if let (Some(a_ent), Some(b_ent)) =
                                            (host.entity(session.a), host.entity(session.b))
                                        {
                                            move_to(host, a_ent, b_ent.position(host));
                                        }
                                    }
                                    if let (Some(a_ent), Some(b_ent)) =
                                        (host.entity(session.a), host.entity(session.b))
                                    {
                                        if a_ent.distance_to(host, b_ent) < 4.0
                                            && a_ent.can_see(host, b_ent)
                                        {
                                            session.found = true;
                                            Dialogue::say(
                                                host,
                                                session.a,
                                                "hide_found",
                                                Some(session.b),
                                                Action::Joy,
                                                None,
                                            );
                                            b_ent.buddy_animate(host, Action::Shy);
                                            update_session(host, &session);
                                        }
                                    }
                                }
                            }
                        }

                        if t >= 410 {
                            finish(host, &session, true);
                        }
                    }
                }
            }
        }
    }
}

fn update_session(host: &dyn ServerHost, session: &Session) {
    let mut playing = PLAYING.lock().unwrap();
    if let Some(s) = playing.get_mut(
        &host
            .entity(session.a)
            .ok()
            .flatten()
            .and_then(|e| e.buddy_owner(host))
            .unwrap_or_default(),
    ) {
        *s = session.clone();
    }
}

fn finish(host: &mut dyn ServerHost, session: &Session, game: bool) {
    let a = host.entity(session.a);
    let b = host.entity(session.b);
    cancel(host.entity(session.a).unwrap());
    if game {
        if let Some(a_ent) = a {
            Dialogue::say(
                host,
                a_ent.id(),
                "game_end",
                Some(session.b),
                Action::Bow,
                None,
            );
        }
        if let Some(b_ent) = b {
            b_ent.buddy_animate(host, Action::Laugh);
        }
    }
}

fn find_spot(host: &dyn ServerHost, a: EntityRef, b: EntityRef, x: f64, z: f64) -> Vec3 {
    let center = a.position(host).midpoint(b.position(host));
    let target = center + Vec3::new(x, 0.0, z);
    // Check a few Y offsets
    for dy in [0, 1, -1] {
        let p = target + Vec3::new(0.0, dy as f64, 0.0);
        if safe_spot(host, a, p) {
            return p;
        }
    }
    a.position(host)
}

fn find_spot_offset(host: &dyn ServerHost, who: EntityRef, x: f64, z: f64) -> Vec3 {
    let pos = who.position(host) + Vec3::new(x, 0.0, z);
    for dy in [0, 1, -1] {
        let p = pos + Vec3::new(0.0, dy as f64, 0.0);
        if safe_spot(host, who, p) {
            return p;
        }
    }
    who.position(host)
}

fn safe_spot(host: &dyn ServerHost, who: EntityRef, pos: Vec3) -> bool {
    let level = host.level(who.level(host).unwrap()).ok().flatten();
    let Some(level) = level else {
        return false;
    };
    let block_pos = pos.floor().as_block_pos();
    level.is_block_empty(host, block_pos)
        && level.block_state(host, block_pos.down()).is_solid()
        && !level.block_state(host, block_pos).is_liquid()
        && who
            .collision_box(host)
            .map(|b| b.offset(pos).is_clear(host))
            .unwrap_or(false)
}

fn move_to(host: &mut dyn ServerHost, who: EntityRef, target: Vec3) {
    let level = host.level(who.level(host).unwrap()).ok().flatten();
    let Some(level) = level else {
        return;
    };
    if safe_spot(host, who, target) && who.position(host).distance_to(target) <= 100.0 {
        let from = who.position(host) + Vec3::new(0.0, 0.6, 0.0);
        let to = target + Vec3::new(0.0, 0.2, 0.0);
        if let Ok(hit) = level.raycast(host, from, to, who) {
            if hit.is_miss() {
                who.teleport_to(host, target);
            }
        }
    }
}
