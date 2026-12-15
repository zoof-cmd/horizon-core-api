//! Per-viewer visual override only; this does not put a mob in a bed.
use mod_api::{EntityRef, EntityViewData, EntityViewError, LivingRef, PlayerRef, Pose, ServerHost};
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

// EntityRef includes the world epoch; UUID also guards against id reuse.
static SLEEPERS: LazyLock<Mutex<HashMap<EntityRef, u128>>> = LazyLock::new(Default::default);

/// Start authoritative sleep at `bed_pos`. False means the SDK refused the
/// entity or position; see `ServerHost::living_start_sleeping` for its rules.
pub fn start_sleeping(host: &mut dyn ServerHost, living: LivingRef, bed_pos: [i32; 3]) -> bool {
    living.start_sleeping(host, bed_pos)
}

/// Wake an authoritative sleeper. False means it was not sleeping or the
/// SDK cannot operate on this entity.
pub fn stop_sleeping(host: &mut dyn ServerHost, living: LivingRef) -> bool {
    living.stop_sleeping(host)
}

fn view(pose: Pose) -> EntityViewData {
    let mut data = EntityViewData::new();
    data.pose = Some(pose);
    data
}

fn actual_pose(name: &str) -> Option<Pose> {
    Some(match name {
        "standing" => Pose::Standing, "fall_flying" => Pose::FallFlying,
        "sleeping" => Pose::Sleeping, "swimming" => Pose::Swimming,
        "spin_attack" => Pose::SpinAttack, "crouching" => Pose::Crouching,
        "long_jumping" => Pose::LongJumping, "dying" => Pose::Dying,
        "croaking" => Pose::Croaking, "using_tongue" => Pose::UsingTongue,
        "sitting" => Pose::Sitting, "roaring" => Pose::Roaring,
        "sniffing" => Pose::Sniffing, "emerging" => Pose::Emerging,
        "digging" => Pose::Digging, "sliding" => Pose::Sliding,
        "shooting" => Pose::Shooting, "inhaling" => Pose::Inhaling,
        _ => return None,
    })
}

/// Set a visual pose for connected viewers and new trackers. Returns a result
/// for each connected viewer; disconnected/fake viewers can refuse the write.
/// This owns the entire per-viewer entity-data watch: it can replace another
/// mod's watch and releasing it can remove that watch. Never call alongside
/// other users of `player_watch_entity_data` for the same viewer/entity.
///
/// Server sleep, bed occupancy, `isSleeping` and saving are unchanged. This
/// does not reach the integrated server's local window without a connection.
pub fn set_sleeping_visual(host: &mut dyn ServerHost, entity: EntityRef, sleeping: bool) -> Result<Vec<(PlayerRef, Result<bool, EntityViewError>)>, EntityViewError> {
    let uuid = entity.uuid(host).ok_or(EntityViewError::StaleEntity)?;
    {
        let mut sleepers = SLEEPERS.lock().unwrap_or_else(|e| e.into_inner());
        if sleeping { sleepers.insert(entity, uuid); } else { sleepers.remove(&entity); }
    }
    let pose = entity.pose(host).and_then(actual_pose);
    let mut results = Vec::new();
    for player in host.players().server_players() {
        let data = sleeping.then(|| view(Pose::Sleeping));
        let result = player.watch_entity_data(host, entity, data);
        if !sleeping && result.is_ok() {
            if let Some(pose) = pose {
                let _ = player.send_entity_data(host, entity, view(pose));
            }
        }
        results.push((player, result));
    }
    Ok(results)
}

pub(crate) fn start_tracking(host: &mut dyn ServerHost, player: u128, id: u32, uuid: u128) {
    let entity = host.entity(id);
    let sleepers = SLEEPERS.lock().unwrap_or_else(|e| e.into_inner());
    let tracked = entity.is_some_and(|entity| sleepers.get(&entity).copied() == Some(uuid));
    let expected = !tracked && std::env::var_os("HCA_SLEEP_DIAG").is_some()
        && sleepers.values().any(|value| *value == uuid);
    drop(sleepers);
    if !tracked {
        if expected {
            println!("hca_sleep_diag: tracking entity={id} viewer={player} handle={entity:?} mismatch");
        }
        return;
    }
    let Some(entity) = entity else { return };
    let Some(viewer) = host.player(player) else {
        if std::env::var_os("HCA_SLEEP_DIAG").is_some() {
            println!("hca_sleep_diag: tracking entity={id} viewer={player} unresolved");
        }
        return;
    };
    let result = viewer.watch_entity_data(host, entity, Some(view(Pose::Sleeping)));
    if std::env::var_os("HCA_SLEEP_DIAG").is_some() {
        println!("hca_sleep_diag: tracking entity={id} viewer={player} watch={result:?}");
    }
}

pub(crate) fn clear() {
    SLEEPERS.lock().unwrap_or_else(|e| e.into_inner()).clear();
}
