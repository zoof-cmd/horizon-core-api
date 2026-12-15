//! Selection of the companion whose appearance is shown in the skills UI.
use crate::companions::companion::{CompanionExt, companion_data};
use mod_api::{ClientHost, CrosshairTarget, EntityRef, Tag};

pub fn selected_companion(host: &dyn ClientHost) -> Option<EntityRef> {
    let player = host.local_player()?;
    let level = player.entity().level(host)?;
    let player_pos = player.entity().position(host)?;
    let entities = level.entities_in(
        host,
        [-30_000_000.0, -4096.0, -30_000_000.0],
        [30_000_000.0, 4096.0, 30_000_000.0],
    )?;
    let is_borya = |entity: EntityRef| {
        companion_data(host, entity).is_some()
            && host.living(entity).and_then(|living| living.alive(host)) == Some(true)
    };
    if let Some(entity) = entities
        .iter()
        .copied()
        .find(|&entity| is_borya(entity) && entity.buddy_owner(host) == Some(player.uuid()))
    {
        return Some(entity);
    }
    if let Some(CrosshairTarget::Entity { entity, .. }) = host.crosshair_target() {
        if is_borya(entity) {
            return Some(entity);
        }
    }
    entities
        .into_iter()
        .filter(|&entity| is_borya(entity))
        .filter_map(|entity| {
            let pos = entity.position(host)?;
            let d = (0..3)
                .map(|i| (pos[i] - player_pos[i]).powi(2))
                .sum::<f64>();
            Some((d, entity))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, entity)| entity)
}

pub fn selected_color(host: &dyn ClientHost) -> i32 {
    let Some(entity) = selected_companion(host) else {
        return -1;
    };
    let Some(data) = companion_data(host, entity) else {
        return -1;
    };
    match data.get(&"borya_colors:color".into()) {
        Some(Tag::Int(color)) if (0..16).contains(color) => *color,
        _ => -1,
    }
}
// TODO(port mcfriend): consume the selected companion in SkillsScreen/SkillArt.
