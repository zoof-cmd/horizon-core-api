//! Social sessions between two marked companions.
use super::{
    action::Action,
    companion::{CompanionExt, companion_data},
    dialogue, manager,
};
use mod_api::{
    EntityRef, Host, ParticleKey, ParticleOptions, RandomSource, Registrar, ServerHost, Tag,
};
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, OnceLock};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Game {
    Meet,
    Tag,
    Hide,
    Dance,
}

#[derive(Clone)]
struct Session {
    a: u128,
    b: u128,
    game: Game,
    start: i64,
    center: [f64; 3],
    hide: [f64; 3],
    first_spoke: bool,
    reply_spoke: bool,
    started: bool,
    found: bool,
    runner: i32,
    tags: i32,
    last_tag: i64,
}

// Each session is stored once, keyed by the first owner's UUID.
static PLAYING: LazyLock<Mutex<HashMap<u128, Session>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));
static NEXT: LazyLock<Mutex<HashMap<u128, i64>>> = LazyLock::new(|| Mutex::new(HashMap::new()));
static HEART: OnceLock<ParticleKey> = OnceLock::new();

pub fn register(registrar: &mut dyn Registrar) {
    let _ = HEART.set(registrar.particle_key("minecraft:heart"));
}

pub fn clear() {
    PLAYING.lock().unwrap_or_else(|e| e.into_inner()).clear();
    NEXT.lock().unwrap_or_else(|e| e.into_inner()).clear();
}

fn session_key(owner: u128) -> Option<u128> {
    PLAYING
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .iter()
        .find_map(|(&key, s)| (s.a == owner || s.b == owner).then_some(key))
}

pub fn active(host: &mut dyn ServerHost, entity: EntityRef) -> bool {
    let Some(owner) = entity.buddy_owner(host) else {
        return false;
    };
    manager::pending(host, owner) || session_key(owner).is_some()
}

pub fn idle(host: &dyn Host, entity: EntityRef) -> bool {
    let Some(living) = host.living(entity) else {
        return false;
    };
    if living.alive(host) != Some(true)
        || living.is_sleeping(host) != Some(false)
        || entity.is_in_lava(host) != Some(false)
        || entity.is_on_fire(host) != Some(false)
    {
        return false;
    }
    let painting = companion_data(host, entity)
        .and_then(|data| match data.get(&"borya_colors:color_start".into()) {
            Some(Tag::Long(start)) => Some(*start),
            _ => None,
        })
        .unwrap_or(-1);
    // TODO(port mcfriend): current task rank, ordered sitting, fleeing and hurt time.
    painting < 0
}

fn distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    (0..3).map(|i| (a[i] - b[i]).powi(2)).sum()
}

pub(crate) fn speaking(host: &dyn Host, entity: EntityRef) -> bool {
    companion_data(host, entity)
        .and_then(|data| {
            let Tag::Compound(tracked) = data.get(&"tracked".into())? else {
                return None;
            };
            let Tag::Compound(says) = tracked.get(&"SAYS".into())? else {
                return None;
            };
            let Tag::String(text) = says.get(&"т".into())? else {
                return None;
            };
            Some(!text.0.is_empty())
        })
        .unwrap_or(false)
}

pub fn begin(host: &mut dyn ServerHost, a: EntityRef, b: EntityRef, requested: Game) -> bool {
    if a == b
        || a.level(host) != b.level(host)
        || !idle(host, a)
        || !idle(host, b)
        || active(host, a)
        || active(host, b)
        || speaking(host, a)
        || speaking(host, b)
    {
        return false;
    }
    let (Some(pa), Some(pb)) = (a.position(host), b.position(host)) else {
        return false;
    };
    if distance(pa, pb) > 100.0 {
        return false;
    }
    let (Some(oa), Some(ob)) = (a.buddy_owner(host), b.buddy_owner(host)) else {
        return false;
    };
    if oa == ob
        || host.player(oa).is_none()
        || host.player(ob).is_none()
        || host
            .living(a)
            .and_then(|living| living.has_line_of_sight(host, b))
            != Some(true)
    {
        return false;
    }
    let Some(start) = a.level(host).and_then(|level| level.game_time(host)) else {
        return false;
    };
    let center = std::array::from_fn(|i| (pa[i] + pb[i]) / 2.0);
    let session = Session {
        a: oa,
        b: ob,
        game: if a.buddy_friends(host).contains(&ob) {
            requested
        } else {
            Game::Meet
        },
        start,
        center,
        hide: find_spot(host, b, center, 4.0, 2.0),
        first_spoke: false,
        reply_spoke: false,
        started: false,
        found: false,
        runner: 0,
        tags: 0,
        last_tag: 0,
    };
    PLAYING
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .insert(oa, session);
    if let Some(mob) = host.mob(a) {
        let _ = mob.stop(host);
    }
    if let Some(mob) = host.mob(b) {
        let _ = mob.stop(host);
    }
    true
}

pub fn cancel(host: &mut dyn ServerHost, entity: EntityRef, now: i64) {
    let Some(owner) = entity.buddy_owner(host) else {
        return;
    };
    let Some(key) = session_key(owner) else {
        return;
    };
    let Some(session) = PLAYING
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .remove(&key)
    else {
        return;
    };
    for owner in [session.a, session.b] {
        if let Some(entity) = manager::current(host, owner) {
            let delay = entity
                .level(host)
                .and_then(|level| level.with_random(host, |r| r.next_int_bound(500).unwrap_or(0)))
                .unwrap_or(0);
            NEXT.lock()
                .unwrap_or_else(|e| e.into_inner())
                .insert(owner, now + 700 + i64::from(delay));
            if let Some(mob) = host.mob(entity) {
                let _ = mob.stop(host);
            }
            let _ = entity.buddy_animate(host, Action::None);
            // TODO(port mcfriend): clear Borya's custom sitting state.
        }
    }
}

fn move_to(host: &mut dyn ServerHost, entity: EntityRef, destination: [f64; 3]) {
    let (Some(level), Some(pos)) = (entity.level(host), entity.position(host)) else {
        return;
    };
    if distance(pos, destination) > 100.0
        || !manager::safe_spot(host, entity, destination.map(|x| x.floor() as i32))
    {
        return;
    }
    let from = [pos[0], pos[1] + 0.6, pos[2]];
    let to = [destination[0], destination[1] + 0.2, destination[2]];
    if level.line_of_sight(host, from, to) != Some(true) {
        return;
    }
    // TODO(port mcfriend): use Borya's sendTo once exposed by the base port.
    if let Some(mob) = host.mob(entity) {
        let _ = mob.move_to(host, destination, 1.0);
    }
}

fn find_spot(host: &dyn Host, entity: EntityRef, center: [f64; 3], x: f64, z: f64) -> [f64; 3] {
    let origin = [
        (center[0] + x).floor() as i32,
        center[1].floor() as i32,
        (center[2] + z).floor() as i32,
    ];
    for dy in [0, 1, -1] {
        let pos = [origin[0], origin[1] + dy, origin[2]];
        if manager::safe_spot(host, entity, pos) {
            return [pos[0] as f64 + 0.5, pos[1] as f64, pos[2] as f64 + 0.5];
        }
    }
    entity.position(host).unwrap_or(center)
}

fn step_session(
    host: &mut dyn ServerHost,
    session: &mut Session,
    a: EntityRef,
    b: EntityRef,
    now: i64,
) -> bool {
    let t = now - session.start;
    if let (Some(mob), Some(pos)) = (host.mob(a), b.position(host)) {
        let _ = mob.look_at(host, pos);
    }
    if let (Some(mob), Some(pos)) = (host.mob(b), a.position(host)) {
        let _ = mob.look_at(host, pos);
    }
    if !session.first_spoke {
        session.first_spoke = dialogue::say(
            host,
            a.id(),
            if session.game == Game::Meet {
                "meet"
            } else {
                "invite"
            },
            Some(b.id()),
            Action::Wave,
            None,
        );
    }
    if !session.first_spoke {
        return false;
    }
    if t >= 70 && !session.reply_spoke {
        session.reply_spoke = dialogue::say(
            host,
            b.id(),
            if session.game == Game::Meet {
                "meet_reply"
            } else {
                "accept"
            },
            Some(a.id()),
            Action::Bow,
            None,
        );
    }
    if session.game == Game::Meet && t >= 160 {
        let _ = a.add_buddy_friend(host, session.b);
        let _ = b.add_buddy_friend(host, session.a);
        let _ = dialogue::say(host, a.id(), "friends", Some(b.id()), Action::Joy, None);
        manager::save(host, a);
        manager::save(host, b);
        return true;
    }
    if session.game == Game::Meet || t < 120 {
        return false;
    }
    if !session.started {
        session.started = true;
        let (event, action) = match session.game {
            Game::Tag => ("tag_start", Action::Tag),
            Game::Hide => ("hide_start", Action::Seek),
            Game::Dance => ("dance_start", Action::Dance),
            Game::Meet => unreachable!(),
        };
        let _ = dialogue::say(host, a.id(), event, Some(b.id()), action, None);
        let _ = b.buddy_animate(host, action);
    }
    let play = t - 120;
    match session.game {
        Game::Dance => {
            if play % 150 == 0 {
                let _ = a.buddy_animate(host, Action::Dance);
                let _ = b.buddy_animate(host, Action::Dance);
            }
            if play % 15 == 0 {
                if let Some(key) = HEART.get() {
                    for entity in [a, b] {
                        if let (Some(level), Some(mut pos)) =
                            (entity.level(host), entity.position(host))
                        {
                            pos[1] += 2.0;
                            let _ = level.send_particles(
                                host,
                                &ParticleOptions::simple(*key),
                                None,
                                pos,
                                [0.1; 3],
                                0.0,
                                1,
                            );
                        }
                    }
                }
            }
        }
        Game::Tag => {
            let (runner, seeker) = if session.runner % 2 == 0 {
                (b, a)
            } else {
                (a, b)
            };
            if play % 25 == 0 {
                let angle = play as f64 / 25.0 * 0.9;
                let destination = find_spot(
                    host,
                    runner,
                    session.center,
                    angle.cos() * 4.0,
                    angle.sin() * 4.0,
                );
                move_to(host, runner, destination);
                if let Some(pos) = runner.position(host) {
                    move_to(host, seeker, pos);
                }
            }
            if play - session.last_tag > 55
                && runner
                    .position(host)
                    .zip(seeker.position(host))
                    .is_some_and(|(a, b)| distance(a, b) < 2.8)
            {
                session.runner += 1;
                session.tags += 1;
                session.last_tag = play;
                let _ = dialogue::say(
                    host,
                    seeker.id(),
                    "tag_caught",
                    Some(runner.id()),
                    Action::Joy,
                    None,
                );
                let _ = runner.buddy_animate(host, Action::Surprise);
            }
        }
        Game::Hide => {
            if play == 0 {
                move_to(host, b, session.hide);
            }
            if play >= 50 && !session.found {
                if play % 25 == 0 {
                    if let Some(pos) = b.position(host) {
                        move_to(host, a, pos);
                    }
                }
                if a.position(host)
                    .zip(b.position(host))
                    .is_some_and(|(a, b)| distance(a, b) < 4.0)
                    && host
                        .living(a)
                        .and_then(|living| living.has_line_of_sight(host, b))
                        == Some(true)
                {
                    session.found = true;
                    let _ =
                        dialogue::say(host, a.id(), "hide_found", Some(b.id()), Action::Joy, None);
                    let _ = b.buddy_animate(host, Action::Shy);
                }
            }
        }
        Game::Meet => {}
    }
    t >= 410
}

pub fn tick(host: &mut dyn ServerHost, tick: i64) {
    let keys: Vec<_> = PLAYING
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .keys()
        .copied()
        .collect();
    for key in keys {
        let Some(mut session) = PLAYING
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(&key)
            .cloned()
        else {
            continue;
        };
        let (a, b) = match (
            manager::current(host, session.a),
            manager::current(host, session.b),
        ) {
            (Some(a), Some(b)) => (a, b),
            (Some(entity), None) | (None, Some(entity)) => {
                cancel(host, entity, tick);
                continue;
            }
            (None, None) => {
                PLAYING
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .remove(&key);
                continue;
            }
        };
        let (Some(pa), Some(pb)) = (host.player(session.a), host.player(session.b)) else {
            cancel(host, a, tick);
            continue;
        };
        let Some(now) = a.level(host).and_then(|level| level.game_time(host)) else {
            continue;
        };
        let far = pa
            .entity()
            .position(host)
            .zip(a.position(host))
            .is_none_or(|(p, e)| distance(p, e) > 1024.0)
            || pb
                .entity()
                .position(host)
                .zip(b.position(host))
                .is_none_or(|(p, e)| distance(p, e) > 1024.0);
        if !idle(host, a)
            || !idle(host, b)
            || a.level(host) != b.level(host)
            || pa.entity().level(host) != a.level(host)
            || pb.entity().level(host) != b.level(host)
            || far
            || now - session.start > 440
        {
            cancel(host, a, tick);
            continue;
        }
        if step_session(host, &mut session, a, b, now) {
            let game = session.game != Game::Meet;
            cancel(host, a, tick);
            if game {
                let _ = dialogue::say(host, a.id(), "game_end", Some(b.id()), Action::Bow, None);
                let _ = b.buddy_animate(host, Action::Laugh);
            } else {
                let _ = a.buddy_animate(host, Action::Joy);
                let _ = b.buddy_animate(host, Action::Nod);
            }
        } else {
            PLAYING
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .insert(key, session);
        }
    }
    if tick % 40 != 0 {
        return;
    }
    let all = manager::live(host);
    for (index, &a) in all.iter().enumerate() {
        let Some(owner) = a.buddy_owner(host) else {
            continue;
        };
        if active(host, a)
            || NEXT
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .get(&owner)
                .is_some_and(|&t| tick < t)
        {
            continue;
        }
        for &b in &all[index + 1..] {
            let Some(other) = b.buddy_owner(host) else {
                continue;
            };
            if NEXT
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .get(&other)
                .is_some_and(|&t| tick < t)
            {
                continue;
            }
            let Some(choice) = a
                .level(host)
                .and_then(|level| level.with_random(host, |r| r.next_int_bound(3).ok()))
                .flatten()
            else {
                continue;
            };
            let game = match choice {
                0 => Game::Tag,
                1 => Game::Hide,
                _ => Game::Dance,
            };
            if begin(host, a, b, game) {
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::distance;

    #[test]
    fn distances_are_squared_in_all_three_dimensions() {
        assert_eq!(distance([1.0, 2.0, 3.0], [4.0, 6.0, 3.0]), 25.0);
    }
}
