//! Dialogue selection and publication to mcfriend's tracked bubble.
use super::{
    action::Action,
    companion::{CompanionExt, companion_data, set_companion_data},
    dialogue_assets,
};
use horizon_core_api::fabric::{FabricLoader, ServerLifecycleEvents, ServerTickEvents};
use mod_api::{Compound, Host, PlayerRef, RandomSource, ServerHost, Tag};
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

const FALLBACK: &str = "en_us";
static LINES: LazyLock<Mutex<dialogue_assets::Languages>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));
static LAST: LazyLock<Mutex<HashMap<u128, String>>> = LazyLock::new(|| Mutex::new(HashMap::new()));
static SPEAKING: LazyLock<Mutex<HashMap<u128, Speaking>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));
static DYE_LAST: LazyLock<Mutex<HashMap<u128, i32>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

struct Speaking {
    entity: u32,
    until: i64,
    number: i32,
}

pub fn register() {
    ServerLifecycleEvents::SERVER_STARTED.register(|host| load(host));
    ServerLifecycleEvents::SERVER_STOPPED.register(|_| {
        LAST.lock().unwrap_or_else(|e| e.into_inner()).clear();
        SPEAKING.lock().unwrap_or_else(|e| e.into_inner()).clear();
        DYE_LAST.lock().unwrap_or_else(|e| e.into_inner()).clear();
    });
    ServerTickEvents::END_SERVER_TICK.register(tick);
}

pub fn load(host: &dyn Host) {
    let path = FabricLoader::get_instance().get_config_dir(host);
    match dialogue_assets::load(&path) {
        Ok(lines) => {
            *LINES.lock().unwrap_or_else(|e| e.into_inner()) = lines;
            LAST.lock().unwrap_or_else(|e| e.into_inner()).clear();
        }
        Err(error) => eprintln!("borya_colors: cannot load dialogue: {error}"),
    }
}

pub fn entries(locale: &str, event: &str) -> Vec<String> {
    let lines = LINES.lock().unwrap_or_else(|e| e.into_inner());
    lines
        .get(locale)
        .and_then(|m| m.get(event))
        .or_else(|| lines.get(FALLBACK).and_then(|m| m.get(event)))
        .cloned()
        .unwrap_or_default()
}

pub fn count() -> usize {
    LINES
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get(FALLBACK)
        .map(|map| map.values().map(Vec::len).sum())
        .unwrap_or(0)
}

fn locale(_host: &dyn Host, _player: Option<PlayerRef>) -> &'static str {
    // TODO(Fork): expose the server player's client language in PlayerRef.
    FALLBACK
}

fn friend_word(locale: &str) -> &'static str {
    if locale == "ru_ru" || locale == "uk_ua" {
        "друг"
    } else {
        "friend"
    }
}

fn color_name(data: &Compound) -> &'static str {
    const COLORS: [&str; 16] = [
        "white",
        "orange",
        "magenta",
        "light blue",
        "yellow",
        "lime",
        "pink",
        "gray",
        "light gray",
        "cyan",
        "purple",
        "blue",
        "brown",
        "green",
        "red",
        "black",
    ];
    match data.get(&"borya_colors:color".into()) {
        Some(Tag::Int(value)) if *value >= 0 => {
            COLORS.get(*value as usize).copied().unwrap_or("black")
        }
        _ => "black",
    }
}

fn bubble(data: &Compound) -> Option<&Compound> {
    let Tag::Compound(tracked) = data.get(&"tracked".into())? else {
        return None;
    };
    let Tag::Compound(says) = tracked.get(&"SAYS".into())? else {
        return None;
    };
    Some(says)
}

fn put_bubble(data: &mut Compound, text: &str, number: i32) {
    let tracked = data
        .entry("tracked".into())
        .or_insert_with(|| Tag::Compound(Compound::new()));
    let Tag::Compound(tracked) = tracked else {
        return;
    };
    let mut says = Compound::new();
    says.insert("т".into(), Tag::String(text.into()));
    says.insert("как".into(), Tag::String("спокойно".into()));
    says.insert("н".into(), Tag::Int(number));
    tracked.insert("SAYS".into(), Tag::Compound(says));
}

/// Speak one selected phrase; false means the request could not be published.
pub fn say(
    host: &mut dyn ServerHost,
    entity_id: u32,
    event: &str,
    friend: Option<u32>,
    action: Action,
    visitor: Option<u128>,
) -> bool {
    say_impl(host, entity_id, event, friend, action, visitor, None)
}

fn say_impl(
    host: &mut dyn ServerHost,
    entity_id: u32,
    event: &str,
    friend: Option<u32>,
    action: Action,
    visitor: Option<u128>,
    forced: Option<String>,
) -> bool {
    let Some(entity) = host.entity(entity_id) else {
        return false;
    };
    let Some(uuid) = entity.known_uuid(host) else {
        return false;
    };
    let Some(level) = entity.level(host) else {
        return false;
    };
    let Some(now) = level.game_time(host) else {
        return false;
    };
    let Some(mut data) = companion_data(host, entity) else {
        return false;
    };
    let owner = entity.buddy_owner(host).and_then(|uuid| host.player(uuid));
    let language = locale(host, owner);
    let choices = if forced.is_some() {
        Vec::new()
    } else {
        entries(language, event)
    };
    if forced.is_none() && choices.is_empty() {
        return false;
    }
    if event != "named"
        && bubble(&data)
            .and_then(|b| b.get(&"т".into()))
            .is_some_and(|tag| matches!(tag, Tag::String(text) if !text.0.is_empty()))
    {
        return false;
    }
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    let forced_phrase = forced.is_some();
    let template = if let Some(text) = forced {
        text
    } else {
        let Some(Ok(index)) =
            level.with_random(host, |random| random.next_int_bound(choices.len() as i32))
        else {
            return false;
        };
        let mut index = index as usize;
        if choices.len() > 1 && last.get(&uuid) == choices.get(index) {
            index = (index + 1) % choices.len();
        }
        choices[index].clone()
    };
    let fallback = friend_word(language);
    let friend = friend.and_then(|id| host.entity(id));
    let visitor = visitor.and_then(|id| host.player(id));
    let text = template
        .replace("{name}", &entity.name(host).unwrap_or_default())
        .replace(
            "{friend}",
            &friend
                .and_then(|e| e.name(host))
                .unwrap_or_else(|| fallback.into()),
        )
        .replace(
            "{player}",
            &owner
                .and_then(|p| p.name(host))
                .unwrap_or_else(|| fallback.into()),
        )
        .replace(
            "{visitor}",
            &visitor
                .and_then(|p| p.name(host))
                .unwrap_or_else(|| fallback.into()),
        )
        .replace("{color}", color_name(&data));
    let number = match bubble(&data).and_then(|b| b.get(&"н".into())) {
        Some(Tag::Int(value)) => value.wrapping_add(1),
        _ => 1,
    };
    put_bubble(&mut data, &text, number);
    if !set_companion_data(host, entity, data) {
        return false;
    }
    if !forced_phrase {
        last.insert(uuid, template);
    }
    drop(last);
    let duration = (10 + (text.encode_utf16().count() as f32 * 3.2).round() as i64).clamp(24, 240);
    SPEAKING.lock().unwrap_or_else(|e| e.into_inner()).insert(
        uuid,
        Speaking {
            entity: entity_id,
            until: now + duration,
            number,
        },
    );
    if !forced_phrase {
        let _ = entity.buddy_animate(host, action);
    }
    let look = visitor
        .map(|p| p.entity())
        .or(friend)
        .or(owner.map(|p| p.entity()));
    if let (Some(mob), Some(pos)) = (host.mob(entity), look.and_then(|e| e.position(host))) {
        let _ = mob.look_at(host, pos);
    }
    // TODO(port mcfriend): Bubble's queue, face/eyes and client HUD are not yet public.
    true
}

/// Select one of eight general or two colour-specific dye remarks.
pub fn dye_remark(host: &mut dyn ServerHost, entity_id: u32, color: i32) -> bool {
    let Some(entity) = host.entity(entity_id) else {
        return false;
    };
    let Some(uuid) = entity.known_uuid(host) else {
        return false;
    };
    let Some(level) = entity.level(host) else {
        return false;
    };
    let owner = entity
        .buddy_owner(host)
        .and_then(|owner| host.player(owner));
    let language = locale(host, owner);
    let previous = DYE_LAST
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get(&uuid)
        .copied()
        .unwrap_or(-1);
    let Some(Some(index)) = level.with_random(host, |random| {
        loop {
            let index = random.next_int_bound(10).ok()?;
            if previous < 0 || (index != previous && !(index >= 8 && previous >= 8)) {
                break Some(index);
            }
        }
    }) else {
        return false;
    };
    let choices = entries(
        language,
        if index < 8 {
            "dye_general"
        } else {
            "dye_color"
        },
    );
    let Some(text) = choices
        .get(if index < 8 {
            index as usize
        } else {
            color as usize
        })
        .cloned()
    else {
        return false;
    };
    if !say_impl(
        host,
        entity_id,
        "borya_colors/dye",
        None,
        Action::None,
        None,
        Some(text),
    ) {
        return false;
    }
    DYE_LAST
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .insert(uuid, index);
    true
}

fn tick(host: &mut dyn ServerHost) {
    SPEAKING
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .retain(|uuid, state| {
            let Some(entity) = host.entity(state.entity) else {
                return false;
            };
            if entity.known_uuid(host) != Some(*uuid) {
                return false;
            }
            let Some(now) = entity.level(host).and_then(|level| level.game_time(host)) else {
                return true;
            };
            if now < state.until {
                return true;
            }
            if let Some(mut data) = companion_data(host, entity) {
                if bubble(&data).and_then(|b| b.get(&"н".into())) == Some(&Tag::Int(state.number))
                {
                    put_bubble(&mut data, "", state.number);
                    let _ = set_companion_data(host, entity, data);
                }
            }
            false
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_bubble_and_reads_dye() {
        let mut data = Compound::new();
        data.insert("borya_colors:color".into(), Tag::Int(3));
        put_bubble(&mut data, "Привет", 42);
        assert_eq!(bubble(&data).unwrap().get(&"н".into()), Some(&Tag::Int(42)));
        assert_eq!(color_name(&data), "light blue");
    }
}
