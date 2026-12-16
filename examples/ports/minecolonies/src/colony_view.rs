//! Minimal client view; this is explicitly not a complete Java ColonyView payload.
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use mod_api::{LevelRef, PayloadCodec, PayloadId, Registrar, ServerHost, Tag, ToClient, VarInt};
use minecolonies_colony::permissions::Action;

fn empty_lists(keys: &[&str], reputation: bool) -> Vec<u8> {
    // Java 1.20.1 FriendlyByteBuf.writeNbt writes a named root compound.
    let mut out = vec![10, 0, 0];
    for key in keys {
        out.push(9);
        out.extend_from_slice(&(key.len() as u16).to_be_bytes());
        out.extend_from_slice(key.as_bytes());
        out.extend_from_slice(&[0, 0, 0, 0, 0]);
    }
    if reputation {
        out.push(6);
        out.extend_from_slice(&(15_u16).to_be_bytes());
        out.extend_from_slice(b"questreputation");
        out.extend_from_slice(&0_f64.to_be_bytes());
    }
    out.push(0);
    out
}

macro_rules! empty_nbt {
    ($name:ident, $schema:literal, [$($key:literal),*], $reputation:literal) => {
        #[derive(Clone, Debug)]
        pub struct $name;
        impl PayloadCodec for $name {
            fn encode(&self, out: &mut mod_api::PayloadWriter) {
                out.raw(&empty_lists(&[$($key),*], $reputation));
            }
            fn decode(input: &mut mod_api::PayloadReader<'_>) -> Result<Self, mod_api::PayloadDecodeError> {
                for byte in empty_lists(&[$($key),*], $reputation) {
                    if input.u8()? != byte { return Err(mod_api::PayloadDecodeError::InvalidValue); }
                }
                Ok(Self)
            }
            fn schema(_: &mut Vec<std::any::TypeId>) -> u64 {
                mod_api::payload_schema_leaf($schema)
            }
        }
    };
}
empty_nbt!(BannerNbt, "minecolonies:empty_banner_nbt/1", ["Patterns"], false);
empty_nbt!(GravesNbt, "minecolonies:empty_graves_nbt/1", ["graves"], false);
empty_nbt!(QuestNbt, "minecolonies:empty_quest_nbt/1",
    ["availquests", "inprogquests", "finishedquests", "unlockedquests"], true);
empty_nbt!(TravelNbt, "minecolonies:empty_travel_nbt/1", ["travelerData"], false);

#[derive(Clone, Debug, PayloadCodec)]
pub struct DefaultSetting {
    pub id: String,
    pub factory: i16,
    pub value: bool,
    pub default: bool,
}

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
    /// Java writes fixed-width counts, not VarInt list lengths.
    pub free_blocks_count: i32,
    pub free_positions_count: i32,
    pub happiness: f64,
    pub waypoints_count: i32,
    pub last_contact_hours: i32,
    pub texture_style: String,
    pub name_style: String,
    pub name_file_count: i32,
    pub has_request_manager: bool,
    pub raid_spawn_points_count: i32,
    pub team_color: i32,
    pub banner: BannerNbt,
    pub mercenary_use_time: i64,
    pub structure_pack: String,
    pub is_raided: bool,
    pub spies_enabled: bool,
    pub ticketed_chunks_count: i32,
    pub graves: GravesNbt,
    pub statistics_full_sync: bool,
    pub statistics_count: VarInt,
    pub quests_have_data: bool,
    pub quests: QuestNbt,
    pub day: i32,
    pub travelling: TravelNbt,
    pub direct_connections: i32,
    pub indirect_connections: i32,
    pub connection_events: i32,
    pub settings_count: i32,
    pub move_in: DefaultSetting,
    pub enter_leave: DefaultSetting,
    pub auto_housing: DefaultSetting,
    pub auto_hiring: DefaultSetting,
    pub tape: DefaultSetting,
}

static SEND: OnceLock<ToClient<ColonyView>> = OnceLock::new();
static VIEWS: OnceLock<Mutex<HashMap<(String, i32), ColonyView>>> = OnceLock::new();
static SEND_PERMISSIONS: OnceLock<ToClient<PermissionsView>> = OnceLock::new();
static PERMISSIONS: OnceLock<Mutex<HashMap<(String, i32), PermissionsView>>> = OnceLock::new();

#[derive(Clone, Debug, PayloadCodec)]
pub struct RankView {
    pub id: VarInt,
    pub permissions: i64,
    pub name: String,
    pub initial: bool,
    pub colony_manager: bool,
    pub hostile: bool,
}

#[derive(Clone, Debug, PayloadCodec)]
pub struct PlayerView {
    pub uuid_least: i64,
    pub uuid_most: i64,
    pub name: String,
    pub rank: VarInt,
}

/// `PermissionsMessage.View` header followed by `serializeViewNetworkData`.
#[derive(Clone, Debug, PayloadCodec)]
pub struct PermissionsView {
    pub colony_id: i32,
    pub dimension: String,
    pub ranks: Vec<RankView>,
    pub viewer_rank: VarInt,
    pub players: Vec<PlayerView>,
}

pub fn permissions_view(dimension: &str, colony_id: i32) -> Option<PermissionsView> {
    PERMISSIONS.get()?.lock().ok()?.get(&(dimension.to_owned(), colony_id)).cloned()
}

/// Latest view received in this client world, if any.
pub fn colony_view(dimension: &str, colony_id: i32) -> Option<ColonyView> {
    VIEWS.get()?.lock().ok()?.get(&(dimension.to_owned(), colony_id)).cloned()
}

pub(crate) fn clear() {
    crate::citizen::view::clear();
    if let Some(cache) = VIEWS.get() {
        if let Ok(mut cache) = cache.lock() { cache.clear(); }
    }
    if let Some(cache) = PERMISSIONS.get() {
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
            if view.dimension.len() > 256 || view.name.len() > 1024 || view.colony_id <= 0
                || view.free_blocks_count != 0 || view.free_positions_count != 0
                || view.waypoints_count != 0 || view.name_file_count != 0
                || view.has_request_manager || view.raid_spawn_points_count != 0
                || view.ticketed_chunks_count != 0 || view.statistics_count.0 != 0
                || !view.quests_have_data || view.direct_connections != 0
                || view.indirect_connections != 0 || view.connection_events != 0
                || view.settings_count != 5 {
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
    let token = reg.play_to_client_typed::<PermissionsView>(
        PayloadId("minecolonies:permissions_view".into()),
        |view, _| {
            if view.dimension.len() > 256 || view.colony_id <= 0
                || view.ranks.len() > 256 || view.players.len() > 4096 {
                return Err("invalid permissions view".into());
            }
            let mut cache = PERMISSIONS.get_or_init(|| Mutex::new(HashMap::new())).lock()
                .map_err(|e| format!("{e}"))?;
            let key = (view.dimension.clone(), view.colony_id);
            if cache.len() < 1024 || cache.contains_key(&key) { cache.insert(key, view); }
            Ok(())
        });
    let _ = SEND_PERMISSIONS.set(token);
}

fn setting(name: &str) -> DefaultSetting {
    DefaultSetting { id: format!("minecolonies:{name}"), factory: 43, value: true, default: true }
}

fn permissions_view_for(id: i32, dimension: &str, permissions: &minecolonies_colony::permissions::Permissions,
    viewer: u128) -> Option<PermissionsView> {
    let ranks = permissions.ranks.iter().map(|r| RankView {
        id: VarInt(r.id), permissions: r.permissions as i64, name: r.name.clone(),
        initial: r.initial, colony_manager: r.colony_manager, hostile: r.hostile,
    }).collect();
    let players = permissions.players.values().map(|p| {
        let hex = p.id.replace('-', "");
        let uuid = u128::from_str_radix(&hex, 16).ok()?;
        Some(PlayerView { uuid_least: uuid as u64 as i64, uuid_most: (uuid >> 64) as u64 as i64,
            name: p.name.clone(), rank: VarInt(p.rank) })
    }).collect::<Option<Vec<_>>>()?;
    Some(PermissionsView { colony_id: id, dimension: dimension.into(), ranks,
        viewer_rank: VarInt(permissions.rank_of(&crate::colony_manager::uuid_string(viewer))), players })
}

fn make_view(colony: &mod_api::Compound, dimension: &str) -> Option<(ColonyView, [i32; 3])> {
    let (Some(Tag::Int(id)), Some(Tag::String(name)), Some(Tag::Compound(pos))) =
        (colony.get(&"id".into()), colony.get(&"name".into()), colony.get(&"center".into())) else { return None };
    let (Some(Tag::Int(x)), Some(Tag::Int(y)), Some(Tag::Int(z))) =
        (pos.get(&"x".into()), pos.get(&"y".into()), pos.get(&"z".into())) else { return None };
    let packed = (((i64::from(*x)) & 0x3ff_ffff) << 38)
        | (((i64::from(*z)) & 0x3ff_ffff) << 12) | (i64::from(*y) & 0xfff);
    let capacity = crate::citizen::capacity::for_colony(colony);
    Some((ColonyView {
        colony_id: *id, is_new_subscription: true, dimension: dimension.into(),
        name: name.to_string_lossy(), view_dimension: dimension.into(), center: packed,
        max_citizens: capacity.map_or(1, |value| value.current),
        potential_max_citizens: capacity.map_or(1, |value| value.potential),
        // TODO(Port): groups 2/5: these managers are not connected yet.
        free_blocks_count: 0, free_positions_count: 0,
        happiness: crate::citizen::happiness_runtime::overall(colony).unwrap_or(5.5),
        waypoints_count: 0, last_contact_hours: 0, texture_style: "default".into(),
        name_style: "default".into(), name_file_count: 0,
        // TODO(Port): group 5 request manager and group 7 raid state.
        has_request_manager: false, raid_spawn_points_count: 0,
        team_color: 15, // ChatFormatting.WHITE ordinal.
        // Empty-colony defaults; real managers are tracked in group2-java-coverage.md.
        banner: BannerNbt, mercenary_use_time: 0,
        structure_pack: match colony.get(&"pack".into()) {
            Some(Tag::String(s)) => s.to_string_lossy(), _ => "Colonial".into(),
        },
        is_raided: false, spies_enabled: false, ticketed_chunks_count: 0,
        graves: GravesNbt, statistics_full_sync: true, statistics_count: VarInt(0),
        quests_have_data: true, quests: QuestNbt, day: 0, travelling: TravelNbt,
        direct_connections: 0, indirect_connections: 0, connection_events: 0,
        settings_count: 5, move_in: setting("kidspawn"), enter_leave: setting("enterleave"),
        auto_housing: setting("autohousing"), auto_hiring: setting("autohiring"), tape: setting("tape"),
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
                crate::citizen::view::send(host, player, colony, &dimension);
                crate::research_view::send(host, player, colony, view.colony_id, &dimension);
                if let (Some(token), Some(p)) = (SEND_PERMISSIONS.get(),
                    permissions_view_for(view.colony_id, &dimension, &permissions, player.uuid())) {
                    let _ = token.send(host, player, &p);
                }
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
            max_citizens: 1, potential_max_citizens: 1, free_blocks_count: 0,
            free_positions_count: 0, happiness: 5.5, waypoints_count: 0,
            last_contact_hours: 0, texture_style: "default".into(), name_style: "default".into(),
            name_file_count: 0, has_request_manager: false, raid_spawn_points_count: 0,
            team_color: 15, banner: BannerNbt, mercenary_use_time: 0, structure_pack: "Colonial".into(),
            is_raided: false, spies_enabled: false, ticketed_chunks_count: 0, graves: GravesNbt,
            statistics_full_sync: true, statistics_count: VarInt(0), quests_have_data: true,
            quests: QuestNbt, day: 0, travelling: TravelNbt, direct_connections: 0,
            indirect_connections: 0, connection_events: 0, settings_count: 5,
            move_in: setting("kidspawn"), enter_leave: setting("enterleave"),
            auto_housing: setting("autohousing"), auto_hiring: setting("autohiring"), tape: setting("tape") };
        let bytes = mod_api::encode_payload(&view, 4096).unwrap();
        assert_eq!(&bytes[..9], &[0, 0, 0, 3, 1, 3, b'a', b':', b'b']);
        let decoded = mod_api::decode_payload::<ColonyView>(&bytes).unwrap();
        assert_eq!(decoded.settings_count, 5);
        assert_eq!(decoded.tape.factory, 43);
    }

    #[test]
    fn permission_view_starts_with_java_rank_encoding() {
        let p = PermissionsView { colony_id: 3, dimension: "a:b".into(),
            ranks: vec![RankView { id: VarInt(2), permissions: 1, name: "R".into(),
                initial: true, colony_manager: false, hostile: false }],
            viewer_rank: VarInt(2), players: vec![] };
        let bytes = mod_api::encode_payload(&p, 256).unwrap();
        assert_eq!(bytes, [0,0,0,3,3,b'a',b':',b'b',1,2,0,0,0,0,0,0,0,1,1,b'R',1,0,0,2,0]);
    }
}
