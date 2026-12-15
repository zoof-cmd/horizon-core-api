//! Dye interaction and animation state for the marked mcfriend cat.
use horizon_core_api::attachments::{
    self, AttachmentCodec, AttachmentError, AttachmentType, Audience, Holder,
};
use horizon_core_api::fabric::{
    ServerEntityEvents, ServerLifecycleEvents, ServerTickEvents, UseEntityCallback,
};
use mod_api::{
    AttachmentHolder, Compound, EntityInteractEvent, EntityReach, EntityRef, Hand, Host, HostSide,
    InteractionResult, ItemStack, PlayerRef, Registrar, ServerHost, Tag,
};
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

const COLOR: &str = "borya_colors:color";
const START: &str = "borya_colors:color_start";
const PENDING: &str = "borya_colors:pending_color";
const REVEAL_TICK: i64 = 24;
const REMARK_TICK: i64 = 38;
const DURATION: i64 = 52;

fn empty() -> Compound {
    Compound::new()
}
fn copy(value: &Compound) -> Result<Compound, AttachmentError> {
    Ok(value.clone())
}
static BORYA: AttachmentType<Compound> = attachments::saved(
    "mcfriend",
    "borya",
    empty,
    AttachmentCodec {
        encode: copy,
        decode: copy,
    },
    false,
    Audience::TrackingClients,
);

#[derive(Clone, Copy)]
struct Painting {
    uuid: u128,
    start: i64,
    color: i32,
    revealed: bool,
    remarked: bool,
}
static PAINTING: LazyLock<Mutex<HashMap<u32, Painting>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

fn data(host: &dyn Host, entity: EntityRef) -> Option<Compound> {
    host.attachment_query(BORYA.namespace, BORYA.name)
        .query(&BORYA)
        .ok()?
        .get(AttachmentHolder::Entity(entity))
        .ok()?
}

fn owner(data: &Compound) -> Option<u128> {
    let Tag::LongArray(parts) = data.get(&"owner".into())? else {
        return None;
    };
    let [high, low] = parts.as_slice() else {
        return None;
    };
    Some(((*high as u64 as u128) << 64) | (*low as u64 as u128))
}

fn color(data: &Compound) -> i32 {
    match data.get(&COLOR.into()) {
        Some(Tag::Int(value)) if (0..16).contains(value) => *value,
        _ => -1,
    }
}

fn dye(id: &str) -> Option<i32> {
    const NAMES: [&str; 16] = [
        "white",
        "orange",
        "magenta",
        "light_blue",
        "yellow",
        "lime",
        "pink",
        "gray",
        "light_gray",
        "cyan",
        "purple",
        "blue",
        "brown",
        "green",
        "red",
        "black",
    ];
    let name = id.strip_prefix("minecraft:")?.strip_suffix("_dye")?;
    NAMES
        .iter()
        .position(|candidate| *candidate == name)
        .map(|value| value as i32)
}

/// TODO(Fork): crates/horizon-mod-vocab/src/hooks/entity_interact.rs::entity_interact
/// — добавить player (UUID/entity id). Equal stacks and reach can still be ambiguous.
fn actor(
    host: &dyn ServerHost,
    target: EntityRef,
    hand: Hand,
    stack: Option<&ItemStack>,
) -> Option<PlayerRef> {
    let mut candidates = host
        .players()
        .server_players()
        .into_iter()
        .filter(|player| {
            player.entity().level(host) == target.level(host)
                && player.within_entity_reach(host, target, EntityReach::Interact) == Some(true)
                && host
                    .living(player.entity())
                    .is_some_and(|living| living.hand_item(host, hand).as_ref() == stack)
        });
    let first = candidates.next();
    if first.is_none() || candidates.next().is_some() {
        eprintln!("borya_colors: entity interaction actor unavailable or ambiguous");
        None
    } else {
        first
    }
}

pub fn register(_: &mut dyn Registrar) {
    UseEntityCallback::EVENT.register(interact);
    ServerTickEvents::END_SERVER_TICK.register(tick);
    ServerEntityEvents::ENTITY_LOAD.register(|host, _, id, _| {
        let Some(entity) = host.entity(id) else {
            return;
        };
        let Some(mut tag) = data(host, entity) else {
            return;
        };
        let started = matches!(tag.get(&START.into()), Some(Tag::Long(start)) if *start >= 0);
        if let Some(Tag::Int(pending)) = tag.remove(&PENDING.into()) {
            if (0..16).contains(&pending) {
                tag.insert(COLOR.into(), Tag::Int(pending));
            }
        }
        if started {
            tag.insert(START.into(), Tag::Long(-1));
            let _ = BORYA.set(host, Holder::Entity(id), tag);
        }
    });
    ServerLifecycleEvents::SERVER_STOPPED.register(|_| {
        PAINTING.lock().unwrap_or_else(|e| e.into_inner()).clear();
    });
}

fn interact(side: &mut HostSide, event: &mut EntityInteractEvent<'_>) -> Option<InteractionResult> {
    let HostSide::Server(host) = side else {
        return None;
    };
    let host = &mut **host;
    let target = host.entity(u32::try_from(event.entity).ok()?)?;
    let mut tag = data(host, target)?;
    let player = actor(host, target, event.hand, event.stack)?;

    if let Some(owner) = owner(&tag) {
        if owner != player.uuid() {
            let message = mod_api::Text::translate(
                "borya_colors.interaction.other_owner",
                vec![mod_api::Text::literal(
                    target.name(host).unwrap_or_default(),
                )],
            );
            let _ = horizon_core_api::server_ui::send_action_bar(host, player, message);
            return Some(InteractionResult::Fail);
        }
        if crate::companions::manager::pending(host, player.uuid()) {
            return Some(InteractionResult::Fail);
        }
        if let Some(stack) = event.stack {
            if stack.item().id(host) == "minecraft:name_tag" {
                if let Some(name) = stack
                    .display_name(host)
                    .and_then(|text| host.text_string(&text).ok())
                {
                    let creative = player.is_creative(host)?;
                    if crate::companions::manager::rename(host, player, &name) && !creative {
                        if let Some(living) = host.living(player.entity()) {
                            if living
                                .set_hand_item(host, event.hand, stack.clone().shrink(1))
                                .ok()
                                != Some(true)
                            {
                                eprintln!("borya_colors: failed to consume name tag");
                            }
                        }
                    }
                    return Some(InteractionResult::Success);
                }
            }
        }
    }

    let stack = event.stack?;
    let color = dye(&stack.item().id(host))?;
    let creative = player.is_creative(host)?;
    if player.is_spectator(host) != Some(false)
        || host.living(target).and_then(|living| living.alive(host)) != Some(true)
    {
        return Some(InteractionResult::Fail);
    }
    let level = target.level(host)?;
    let now = level.game_time(host)?;
    let uuid = target.known_uuid(host)?;
    let mut painting = PAINTING.lock().unwrap_or_else(|e| e.into_inner());
    if painting.contains_key(&target.id()) || color == self::color(&tag) {
        return Some(InteractionResult::Consume);
    }
    let old_tag = tag.clone();
    tag.insert(START.into(), Tag::Long(now));
    tag.insert(PENDING.into(), Tag::Int(color));
    if BORYA.set(host, Holder::Entity(target.id()), tag).is_err() {
        return None;
    }
    if !creative {
        let living = host.living(player.entity())?;
        let remaining = stack.clone().shrink(1);
        if living.set_hand_item(host, event.hand, remaining).ok() != Some(true) {
            let _ = BORYA.set(host, Holder::Entity(target.id()), old_tag);
            // TODO(Library): atomic attachment + hand-stack transaction.
            eprintln!("borya_colors: failed to consume dye after starting animation");
            return None;
        }
    }
    painting.insert(
        target.id(),
        Painting {
            uuid,
            start: now,
            color,
            revealed: false,
            remarked: false,
        },
    );
    // TODO(port): map and play the original dye-start sound.
    Some(InteractionResult::Consume)
}

fn tick(host: &mut dyn ServerHost) {
    let mut painting = PAINTING.lock().unwrap_or_else(|e| e.into_inner());
    painting.retain(|&id, state| {
        let Some(entity) = host.entity(id) else {
            return false;
        };
        if entity.known_uuid(host) != Some(state.uuid) {
            return false;
        }
        let Some(now) = entity.level(host).and_then(|level| level.game_time(host)) else {
            return true;
        };
        let elapsed = now - state.start;
        if elapsed >= REVEAL_TICK && !state.revealed {
            if let Some(mut tag) = data(host, entity) {
                tag.insert(COLOR.into(), Tag::Int(state.color));
                tag.remove(&PENDING.into());
                if BORYA.set(host, Holder::Entity(id), tag).is_ok() {
                    state.revealed = true;
                    eprintln!("borya_colors: dye_revealed entity={id} color={}", state.color);
                    // TODO(port): original reveal sound.
                }
            }
        }
        if elapsed >= REMARK_TICK && !state.remarked {
            state.remarked = crate::companions::dialogue::dye_remark(host, id, state.color);
        }
        if elapsed >= DURATION {
            if let Some(mut tag) = data(host, entity) {
                tag.insert(START.into(), Tag::Long(-1));
                let _ = BORYA.set(host, Holder::Entity(id), tag);
            }
            false
        } else {
            true
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vanilla_dye_ids_and_invalid_ids() {
        assert_eq!(dye("minecraft:white_dye"), Some(0));
        assert_eq!(dye("minecraft:light_blue_dye"), Some(3));
        assert_eq!(dye("minecraft:black_dye"), Some(15));
        assert_eq!(dye("example:black_dye"), None);
    }
}
