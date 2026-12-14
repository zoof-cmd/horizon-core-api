//! Server-side protection and the persisted permissions model.
use minecolonies_colony::permissions::{Action, Permissions};
use minecolonies_data::rand::JavaRandom;
use mod_api::{Compound, Flow, HostSide, InteractionResult, Placement, PlayerRef, ServerHost, Tag};

/// Existing colonies predate the permissions field. Reconstruct Java's defaults
/// and owner from the owner index; malformed explicitly saved data fails closed.
pub(crate) fn read(colony: &Compound) -> Result<Permissions, ()> {
    let owner = match colony.get(&"ownerid".into()) {
        Some(Tag::String(s)) => s.to_string_lossy(), _ => return Err(()),
    };
    match colony.get(&"horizon_permissions".into()) {
        None => {
            let mut permissions = Permissions::new();
            permissions.set_owner(&owner, &owner);
            Ok(permissions)
        }
        Some(Tag::String(s)) => {
            let data: serde_json::Value = serde_json::from_str(&s.to_string_lossy()).map_err(|_| ())?;
            if !data.is_object() || !data["ranks"].is_array() || !data["owners"].is_array()
                || !data["permissionMap"].is_array() || data["ownerid"].as_str() != Some(&owner) {
                return Err(());
            }
            let mut random = JavaRandom::new(0);
            let permissions = Permissions::read_json(&data, &|_| None, &mut random);
            if permissions.owner_entry().is_none_or(|entry| entry.id != owner) { return Err(()); }
            Ok(permissions)
        }
        _ => Err(()),
    }
}

pub(crate) fn write(colony: &mut Compound, permissions: &Permissions) -> Result<(), ()> {
    let mut map = serde_json::Map::new();
    permissions.write_json(&mut map);
    let json = serde_json::to_string(&map).map_err(|_| ())?;
    colony.insert("horizon_permissions".into(), Tag::String(json.as_str().into()));
    Ok(())
}

pub(crate) fn allowed(permissions: &Permissions, uuid: u128, action: Action, bypass: bool) -> bool {
    permissions.player_has_permission(&crate::colony_manager::uuid_string(uuid), action, bypass)
}

fn permit(host: &mut dyn ServerHost, player: PlayerRef, pos: [i32; 3], action: Action) -> bool {
    let chunk = [pos[0].div_euclid(16), pos[2].div_euclid(16)];
    let claim = match crate::colony_manager::read_claim(host, chunk) {
        Ok(None) => return true,
        Ok(Some(id)) => id,
        Err(_) => return false,
    };
    let Ok(manager) = crate::colony_manager::read_level(host) else { return false };
    let Some(colony) = manager.colonies.iter().find(|colony|
        matches!(colony.get(&"id".into()), Some(Tag::Int(id)) if *id == claim))
        else { return false };
    let Ok(permissions) = read(colony) else { return false };
    let bypass = player.permission_level(host).is_some_and(|n| n >= 2)
        && player.game_mode(host) == Some(mod_api::GameMode::Creative);
    allowed(&permissions, player.uuid(), action, bypass)
}

fn is_hut(host: &dyn ServerHost, state: mod_api::BlockState) -> bool {
    host.block_state_string(state).is_some_and(|id| is_hut_id(id.split('[').next().unwrap_or_default()))
}

fn is_hut_id(id: &str) -> bool {
    if id.starts_with("minecolonies:blockhut") { return true; }
    static IDS: std::sync::OnceLock<std::collections::HashSet<String>> = std::sync::OnceLock::new();
    IDS.get_or_init(|| minecolonies_colony::buildings::BuildingRegistry::minecolonies()
        .types.values().map(|kind| crate::registry::building_block_id(&kind.block)).collect())
        .contains(id)
}

fn has_rack_access_rule(block: &str) -> bool {
    matches!(block, "minecolonies:blockminecoloniesrack" | "minecolonies:blockstash")
}

fn needs_building_window(block: &str) -> bool {
    is_hut_id(block) && block != "minecolonies:blockhuttownhall"
}

pub(crate) fn break_block(host: &mut dyn ServerHost, event: &mut mod_api::BreakBlockEvent<'_>) -> Flow {
    let Some(player) = host.players().acting_player() else { return Flow::Cancel };
    let action = if is_hut(host, event.state) { Action::BreakHuts } else { Action::BreakBlocks };
    if permit(host, player, event.pos, action) { Flow::Continue } else { Flow::Cancel }
}

pub(crate) fn place(host: &mut dyn ServerHost, event: &mut mod_api::EntityPlaceEvent) -> Flow {
    let Some(placer) = event.placer else { return Flow::Continue };
    let Some(player) = placer.known_uuid(host).and_then(|id| host.player(id)) else { return Flow::Continue };
    let allowed = |host: &mut dyn ServerHost, pos, state| {
        let action = if is_hut(host, state) { Action::PlaceHuts } else { Action::PlaceBlocks };
        permit(host, player, pos, action)
    };
    match &event.placement {
        Placement::Single => if allowed(host, [event.pos.x, event.pos.y, event.pos.z], event.state) { Flow::Continue } else { Flow::Cancel },
        Placement::Multi(blocks) => if blocks.iter().all(|block| allowed(host, [block.pos.x, block.pos.y, block.pos.z], block.state)) {
            Flow::Continue
        } else { Flow::Cancel },
        _ => Flow::Cancel,
    }
}

pub(crate) fn click(host: HostSide<'_>, event: &mut mod_api::RightClickBlockEvent<'_>) -> Flow {
    let HostSide::Server(host) = host else { return Flow::Continue };
    let Some(player) = host.player(event.click.player) else { return Flow::Cancel };
    let Some(level) = player.entity().level(host) else { return Flow::Cancel };
    let Some(state) = level.block_state(host, event.click.pos) else { return Flow::Cancel };
    let id = host.block_state_string(state).unwrap_or_default();
    let block = id.split('[').next().unwrap_or_default();
    if has_rack_access_rule(block) {
        if permit(host, player, event.click.pos, Action::AccessHuts) { return Flow::Continue; }
        *event.cancellation_result = InteractionResult::Fail;
        return Flow::Cancel;
    }
    let toggleable = id.split('[').next().is_some_and(|id|
        id.ends_with("_door") || id.ends_with("_fence_gate"));
    if toggleable && permit(host, player, event.click.pos, Action::AccessToggleables) {
        return Flow::Continue;
    }
    let action = if is_hut(host, state) { Action::AccessHuts } else { Action::RightclickBlock };
    let permitted = permit(host, player, event.click.pos, action)
        && (is_hut(host, state) || host.block_entity(level, event.click.pos).is_none()
            || (permit(host, player, event.click.pos, Action::OpenContainer)
                && permit(host, player, event.click.pos, Action::RightclickEntity)));
    if permitted && needs_building_window(block) {
        // TODO(Port) AbstractColonyBlock::use / AbstractBuildingView::openGui:
        // open the building-specific window instead of the barrel template.
        if event.click.hand == mod_api::Hand::Main {
            let _ = player.tell(host, mod_api::Text::literal("Building window is not yet available"));
        }
        *event.cancellation_result = InteractionResult::Consume;
        Flow::Cancel
    } else if permitted { Flow::Continue } else {
        *event.cancellation_result = InteractionResult::Fail;
        Flow::Cancel
    }
}

pub(crate) fn fill_bucket(host: &mut dyn ServerHost, event: &mut mod_api::FillBucketEvent<'_>) -> Flow {
    let Some(player) = host.players().acting_player() else { return Flow::Cancel };
    if permit(host, player, event.pos, Action::FillBucket) { Flow::Continue } else { Flow::Cancel }
}

pub(crate) fn attack(host: &mut dyn ServerHost, event: &mut mod_api::AttackEntityEvent<'_>) -> Flow {
    let Some(player) = host.players().acting_player() else { return Flow::Cancel };
    let Some(position) = player.entity().position(host) else { return Flow::Cancel };
    let position = position.map(|v| v.floor() as i32);
    let action = if event.kind == "minecolonies:citizen" {
        Action::AttackCitizen
    } else {
        if (host as &dyn mod_api::Host).entity_type_is_enemy(event.kind) { return Flow::Continue; }
        Action::AttackEntity
    };
    if permit(host, player, position, action) { Flow::Continue } else { Flow::Cancel }
}

pub(crate) fn shoot_arrow(host: &mut dyn ServerHost) -> Flow {
    let Some(player) = host.players().acting_player() else { return Flow::Cancel };
    let Some(position) = player.entity().position(host) else { return Flow::Cancel };
    if permit(host, player, position.map(|v| v.floor() as i32), Action::ShootArrow) {
        Flow::Continue
    } else { Flow::Cancel }
}

pub(crate) fn interact_entity(host: &mut dyn ServerHost, id: i32) -> Flow {
    let Some(player) = host.players().acting_player() else { return Flow::Cancel };
    let Some(position) = u32::try_from(id).ok().and_then(|id| host.entity(id))
        .and_then(|entity| entity.position(host)) else { return Flow::Cancel };
    if permit(host, player, position.map(|v| v.floor() as i32), Action::RightclickEntity) {
        Flow::Continue
    } else { Flow::Cancel }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rack_and_stash_use_access_huts_rule() {
        assert!(has_rack_access_rule("minecolonies:blockminecoloniesrack"));
        assert!(has_rack_access_rule("minecolonies:blockstash"));
        assert!(!has_rack_access_rule("minecolonies:blockpostbox"));
    }
    #[test]
    fn hut_use_does_not_open_the_vanilla_barrel_template() {
        assert!(needs_building_window("minecolonies:blockhutbuilder"));
        assert!(needs_building_window("minecolonies:simplequarry"));
        assert!(needs_building_window("minecolonies:blockhutcitizen"));
        assert!(!needs_building_window("minecolonies:blockhuttownhall"));
        assert!(!needs_building_window("minecolonies:blockminecoloniesrack"));
    }
    #[test]
    fn owner_and_neutral_permissions_and_codec() {
        let owner = 0x1234;
        let mut colony: Compound = [("ownerid".into(), Tag::String(crate::colony_manager::uuid_string(owner).as_str().into()))].into();
        let p = read(&colony).unwrap();
        assert!(allowed(&p, owner, Action::BreakBlocks, false));
        assert!(!allowed(&p, owner + 1, Action::BreakBlocks, false));
        write(&mut colony, &p).unwrap();
        let p = read(&colony).unwrap();
        assert!(allowed(&p, owner, Action::PlaceBlocks, false));
        assert!(!allowed(&p, owner + 1, Action::PlaceBlocks, false));
        for action in [Action::ShootArrow, Action::RightclickEntity] {
            assert!(allowed(&p, owner, action, false));
            assert!(!allowed(&p, owner + 1, action, false));
        }
    }
}
