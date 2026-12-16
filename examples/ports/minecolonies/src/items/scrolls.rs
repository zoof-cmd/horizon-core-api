//! Shared scroll use timing, animation and hover text.
use mod_api::{ClientHost, Compound, HostBlockStates, ItemPart, RandomSource, Registrar, Tag, Text, TooltipEvent};

static HEART: std::sync::OnceLock<mod_api::ParticleKey> = std::sync::OnceLock::new();

const SCROLLS: &[(&str, bool, bool)] = &[
    ("scroll_tp", true, true),
    ("scroll_area_tp", true, false),
    ("scroll_guard_help", true, false),
    ("scroll_buff", false, false),
    ("scroll_highlight", false, false),
];

fn hint(id: &str) -> Text {
    let mut text = Text::translate(format!("item.minecolonies.{id}.tip"), vec![]);
    text.style.color = Some("dark_green".into());
    text
}

fn data(stack: &mod_api::ItemStack) -> Option<Compound> {
    let components = stack.components()?;
    let Tag::Compound(data) = components.as_nbt().get(&"minecraft:custom_data".into())? else {
        return None;
    };
    Some(data.clone())
}

fn binding(data: &Compound) -> Option<(i32, String)> {
    match (data.get(&"colony".into()), data.get(&"colony_dim".into())) {
        (Some(Tag::Int(id)), Some(Tag::String(dimension))) => Some((*id, dimension.to_string_lossy())),
        _ => None,
    }
}

fn bind_data(data: &mut Compound, id: i32, dimension: &str, name: &str, pos: [i32; 3]) {
    data.insert("colony".into(), Tag::Int(id));
    data.insert("colony_dim".into(), Tag::String(dimension.into()));
    data.insert("cached_colony_name".into(), Tag::String(name.into()));
    data.insert("building_pos".into(), Tag::Compound([
        ("x".into(), Tag::Int(pos[0])),
        ("y".into(), Tag::Int(pos[1])),
        ("z".into(), Tag::Int(pos[2])),
    ].into()));
}

fn buff_failure(roll: i32) -> bool { roll == 0 }

/// Shared Java finish checks for the two teleport scrolls.
pub(crate) fn finish(host: mod_api::HostSide<'_>, event: &mut mod_api::LivingEntityUseItemFinishEvent<'_>) {
    let mod_api::HostSide::Server(host) = host else { return };
    if event.entity.is_some() { return; }
    let item = |name| mod_api::Identifier::parse(name).ok().and_then(|id| host.item_key(&id));
    if item("minecolonies:scroll_buff") == Some(event.stack.item()) {
        finish_buff(host, event);
        return;
    }
    let area = item("minecolonies:scroll_area_tp") == Some(event.stack.item());
    let guard = item("minecolonies:scroll_guard_help") == Some(event.stack.item());
    if !area && !guard && item("minecolonies:scroll_tp") != Some(event.stack.item()) { return; }
    let Some(player) = host.players().acting_player() else { return };
    let missing = || Text::translate("minecolonies.scroll.needcolony", vec![]);
    let Some((id, dimension)) = data(event.stack).as_ref().and_then(binding) else {
        let _ = player.action_bar(host, missing());
        return;
    };
    // TODO(Library) horizon-mod-vocab/src/host/mod_state.rs::attachment_query:
    // level attachments of a different dimension cannot be read from this host.
    if dimension != host.dimension() {
        let _ = player.action_bar(host, missing());
        return;
    }
    let Ok(manager) = crate::colony_manager::read_level(host) else { return };
    let Some(colony) = manager.colonies.iter().find(|colony|
        matches!(colony.get(&"id".into()), Some(Tag::Int(found)) if *found == id)) else {
        let _ = player.action_bar(host, missing());
        return;
    };
    let permitted = crate::permissions::read(colony).ok().is_some_and(|permissions| {
        let bypass = player.permission_level(host).is_some_and(|n| n >= 2)
            && player.game_mode(host) == Some(mod_api::GameMode::Creative);
        crate::permissions::allowed(&permissions, player.uuid(),
            minecolonies_colony::permissions::Action::RightclickBlock, bypass)
    });
    if !permitted {
        let _ = player.tell(host, Text::translate("minecolonies.scroll.nopermission", vec![]));
        return;
    }
    if guard {
        finish_guard(host, player, event, colony);
        return;
    }
    let Some(level) = player.entity().level(host) else { return };
    let Some((min_y, _)) = level.height(host) else { return };
    let Some(logical_height) = level.logical_height(host) else { return };
    let bounds = (min_y, min_y.saturating_add(logical_height));
    let Some(roll) = level.with_random(host, |random| random.next_int_bound(10).ok()).flatten() else { return };
    let players = if area {
        let Some([min, max]) = player.entity().bounding_box(host) else { return };
        level.entities_in(host,
            [min[0] - 10.0, min[1] - 2.0, min[2] - 10.0],
            [max[0] + 10.0, max[1] + 2.0, max[2] + 10.0])
            .unwrap_or_default().into_iter()
            .filter_map(|entity| entity.known_uuid(host).and_then(|id| host.player(id)))
            .collect::<Vec<_>>()
    } else {
        vec![player]
    };
    if roll == 0 {
        if let Some(number) = level.with_random(host, |random| random.next_int_bound(10).ok()).flatten() {
            let mut message = Text::translate(format!("minecolonies.scroll.failed{}", number + 1), vec![]);
            message.style.color = Some("gold".into());
            let _ = player.action_bar(host, message);
        }
        if area {
            let mut rest = event.stack.clone();
            *event.result = if rest.count() <= 1 {
                None
            } else if rest.set_count(rest.count() - 1).is_ok() {
                match player.drop_stack(host, rest.clone(), true) {
                    Ok(None) => None,
                    Ok(Some(remainder)) => Some(remainder),
                    Err(_) => Some(rest),
                }
            } else { Some(event.stack.clone()) };
            for target in players {
                target.play_sound(host, "minecraft:entity.evoker.prepare_summon", mod_api::SoundSource::Players, 4.8, 1.0);
            }
        } else {
            if let Some(at) = player.entity().position(host) {
                let start = at.map(|v| v.floor() as i32);
                let air = |host: &dyn mod_api::Host, pos| {
                    level.block_state(host, pos).and_then(|state| host.block_state_string(state))
                        .is_some_and(|state| matches!(state.split('[').next(), Some("minecraft:air" | "minecraft:cave_air" | "minecraft:void_air")))
                };
                for [x, z] in [[0, -1], [1, 0], [0, 1], [-1, 0]] {
                    let base = [start[0] + x * 10, start[1], start[2] + z * 10];
                    if let Some(pos) = find_teleport_spot(base, bounds, |p| {
                        // TODO(Library) structurize/src/resource_rules.rs::ResourceRules::is_weak_solid:
                        // Java's isAnySolid also accepts support-capable non-full blocks.
                        air(host, p) && air(host, [p[0], p[1] + 1, p[2]])
                            && level.block_state(host, [p[0], p[1] - 1, p[2]])
                                .and_then(|s| host.block_states().is_solid_render(s)) == Some(true)
                    }) {
                        if let (Some(living), Some(effect)) = (host.living(player.entity()), host.effect_key("minecraft:nausea")) {
                            living.add_effect(host, &mod_api::ActiveEffect::new(effect, 140, 0, false, true, true));
                        }
                        player.entity().teleport_to(host, pos.map(f64::from), None);
                        break;
                    }
                }
            }
            player.play_sound(host, "minecraft:entity.bat.takeoff", mod_api::SoundSource::Players, 6.4, 1.0);
            let mut rest = event.stack.clone();
            *event.result = if rest.count() <= 1 { None }
                else if rest.set_count(rest.count() - 1).is_ok() { Some(rest) }
                else { Some(event.stack.clone()) };
        }
        return;
    }
    let Some(origin) = teleport_origin(colony) else { return };
    for target in players {
        if let Some(pos) = find_teleport_spot(origin, bounds, |pos| {
            [pos, [pos[0], pos[1] + 1, pos[2]]].into_iter().all(|p|
                level.block_state(host, p)
                    .and_then(|state| host.block_state_string(state))
                    .is_some_and(|state| matches!(state.split('[').next(), Some("minecraft:air" | "minecraft:cave_air" | "minecraft:void_air"))))
        }) {
            target.entity().teleport_to(host, pos.map(f64::from), None);
            if let Some(Tag::String(name)) = colony.get(&"name".into()) {
                let _ = target.tell(host, Text::translate("com.minecolonies.command.teleport.success",
                    vec![Text::literal(name.to_string_lossy())]));
            }
        }
        let sound = if area { "minecraft:ui.toast.challenge_complete" } else { "minecraft:block.enchantment_table.use" };
        target.play_sound(host, sound, mod_api::SoundSource::Players, if area { 1.6 } else { 9.6 }, 1.0);
    }
    let mut remaining = event.stack.clone();
    *event.result = if remaining.count() <= 1 {
        None
    } else if remaining.set_count(remaining.count() - 1).is_ok() {
        Some(remaining)
    } else {
        Some(event.stack.clone())
    };
}

fn guard_building(kind: &str) -> bool {
    matches!(kind, "minecolonies:guardtower" | "minecolonies:barrackstower" | "minecolonies:gatehouse" | "minecolonies:stable")
}

fn guard_at(colony: &Compound, pos: [i32; 3]) -> bool {
    let Some(Tag::Compound(manager)) = colony.get(&"buildingManager".into()) else { return false };
    let Some(Tag::List(buildings)) = manager.get(&"buildings".into()) else { return false };
    buildings.iter().filter_map(|entry| match entry {
        Tag::Compound(building) if building.get(&"location".into()).and_then(super::scroll_highlight::position) == Some(pos) => Some(building),
        _ => None,
    }).any(|building| building.get(&"type".into())
        .is_some_and(|kind| matches!(kind, Tag::String(id) if guard_building(&id.to_string_lossy()))))
}

fn finish_guard(host: &mut dyn mod_api::ServerHost, player: mod_api::PlayerRef,
                event: &mut mod_api::LivingEntityUseItemFinishEvent<'_>, colony: &Compound) {
    let Some(tags) = data(event.stack) else { return };
    let pos = tags.get(&"building_pos".into()).and_then(super::scroll_highlight::position).unwrap_or([0; 3]);
    if !guard_at(colony, pos) {
        let _ = player.tell(host, Text::translate("minecolonies.scroll.noguardbuilding", vec![]));
        return;
    }
    let Some(level) = player.entity().level(host) else { return };
    let Some(roll) = level.with_random(host, |random| random.next_int_bound(10).ok()).flatten() else { return };
    if roll == 0 {
        if let Some(pos) = player.entity().position(host) {
            // TODO(Library) horizon-mod-vocab/src/host/levels.rs::level_spawn_mob:
            // Java EntityType.create does not finalize the llama as a natural spawn.
            let _ = level.spawn_mob(host, "minecraft:llama", pos, mod_api::SpawnReason::Command);
        }
        if let Some(number) = level.with_random(host, |random| random.next_int_bound(10).ok()).flatten() {
            let mut message = Text::translate(format!("minecolonies.scroll.failed{}", number + 1), vec![]);
            message.style.color = Some("gold".into());
            let _ = player.action_bar(host, message);
        }
        player.play_sound(host, "minecraft:entity.evoker.cast_spell", mod_api::SoundSource::Players, 8.0, 1.0);
    } else {
        // TODO(Port) группа 7: summon assigned guards, follow player and return after 900 seconds.
        // Do not consume the scroll or report success until summoning exists.
        *event.result = Some(event.stack.clone());
        return;
    }
    let mut rest = event.stack.clone();
    *event.result = if rest.count() <= 1 { None }
        else if rest.set_count(rest.count() - 1).is_ok() { Some(rest) }
        else { Some(event.stack.clone()) };
}

fn finish_buff(host: &mut dyn mod_api::ServerHost, event: &mut mod_api::LivingEntityUseItemFinishEvent<'_>) {
    let Some(player) = host.players().acting_player() else { return };
    let Some(level) = player.entity().level(host) else { return };
    let Some(roll) = level.with_random(host, |random| random.next_int_bound(8).ok()).flatten() else { return };
    if buff_failure(roll) {
        if let Some(number) = level.with_random(host, |random| random.next_int_bound(10).ok()).flatten() {
            let mut text = Text::translate(format!("minecolonies.scroll.failed{}", number + 1), vec![]);
            text.style.color = Some("gold".into());
            let _ = player.action_bar(host, text);
        }
        if let (Some(living), Some(effect)) = (host.living(player.entity()), host.effect_key("minecraft:blindness")) {
            living.add_effect(host, &mod_api::ActiveEffect::new(effect, 200, 0, false, true, true));
        }
        player.play_sound(host, "minecraft:item.totem.use", mod_api::SoundSource::Players, 0.64, 1.0);
    } else {
        let Some([min, max]) = player.entity().bounding_box(host) else { return };
        let citizens = level.entities_in(host, [min[0]-15.0,min[1]-2.0,min[2]-15.0],
            [max[0]+15.0,max[1]+2.0,max[2]+15.0]).unwrap_or_default();
        let mut targets: Vec<_> = citizens.into_iter()
            .filter(|entity| entity.kind(host).is_some_and(|kind| kind.id(host) == "minecolonies:citizen"))
            .collect();
        targets.push(player.entity());
        if let Some(effect) = host.effect_key("minecraft:regeneration") {
            for entity in targets {
                if let Some(living) = host.living(entity) {
                    living.add_effect(host, &mod_api::ActiveEffect::new(effect, 1200, 0, false, true, true));
                    if let (Some(particle), Some([x, y, z])) = (HEART.get(), entity.position(host)) {
                        // TODO(Library) horizon-mod-vocab/src/host/levels.rs::level_send_particles:
                        // Java's client packet samples uniform positions and Gaussian velocities.
                        let _ = level.send_particles(host, &mod_api::ParticleOptions::simple(*particle), None,
                            [x, y + 1.9, z], [0.6, 0.9, 0.6], 0.02, 5);
                    }
                }
            }
        }
        player.play_sound(host, "minecraft:entity.player.levelup", mod_api::SoundSource::Players, 3.2, 1.0);
    }
    let mut stack = event.stack.clone();
    *event.result = if stack.count() <= 1 { None }
        else if stack.set_count(stack.count() - 1).is_ok() { Some(stack) }
        else { Some(event.stack.clone()) };
}

fn colony_name(stack: &mod_api::ItemStack, cached: bool) -> Option<String> {
    let data = data(stack)?;
    if let (Some(Tag::Int(id)), Some(Tag::String(dimension))) =
        (data.get(&"colony".into()), data.get(&"colony_dim".into()))
    {
        if let Some(view) = crate::colony_view::colony_view(&dimension.to_string_lossy(), *id) {
            return Some(view.name);
        }
    }
    if cached {
        if let Some(Tag::String(name)) = data.get(&"cached_colony_name".into()) {
            return Some(name.to_string_lossy());
        }
    }
    None
}

fn colony_hint(name: Option<String>) -> Text {
    let name = name.map(Text::literal)
        .unwrap_or_else(|| Text::translate("item.minecolonies.scroll.colony.none", vec![]));
    let mut text = Text::translate("item.minecolonies.scroll.colony.tip", vec![name]);
    text.style.color = Some("gold".into());
    text
}

struct Scroll { id: &'static str, colony: bool, cached: bool, particle: Option<mod_api::ParticleKey> }

fn use_duration(id: &str) -> i32 {
    if id == "scroll_area_tp" { 64 } else { 32 }
}

/// Preferred position in `TeleportHelper.colonyTeleport`, before its safe-space search.
fn teleport_origin(colony: &Compound) -> Option<[i32; 3]> {
    fn position(value: Option<&Tag>) -> Option<[i32; 3]> {
        let Some(Tag::Compound(pos)) = value else { return None };
        match (pos.get(&"x".into()), pos.get(&"y".into()), pos.get(&"z".into())) {
            (Some(Tag::Int(x)), Some(Tag::Int(y)), Some(Tag::Int(z))) => Some([*x, *y, *z]),
            _ => None,
        }
    }
    if let Some(Tag::Compound(manager)) = colony.get(&"buildingManager".into()) {
        if let Some(Tag::List(buildings)) = manager.get(&"buildings".into()) {
            for building in buildings {
                let Tag::Compound(building) = building else { continue };
                if matches!(building.get(&"type".into()), Some(Tag::String(id)) if id.to_string_lossy() == "minecolonies:townhall") {
                    return position(building.get(&"location".into()));
                }
            }
        }
    }
    position(colony.get(&"center".into()))
}

/// The iteration order of `BlockPosUtil.findAround` for the 5/5 teleport search.
fn find_teleport_spot(start: [i32; 3], bounds: (i32, i32), mut accepts: impl FnMut([i32; 3]) -> bool) -> Option<[i32; 3]> {
    if accepts(start) { return Some(start); }
    for [x, z] in [[0, -1], [1, 0], [0, 1], [-1, 0]] {
        let pos = [start[0] + x, start[1], start[2] + z];
        if accepts(pos) { return Some(pos); }
    }
    let mut y = 0;
    let mut offset = 1;
    for _ in 0..7 {
        for steps in 1..=5 {
            let mut pos = [start[0] - steps, start[1] + y, start[2] - steps];
            for [x, z] in [[1, 0], [0, 1], [-1, 0], [0, -1]] {
                for _ in 0..=steps {
                    pos[0] += x;
                    pos[2] += z;
                    if accepts(pos) { return Some(pos); }
                }
            }
        }
        y += offset;
        offset = if offset > 0 { -offset - 1 } else { 1 - offset };
        let next_y = start[1].checked_add(y)?;
        if next_y <= bounds.0 || next_y >= bounds.1 { return None; }
    }
    None
}

#[mod_api::horizon_part]
impl ItemPart for Scroll {
    fn on_use_tick(&self, host: mod_api::HostSide<'_>, event: &mut mod_api::OnUseTickEvent<'_>) {
        let mod_api::HostSide::Server(host) = host else { return };
        let Some(particle) = self.particle else { return };
        let entity = match event.entity {
            Some(id) => u32::try_from(id).ok().and_then(|id| host.entity(id)),
            None => host.players().acting_player().map(|player| player.entity()),
        };
        let Some(entity) = entity else { return };
        let Some(level) = entity.level(host) else { return };
        if !level.game_time(host).is_some_and(|time| time % 5 == 0) { return; }
        let positions = if self.id == "scroll_area_tp" {
            let Some([min, max]) = entity.bounding_box(host) else { return };
            level.entities_in(host, [min[0]-10.0,min[1]-2.0,min[2]-10.0],
                [max[0]+10.0,max[1]+2.0,max[2]+10.0]).unwrap_or_default()
                .into_iter()
                .filter(|e| e.known_uuid(host).and_then(|id| host.player(id)).is_some())
                .filter_map(|e| e.position(host))
                .collect::<Vec<_>>()
        } else {
            entity.position(host).into_iter().collect()
        };
        // TODO(Library) horizon-mod-vocab/src/host/levels.rs::level_send_particles:
        // Java's client message uses uniform positions and independent Gaussian velocities.
        for [x, y, z] in positions {
            let _ = level.send_particles(host, &mod_api::ParticleOptions::simple(particle), None,
                [x, y + 1.9, z], [0.6, 0.9, 0.6], 0.02, 5);
        }
    }

    fn use_on(&self, host: mod_api::HostSide<'_>, event: &mut mod_api::UseOnEvent<'_>) -> Option<mod_api::InteractionResult> {
        if self.id == "scroll_highlight" {
            return super::scroll_highlight::use_on(host, event);
        }
        let mod_api::HostSide::Server(host) = host else { return None };
        if !self.colony { return None; }
        let player = host.player(event.player)?;
        let level = player.entity().level(host)?;
        if self.id == "scroll_guard_help" {
            if let Some(entity) = host.block_entity(level, event.pos).filter(|entity|
                entity.kind(host).is_some_and(|kind| kind.id(host) == "minecolonies:colonybuilding")) {
                if let Some(Tag::Int(id)) = entity.data(host).and_then(|saved| saved.get(&"colony".into()).cloned()) {
                    if let Ok(manager) = crate::colony_manager::read_level(host) {
                        if let Some(colony) = manager.colonies.iter().find(|c|
                            matches!(c.get(&"id".into()), Some(Tag::Int(found)) if *found == id)) {
                            if !guard_at(colony, event.pos) {
                                let _ = player.tell(host, Text::translate("minecolonies.scroll.noguardbuilding", vec![]));
                            }
                        }
                    }
                }
            }
        }
        if player.entity().is_shift_key_down(host) != Some(true) { return None; }
        if let Some(entity) = host.block_entity(level, event.pos).filter(|entity|
            entity.kind(host).is_some_and(|kind| kind.id(host) == "minecolonies:colonybuilding")) {
            if let Some(Tag::Int(id)) = entity.data(host).and_then(|saved| saved.get(&"colony".into()).cloned()) {
                let manager = crate::colony_manager::read_level(host).ok()?;
                if let Some(colony) = manager.colonies.iter().find(|colony|
                    matches!(colony.get(&"id".into()), Some(Tag::Int(found)) if *found == id))
                {
                    let Some(Tag::String(name)) = colony.get(&"name".into()) else { return None };
                    let name = name.to_string_lossy();
                    let mut tags = data(event.stack).unwrap_or_default();
                    bind_data(&mut tags, id, host.dimension(), &name, event.pos);
                    let mut stack = event.stack.clone();
                    let mut components = stack.components().map(|c| c.as_nbt().clone()).unwrap_or_default();
                    components.insert("minecraft:custom_data".into(), Tag::Compound(tags));
                    if stack.set_components(components).is_err() { return None; }
                    let living = host.living(player.entity())?;
                    if !matches!(living.set_hand_item(host, event.hand, Some(stack)), Ok(true)) { return None; }
                    let _ = player.tell(host, Text::translate("minecolonies.scroll.registered", vec![Text::literal(name)]));
                }
            }
        }
        Some(mod_api::InteractionResult::Success)
    }

    fn use_duration(&self, _: &dyn mod_api::Host, event: &mut mod_api::UseDurationEvent<'_>) {
        event.duration = use_duration(self.id);
    }

    fn use_animation(&self, _: &dyn ClientHost, event: &mut mod_api::UseAnimationEvent<'_>) {
        *event.animation = mod_api::UseAnimation::Bow;
    }

    fn tooltip(&self, _: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        event.lines.push((hint(self.id), u32::MAX));
        if self.colony {
            event.lines.push((colony_hint(colony_name(event.stack, self.cached)), u32::MAX));
        }
    }
}

pub(super) fn register(registrar: &mut dyn Registrar) {
    let _ = HEART.set(registrar.particle_key("minecraft:heart"));
    for &(id, colony, cached) in SCROLLS {
        let key = registrar.item_key(&format!("minecolonies:{id}"));
        let particle = match id {
            "scroll_tp" | "scroll_area_tp" => Some(registrar.particle_key("minecraft:instant_effect")),
            "scroll_guard_help" => Some(registrar.particle_key("minecraft:enchant")),
            _ => None,
        };
        registrar.item_part(key, Scroll { id, colony, cached, particle });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn buff_fails_only_on_zero_of_eight_outcomes() {
        assert_eq!((0..8).filter(|&roll| buff_failure(roll)).collect::<Vec<_>>(), vec![0]);
    }
    #[test]
    fn guard_scroll_accepts_only_java_guard_buildings() {
        assert!(guard_building("minecolonies:guardtower"));
        assert!(guard_building("minecolonies:stable"));
        assert!(!guard_building("minecolonies:barracks"));
        assert!(!guard_building("minecolonies:builder"));
    }
    #[test]
    fn guard_scroll_checks_the_bound_position() {
        let building: Compound = [
            ("type".into(), Tag::String("minecolonies:guardtower".into())),
            ("location".into(), Tag::Compound([
                ("x".into(), Tag::Int(3)), ("y".into(), Tag::Int(64)), ("z".into(), Tag::Int(8)),
            ].into())),
        ].into();
        let colony: Compound = [("buildingManager".into(), Tag::Compound([
            ("buildings".into(), Tag::List(vec![Tag::Compound(building)])),
        ].into()))].into();
        assert!(guard_at(&colony, [3, 64, 8]));
        assert!(!guard_at(&colony, [3, 64, 9]));
    }
    #[test]
    fn binding_writes_java_coordinates_without_removing_other_data() {
        let mut tags: Compound = [("other".into(), Tag::Int(9))].into();
        bind_data(&mut tags, 3, "minecraft:overworld", "A", [-4, 70, 8]);
        assert_eq!(binding(&tags), Some((3, "minecraft:overworld".into())));
        assert_eq!(tags.get(&"other".into()), Some(&Tag::Int(9)));
        let Some(Tag::Compound(pos)) = tags.get(&"building_pos".into()) else { panic!("missing position") };
        assert_eq!(pos.get(&"x".into()), Some(&Tag::Int(-4)));
    }
    #[test]
    fn teleport_search_checks_origin_then_horizontal_neighbours() {
        let mut visited = Vec::new();
        let found = find_teleport_spot([10, 64, 20], (-64, 320), |pos| {
            visited.push(pos);
            pos == [11, 64, 20]
        });
        assert_eq!(found, Some([11, 64, 20]));
        assert_eq!(visited, vec![[10, 64, 20], [10, 64, 19], [11, 64, 20]]);
    }

    #[test]
    fn teleport_search_stops_at_java_logical_height_boundary() {
        let mut seen = Vec::new();
        assert_eq!(find_teleport_spot([0, 319, 0], (-64, 320), |pos| {
            seen.push(pos);
            false
        }), None);
        assert!(seen.iter().all(|pos| pos[1] == 319));
    }
    #[test]
    fn binding_requires_both_java_tags() {
        let mut tags: Compound = [("colony".into(), Tag::Int(17))].into();
        assert_eq!(binding(&tags), None);
        tags.insert("colony_dim".into(), Tag::String("minecraft:overworld".into()));
        assert_eq!(binding(&tags), Some((17, "minecraft:overworld".into())));
    }
    #[test]
    fn java_scroll_hint_styles_and_colony_flags() {
        assert_eq!(SCROLLS.len(), 5);
        assert_eq!(hint("scroll_tp").style.color.as_deref(), Some("dark_green"));
        assert_eq!(colony_hint(None).style.color.as_deref(), Some("gold"));
        assert_eq!(SCROLLS.iter().filter(|s| s.1).count(), 3);
        assert_eq!(SCROLLS.iter().filter(|s| s.2).count(), 1);
    }

    #[test]
    fn area_scroll_takes_twice_as_long_as_other_scrolls() {
        for &(id, _, _) in SCROLLS {
            assert_eq!(use_duration(id), if id == "scroll_area_tp" { 64 } else { 32 });
        }
    }

    #[test]
    fn teleport_prefers_town_hall_and_falls_back_to_colony_center() {
        let pos = |x, y, z| Tag::Compound([
            ("x".into(), Tag::Int(x)), ("y".into(), Tag::Int(y)), ("z".into(), Tag::Int(z)),
        ].into());
        let building: Compound = [
            ("type".into(), Tag::String("minecolonies:townhall".into())),
            ("location".into(), pos(-12, 70, 8)),
        ].into();
        let manager: Compound = [("buildings".into(), Tag::List(vec![Tag::Compound(building)]))].into();
        let mut colony: Compound = [
            ("center".into(), pos(1, 64, 2)),
            ("buildingManager".into(), Tag::Compound(manager)),
        ].into();
        assert_eq!(teleport_origin(&colony), Some([-12, 70, 8]));
        colony.remove(&"buildingManager".into());
        assert_eq!(teleport_origin(&colony), Some([1, 64, 2]));
        colony.remove(&"center".into());
        assert_eq!(teleport_origin(&colony), None);
    }
}
