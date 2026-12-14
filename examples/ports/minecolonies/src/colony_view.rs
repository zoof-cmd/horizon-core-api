//! Minimal client view; this is explicitly not a complete Java ColonyView payload.
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use mod_api::{LevelRef, PayloadCodec, PayloadId, Registrar, ServerHost, Tag, ToClient};
use minecolonies_colony::permissions::Action;

/// The Java header and first general fields needed by an eventual town hall view.
#[derive(Clone, Debug, PayloadCodec)]
pub struct ColonyView {
    pub colony_id: i32,
    pub is_new_subscription: bool,
    pub dimension: String,
    pub name: String,
    pub view_dimension: String,
    pub center: i64,
    pub max_citizens: i32,
    pub potential_max_citizens: i32,
}

static SEND: OnceLock<ToClient<ColonyView>> = OnceLock::new();
static VIEWS: OnceLock<Mutex<HashMap<(String, i32), ColonyView>>> = OnceLock::new();

/// Latest view received in this client world, if any.
pub fn colony_view(dimension: &str, colony_id: i32) -> Option<ColonyView> {
    VIEWS.get()?.lock().ok()?.get(&(dimension.to_owned(), colony_id)).cloned()
}

pub(crate) fn clear() {
    if let Some(cache) = VIEWS.get() {
        if let Ok(mut cache) = cache.lock() { cache.clear(); }
    }
}

pub(crate) fn register(r: &mut dyn Registrar) {
    let mut payloads = r.payload_handlers();
    let mut reg = payloads.registrar("1").optional();
    let token = reg.play_to_client_typed::<ColonyView>(
        PayloadId("minecolonies:colony_view_minimal".into()),
        |view, _| {
            if view.dimension != view.view_dimension { return Err("colony view dimension mismatch".into()); }
            if view.dimension.len() > 256 || view.name.len() > 1024 || view.colony_id <= 0 {
                return Err("invalid colony view".into());
            }
            let mut cache = VIEWS.get_or_init(|| Mutex::new(HashMap::new())).lock()
                .map_err(|e| format!("{e}"))?;
            if cache.len() >= 1024 && !cache.contains_key(&(view.dimension.clone(), view.colony_id)) {
                return Ok(());
            }
            cache.insert((view.dimension.clone(), view.colony_id), view);
            Ok(())
        });
    let _ = SEND.set(token);
}

fn make_view(colony: &mod_api::Compound, dimension: &str) -> Option<(ColonyView, [i32; 3])> {
    let (Some(Tag::Int(id)), Some(Tag::String(name)), Some(Tag::Compound(pos))) =
        (colony.get(&"id".into()), colony.get(&"name".into()), colony.get(&"center".into())) else { return None };
    let (Some(Tag::Int(x)), Some(Tag::Int(y)), Some(Tag::Int(z))) =
        (pos.get(&"x".into()), pos.get(&"y".into()), pos.get(&"z".into())) else { return None };
    let packed = (((i64::from(*x)) & 0x3ff_ffff) << 38)
        | (((i64::from(*z)) & 0x3ff_ffff) << 12) | (i64::from(*y) & 0xfff);
    Some((ColonyView {
        colony_id: *id, is_new_subscription: true, dimension: dimension.into(),
        name: name.to_string_lossy(), view_dimension: dimension.into(), center: packed,
        // Java's `getMaxCitizens` is at least one; the full building manager is not yet wired.
        max_citizens: 1, potential_max_citizens: 1,
    }, [*x, *y, *z]))
}

/// A conservative interim subscription: nearby players with hut access.
pub(crate) fn tick(host: &mut dyn ServerHost, level: LevelRef) {
    let Some(token) = SEND.get() else { return };
    if level.dimension().id(host).as_deref() != Some(host.dimension()) { return; }
    if !level.game_time(host).is_some_and(|time| time % 100 == 0) { return; }
    let Some(players) = level.online_players(host) else { return };
    let Ok(manager) = crate::colony_manager::read_level(host) else { return };
    let dimension = host.dimension().to_owned();
    for colony in &manager.colonies {
        let Some((view, center)) = make_view(colony, &dimension) else { continue };
        let Ok(permissions) = crate::permissions::read(colony) else { continue };
        for &player in &players {
            let near = player.entity().position(host).is_some_and(|pos| {
                pos.into_iter().zip(center).map(|(a, b)| {
                    let d = a - f64::from(b); d * d
                }).sum::<f64>() <= 128.0 * 128.0
            });
            if near && crate::permissions::allowed(&permissions, player.uuid(), Action::AccessHuts, false) {
                let _ = token.send(host, player, &view);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn view_starts_with_java_colony_view_header() {
        let view = ColonyView { colony_id: 3, is_new_subscription: true, dimension: "a:b".into(),
            name: "N".into(), view_dimension: "a:b".into(), center: 0,
            max_citizens: 1, potential_max_citizens: 1 };
        let bytes = mod_api::encode_payload(&view, 256).unwrap();
        assert_eq!(&bytes[..9], &[0, 0, 0, 3, 1, 3, b'a', b':', b'b']);
    }
}
