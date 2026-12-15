//! ConstructionTapeHelper.removeConstructionTape for saved building corners.
use mod_api::{Compound, HostBlockStates, LevelRef, ServerHost, Tag};

fn setting_enabled(colony: &Compound) -> Result<bool, String> {
    let Some(settings) = colony.get(&"townhall_settings".into()) else { return Ok(true) };
    let Tag::Compound(settings) = settings else { return Err("invalid town hall settings".into()) };
    let settings = match settings.get(&"settings".into()) {
        Some(Tag::Compound(nested)) => nested,
        Some(_) => return Err("invalid town hall settings".into()),
        None => settings,
    };
    let Some(list) = settings.get(&"settingslist".into()) else { return Ok(true) };
    let Tag::List(list) = list else { return Err("invalid town hall settings list".into()) };
    for entry in list {
        let Tag::Compound(entry) = entry else { return Err("invalid town hall setting".into()) };
        if matches!(entry.get(&"key".into()), Some(Tag::String(key)) if key.to_string_lossy() == "minecolonies:tape") {
            let Some(Tag::Compound(wrapper)) = entry.get(&"value".into()) else { return Err("invalid tape setting".into()) };
            let Some(Tag::Compound(data)) = wrapper.get(&"Data".into()) else { return Err("invalid tape setting data".into()) };
            return match data.get(&"value".into()) {
                Some(Tag::Byte(value)) => Ok(*value != 0),
                _ => Err("invalid tape setting value".into()),
            };
        }
    }
    Ok(true)
}

/// Calculate and persist the building corners before placing its new order's tape.
pub(crate) fn prepare_order(
    host: &mut dyn ServerHost,
    colony: &mut Compound,
    at: [i32; 3],
) -> Result<Option<([i32; 3], [i32; 3])>, String> {
    let enabled = setting_enabled(colony)?;
    let Some(Tag::Compound(manager)) = colony.get_mut(&"buildingManager".into()) else {
        return Err("invalid building manager".into());
    };
    let Some(Tag::List(buildings)) = manager.get_mut(&"buildings".into()) else {
        return Err("invalid building list".into());
    };
    let position = |value: &Tag| -> Option<[i32; 3]> {
        let Tag::Compound(value) = value else { return None };
        let get = |key: &str| match value.get(&key.into()) { Some(Tag::Int(n)) => Some(*n), _ => None };
        Some([get("x")?, get("y")?, get("z")?])
    };
    let mut matches = buildings.iter_mut().filter_map(|entry| match entry {
        Tag::Compound(building) if building.get(&"location".into()).and_then(position) == Some(at) => Some(building),
        _ => None,
    });
    let building = matches.next().ok_or("building missing")?;
    if matches.next().is_some() { return Err("duplicate building".into()); }
    let text = |key: &str| match building.get(&key.into()) {
        Some(Tag::String(s)) => s.to_string().map_err(|_| format!("invalid {key}")),
        _ => Err(format!("missing {key}")),
    };
    let pack = text("pack")?;
    let path = text("path")?;
    let rotation = match building.get(&"rotation".into()) {
        Some(Tag::Int(value)) => *value,
        None => 0,
        _ => return Err("invalid rotation".into()),
    };
    let mirror = match building.get(&"mirror".into()) {
        Some(Tag::Byte(value)) => *value != 0,
        None => false,
        _ => return Err("invalid mirror".into()),
    };
    let message = structurize::build_tool::BuildToolPlacementMessage {
        kind: 2, handler_id: String::new(), pack: pack.clone(), path: path.clone(),
        position: 0, rotation, mirror: if mirror { 2 } else { 0 },
    };
    let orientation = message.orientation().ok_or("invalid blueprint orientation")?;
    let (a, b) = structurize::build_tool::blueprint_corners(host, &pack, &path, at, orientation)?;
    let tag = |p: [i32; 3]| Tag::Compound([
        ("x".into(), Tag::Int(p[0])), ("y".into(), Tag::Int(p[1])), ("z".into(), Tag::Int(p[2])),
    ].into());
    building.insert("corner1".into(), tag(a));
    building.insert("corner2".into(), tag(b));
    Ok(enabled.then_some((a, b)))
}

pub(crate) fn warn(host: &mut dyn ServerHost, error: &str) {
    let _ = host.messages().console_log(
        "minecolonies", mod_api::ConsoleLevel::Warn,
        &format!("work order construction tape: {error}"),
    );
}

pub(crate) fn place_order(
    host: &mut dyn ServerHost,
    level: Option<LevelRef>,
    corners: Option<([i32; 3], [i32; 3])>,
) {
    if let Some((a, b)) = corners {
        let result = level.ok_or_else(|| "level unavailable".to_owned())
            .and_then(|level| place(host, level, a, b));
        if let Err(error) = result { warn(host, &error); }
    }
}

pub(crate) fn configure(block: &mut mod_api::Block) {
    block.state_properties.insert(
        "facing".into(),
        mod_api::BlockStateProperty::Enum {
            values: vec!["east".into(), "north".into(), "south".into(), "west".into()],
        },
    );
    block.default_state.insert("facing".into(), "north".into());
    for name in ["north", "east", "south", "west", "corner", "waterlogged"] {
        block.state_properties.insert(name.into(), mod_api::BlockStateProperty::Boolean);
        block.default_state.insert(name.into(), "false".into());
    }
}

pub(crate) fn known_corners(a: [i32; 3], b: [i32; 3]) -> bool {
    a != [0, 0, 0] && b != [0, 0, 0]
}

/// Java `placeConstructionTape`'s ordered perimeter before searching for ground.
fn placement_perimeter(a: [i32; 3], b: [i32; 3]) -> Option<Vec<([i32; 2], &'static str, bool)>> {
    let x1 = a[0].checked_sub(1)?;
    let x2 = b[0].checked_add(1)?;
    let z1 = a[2].checked_sub(1)?;
    let z2 = b[2].checked_add(1)?;
    let (x, xmax) = (x1.min(x2), x1.max(x2));
    let (z, zmax) = (z1.min(z2), z1.max(z2));
    let sx = i64::from(xmax) - i64::from(x);
    let sz = i64::from(zmax) - i64::from(z);
    let count = 2_i64.checked_mul(sx.checked_add(sz)?)?.checked_add(1)?;
    if count > 100_000 {
        return None;
    }
    let mut result = Vec::with_capacity(count as usize);
    for i in 0..sx.max(sz) {
        if i < sx {
            let px = i32::try_from(i64::from(x) + i).ok()?;
            result.push(([px, z], "south", i == 0));
            result.push(([px, zmax], "north", i == 0));
        }
        if i < sz {
            let pz = i32::try_from(i64::from(z) + i).ok()?;
            result.push(([x, pz], "east", i == 0));
            result.push(([xmax, pz], if i == 0 { "south" } else { "west" }, i == 0));
        }
    }
    result.push(([xmax, zmax], "west", true));
    Some(result)
}

/// Approximate Java's legacy solid flag from the bounds of collision shapes.
fn solid_from_collision(pos: [i32; 3], boxes: &[[f64; 6]]) -> bool {
    let mut lo = [f64::INFINITY; 3];
    let mut hi = [f64::NEG_INFINITY; 3];
    let mut any = false;
    for bounds in boxes {
        let min = std::array::from_fn::<_, 3, _>(|i| bounds[i].max(f64::from(pos[i])));
        let max = std::array::from_fn::<_, 3, _>(|i| bounds[i + 3].min(f64::from(pos[i]) + 1.0));
        if (0..3).any(|i| min[i] >= max[i]) { continue; }
        any = true;
        for i in 0..3 {
            lo[i] = lo[i].min(min[i]);
            hi[i] = hi[i].max(max[i]);
        }
    }
    if !any { return false; }
    let size = std::array::from_fn::<_, 3, _>(|i| hi[i] - lo[i]);
    (size[0] + size[1] + size[2]) / 3.0 >= 0.7291666666666666 || size[1] >= 1.0
}

/// Java `BlockConstructionTape.getConnections`, in north/east/south/west order.
fn tape_connections(face: usize, corner: bool, mut adjacent: [bool; 4], stem: Option<[bool; 4]>) -> [bool; 4] {
    let count = adjacent.iter().filter(|&&present| present).count();
    if count == 0 || (count == 1 && corner) {
        if corner {
            adjacent = [false; 4];
            adjacent[face] = true;
            adjacent[(face + 1) % 4] = true;
        } else if face % 2 == 1 {
            adjacent[0] = true;
            adjacent[2] = true;
        } else {
            adjacent[1] = true;
            adjacent[3] = true;
        }
    } else if count == 1 {
        let index = adjacent.iter().position(|&present| present).expect("one connection");
        adjacent[(index + 2) % 4] = true;
    } else if count == 3 {
        let missing = adjacent.iter().position(|&present| !present).expect("one missing connection");
        let direction = (missing + 2) % 4;
        if stem.is_some_and(|neighbour| !neighbour[direction]
            && neighbour[(direction + 1) % 4] && neighbour[(direction + 3) % 4])
        {
            adjacent[direction] = false;
        }
    }
    adjacent
}

fn world_solid(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Result<bool, String> {
    let state = level.block_state(host, pos).ok_or("tape chunk unavailable")?;
    let [x, y, z] = pos.map(f64::from);
    // TODO(Library) construction_tape.rs::world_solid: level_collision_boxes
    // uses a world/empty-context shape and can include shapes protruding from
    // neighbouring blocks; Java's legacySolid is a state property and also
    // honours forced-solid flags (host/levels.rs:747,789). solid_render is only
    // a fallback when the query cannot be answered (host/block_states.rs:219).
    if let Some(boxes) = level.collision_boxes(host, [x, y, z, x + 1.0, y + 1.0, z + 1.0]) {
        Ok(solid_from_collision(pos, &boxes))
    } else {
        host.block_states().is_solid_render(state).ok_or_else(|| "solid state unavailable".into())
    }
}

fn first_valid_position(
    host: &dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    height: i32,
) -> Result<Option<[i32; 3]>, String> {
    let search = height.checked_add(5).ok_or("invalid tape height")?;
    for i in 0..=search {
        let y = pos[1].checked_sub(i).ok_or("tape position overflow")?;
        let upper = y.checked_add(1).ok_or("tape position overflow")?;
        let base = [pos[0], y, pos[2]];
        let above = [pos[0], upper, pos[2]];
        let state = level.block_state(host, above).ok_or("tape chunk unavailable")?;
        if world_solid(host, level, base)?
            && !world_solid(host, level, above)?
            && host.block_states().replaceable(state).ok_or("replaceability unavailable")?
        {
            return Ok(Some(above));
        }
    }
    Ok(None)
}

fn neighbour(pos: [i32; 3], direction: usize) -> Option<[i32; 3]> {
    let mut next = pos;
    match direction {
        0 => next[2] = next[2].checked_sub(1)?,
        1 => next[0] = next[0].checked_add(1)?,
        2 => next[2] = next[2].checked_add(1)?,
        3 => next[0] = next[0].checked_sub(1)?,
        _ => return None,
    }
    Some(next)
}

fn tape_at(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Result<Option<[bool; 4]>, String> {
    let state = level.block_state(host, pos).ok_or("tape neighbour chunk unavailable")?;
    let text = host.block_state_string(state).ok_or("tape neighbour state unavailable")?;
    let (name, properties) = text.split_once('[').unwrap_or((&text, ""));
    if name != "minecolonies:blockconstructiontape" {
        return Ok(None);
    }
    let mut result = [false; 4];
    for entry in properties.trim_end_matches(']').split(',') {
        let Some((key, value)) = entry.split_once('=') else { continue };
        if let Some(index) = ["north", "east", "south", "west"].iter().position(|&name| name == key) {
            result[index] = value == "true";
        }
    }
    Ok(Some(result))
}

/// Place construction tape on the first valid ground around saved corners.
pub(crate) fn place(host: &mut dyn ServerHost, level: LevelRef, a: [i32; 3], b: [i32; 3]) -> Result<(), String> {
    let _ = columns(a, b).ok_or("invalid or excessive tape bounds")?;
    let perimeter = placement_perimeter(a, b).ok_or("invalid or excessive tape bounds")?;
    let y = a[1].max(b[1]);
    let height = i32::try_from((i64::from(a[1]) - i64::from(b[1])).abs())
        .map_err(|_| "invalid tape height")?;
    for ([x, z], facing, corner) in perimeter {
        let Some(pos) = first_valid_position(host, level, [x, y, z], height)? else { continue };
        let face = ["north", "east", "south", "west"].iter().position(|&value| value == facing)
            .ok_or("invalid tape direction")?;
        let mut neighbours = [None; 4];
        for (direction, slot) in neighbours.iter_mut().enumerate() {
            let p = neighbour(pos, direction).ok_or("tape neighbour overflow")?;
            *slot = tape_at(host, level, p)?;
        }
        let adjacent = neighbours.map(|value| value.is_some());
        let count = adjacent.iter().filter(|&&present| present).count();
        let stem = if count == 3 {
            let missing = adjacent.iter().position(|&present| !present).ok_or("invalid tape connections")?;
            neighbours[(missing + 2) % 4]
        } else {
            None
        };
        let connected = tape_connections(face, corner, adjacent, stem);
        let fluid = level.fluid_state(host, pos).ok_or("tape fluid unavailable")?;
        let waterlogged = !fluid.is_empty() && fluid.fluid.id(host) == "minecraft:water";
        let text = format!(
            "minecolonies:blockconstructiontape[corner={corner},east={},facing={facing},north={},south={},waterlogged={waterlogged},west={}]",
            connected[1], connected[0], connected[2], connected[3]
        );
        let state = host.block_state_id(&text).ok_or_else(|| format!("unknown tape state {text}"))?;
        if !level.set_block(host, pos, state, mod_api::BlockUpdateFlags::NEIGHBORS | mod_api::BlockUpdateFlags::CLIENTS)
            .map_err(|error| format!("cannot place construction tape: {error:?}"))?
            && level.block_state(host, pos) != Some(state)
        {
            return Err("construction tape placement was refused".into());
        }
    }
    Ok(())
}

fn columns(a: [i32; 3], b: [i32; 3]) -> Option<(Vec<[i32; 2]>, i32, i32)> {
    let x1 = a[0].checked_sub(1)?;
    let x2 = b[0].checked_add(1)?;
    let z1 = a[2].checked_sub(1)?;
    let z2 = b[2].checked_add(1)?;
    let min_y = a[1].min(b[1]).checked_sub(5)?;
    let max_y = a[1].max(b[1]).checked_add(1)?;
    let x_min = x1.min(x2);
    let x_max = x1.max(x2);
    let z_min = z1.min(z2);
    let z_max = z1.max(z2);
    let x_count = i64::from(x_max) - i64::from(x_min) + 1;
    let z_count = i64::from(z_max) - i64::from(z_min) + 1;
    let height = i64::from(max_y) - i64::from(min_y) + 1;
    if (2 * (x_count + z_count) + 4).checked_mul(height)? > 100_000 {
        return None;
    }
    let mut result = Vec::new();
    for x in x_min..=x_max {
        result.push([x, z1]);
        result.push([x, z2]);
    }
    for z in z_min..=z_max {
        result.push([x1, z]);
        result.push([x2, z]);
    }
    result.extend([[x1, z1], [x1, z2], [x2, z1], [x2, z2]]);
    Some((result, min_y, max_y))
}

pub(crate) fn remove(
    host: &mut dyn ServerHost,
    level: LevelRef,
    a: [i32; 3],
    b: [i32; 3],
) -> Result<(), String> {
    let (columns, min_y, max_y) = columns(a, b).ok_or("invalid or excessive tape bounds")?;
    let air = host
        .block_state_id("minecraft:air")
        .ok_or("air state unavailable")?;
    for [x, z] in columns {
        for y in min_y..=max_y {
            let pos = [x, y, z];
            let state = level
                .block_state(host, pos)
                .ok_or("tape chunk unavailable")?;
            let id = host
                .block_state_string(state)
                .ok_or("unknown block state")?;
            if id.split('[').next() == Some("minecolonies:blockconstructiontape") {
                let flags =
                    mod_api::BlockUpdateFlags::NEIGHBORS | mod_api::BlockUpdateFlags::CLIENTS;
                if !matches!(level.set_block(host, pos, air, flags), Ok(true)) {
                    return Err("could not remove construction tape".into());
                }
                break;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tape_setting_defaults_to_enabled_and_respects_java_value() {
        let mut colony = Compound::default();
        assert_eq!(setting_enabled(&colony), Ok(true));
        let entry = |value| Tag::Compound([
            ("key".into(), Tag::String("minecolonies:tape".into())),
            ("value".into(), Tag::Compound([
                ("Data".into(), Tag::Compound([("value".into(), Tag::Byte(value))].into())),
            ].into())),
        ].into());
        colony.insert("townhall_settings".into(), Tag::Compound([
            ("settingslist".into(), Tag::List(vec![entry(0)])),
        ].into()));
        assert_eq!(setting_enabled(&colony), Ok(false));
        colony.insert("townhall_settings".into(), Tag::Compound([
            ("settings".into(), Tag::Compound([
                ("settingslist".into(), Tag::List(vec![entry(1)])),
            ].into())),
        ].into()));
        assert_eq!(setting_enabled(&colony), Ok(true));
    }

    #[test]
    fn placement_perimeter_matches_java_order_and_corners() {
        let cells = placement_perimeter([1, 60, 1], [2, 64, 2]).unwrap();
        assert_eq!(cells.len(), 13);
        assert_eq!(cells[0], ([0, 0], "south", true));
        assert_eq!(cells[1], ([0, 3], "north", true));
        assert_eq!(cells[2], ([0, 0], "east", true));
        assert_eq!(cells[3], ([3, 0], "south", true));
        assert_eq!(cells[12], ([3, 3], "west", true));
        assert!(placement_perimeter([i32::MIN, 0, 0], [0, 1, 1]).is_none());
    }

    #[test]
    fn solid_collision_uses_legacy_bounds_and_ignores_neighbours() {
        let p = [2, 10, 3];
        assert!(!solid_from_collision(p, &[]));
        assert!(solid_from_collision(p, &[[2.0, 10.0, 3.0, 3.0, 11.0, 4.0]]));
        assert!(!solid_from_collision(p, &[[2.0, 10.0, 3.0, 3.0, 10.0625, 4.0]]));
        assert!(solid_from_collision(p, &[[2.4, 10.0, 3.4, 2.6, 11.0, 3.6]]));
        assert!(!solid_from_collision(p, &[[3.0, 10.0, 3.0, 4.0, 11.0, 4.0]]));
    }

    #[test]
    fn tape_state_has_java_connections_and_defaults() {
        let mut block = mod_api::Block::new("minecolonies:blockconstructiontape", "minecraft:oak_fence");
        configure(&mut block);
        for name in ["north", "east", "south", "west", "corner", "waterlogged"] {
            assert!(matches!(block.state_properties.get(name), Some(mod_api::BlockStateProperty::Boolean)));
            assert_eq!(block.default_state.get(name).map(String::as_str), Some("false"));
        }
        assert_eq!(block.default_state.get("facing").map(String::as_str), Some("north"));
    }

    #[test]
    fn tape_connections_follow_java_corner_straight_and_t_rules() {
        assert_eq!(tape_connections(0, true, [false; 4], None), [true, true, false, false]);
        assert_eq!(tape_connections(1, false, [false; 4], None), [true, false, true, false]);
        assert_eq!(tape_connections(0, false, [false, true, false, false], None), [false, true, false, true]);
        assert_eq!(tape_connections(0, false, [true, true, true, false], Some([true, false, true, false])), [true, false, true, false]);
    }

    #[test]
    fn perimeter_and_height_follow_java_expansion() {
        let (coords, min_y, max_y) = columns([2, 60, 3], [4, 64, 5]).unwrap();
        assert_eq!((min_y, max_y), (55, 65));
        assert!(coords.contains(&[1, 2]));
        assert!(coords.contains(&[5, 6]));
        assert!(coords.contains(&[3, 2]));
        assert!(!coords.contains(&[3, 4]));
    }

    #[test]
    fn excessive_and_overflowing_bounds_fail_closed() {
        assert!(columns([i32::MIN, 0, 0], [0, 1, 1]).is_none());
        assert!(columns([0, 0, 0], [1_000_000, 1000, 3]).is_none());
    }

    #[test]
    fn zero_corner_means_java_requires_lazy_recalculation() {
        assert!(!known_corners([0, 0, 0], [2, 64, 3]));
        assert!(!known_corners([2, 64, 3], [0, 0, 0]));
        assert!(known_corners([0, 64, 0], [2, 64, 3]));
    }
}
