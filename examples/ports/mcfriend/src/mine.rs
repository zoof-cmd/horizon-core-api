//! `СвояШахта` staircase and limited expedition execution.
use mod_api::{Compound, Host, HostBlockStates, ServerHost, Tag};
use std::collections::{HashMap, HashSet};

#[path = "mine_route.rs"]
mod route;

pub type Pos = [i32; 3];

/// `СвояШахта.норма`, including the original rounding and level bounds.
pub fn quota(level: i32, last: i32) -> i32 {
    if last <= 1 {
        return 32;
    }
    let level = level.clamp(1, last);
    8 + (24.0 * f64::from(level - 1) / f64::from(last - 1)).round() as i32
}

/// The saved trip retains fields this slice does not yet interpret.
#[derive(Clone)]
pub struct MineTrip {
    tag: Compound,
}

impl MineTrip {
    pub fn new(owner: u128, now: i64, amount: i32, following: bool, has_mine: bool) -> Self {
        let amount = amount.max(1);
        let shares = (0..3)
            .map(|i| amount / 3 + i32::from(i < amount % 3))
            .collect();
        let mut tag = Compound::new();
        tag.insert(
            "owner".into(),
            Tag::IntArray([96, 64, 32, 0].map(|s| (owner >> s) as i32).to_vec()),
        );
        tag.insert("start".into(), Tag::Long(now));
        tag.insert("quota".into(), Tag::Int(amount));
        tag.insert("share".into(), Tag::IntArray(shares));
        tag.insert("got".into(), Tag::IntArray(vec![0; 3]));
        tag.insert("kinds".into(), Tag::IntArray(vec![0; 21]));
        tag.insert(
            "step".into(),
            Tag::String(if has_mine { "ВНИЗ" } else { "МЕСТО" }.into()),
        );
        tag.insert("follow".into(), Tag::Byte(i8::from(following)));
        tag.insert("quit".into(), Tag::String("".into()));
        tag.insert("notBefore".into(), Tag::Long(-1));
        tag.insert("guest".into(), Tag::Byte(0));
        tag.insert("scared".into(), Tag::Int(0));
        tag.insert("upself".into(), Tag::Byte(0));
        Self { tag }
    }

    pub fn load(tag: Compound) -> Self {
        Self { tag }
    }

    pub fn save(&self) -> Compound {
        self.tag.clone()
    }

    pub fn active(&self) -> bool {
        !matches!(self.tag.get(&"step".into()), Some(Tag::String(step)) if step.to_string_lossy() == "ПРИ_ВСТРЕЧЕ")
    }
}

#[derive(Default)]
pub struct MineTrail {
    entrance: Option<Pos>,
    steps: Vec<Pos>,
    floors: HashSet<Pos>,
    own: HashSet<Pos>,
    places: HashSet<Pos>,
}

impl MineTrail {
    /// Read the Java `СвояШахта` fields; derived lookup sets are reconstructed.
    pub fn load(root: &Compound) -> Self {
        let Some(Tag::Compound(tag)) = root.get(&"СвояШахта".into()) else {
            return Self::default();
        };
        let Some(Tag::Long(entry)) = tag.get(&"entry".into()) else {
            return Self::default();
        };
        let mut trail = Self::default();
        trail.entrance = Some(crate::state::unpack(*entry));
        if let Some(Tag::LongArray(steps)) = tag.get(&"steps".into()) {
            for &step in steps {
                let pos = crate::state::unpack(step);
                if let Some((floor, head, above)) = cells(pos) {
                    trail.insert(pos, floor, head, above);
                }
            }
        }
        if trail.steps.is_empty() {
            let _ = trail.add(crate::state::unpack(*entry));
        }
        trail
    }

    /// Update just the trail fields; the trip, floors and unknown fields survive.
    pub fn save(&self, root: &mut Compound) {
        let mut tag = match root.get(&"СвояШахта".into()) {
            Some(Tag::Compound(tag)) => tag.clone(),
            _ => Compound::new(),
        };
        if let Some(entry) = self.entrance {
            tag.insert("entry".into(), Tag::Long(crate::state::pack(entry)));
            tag.insert(
                "steps".into(),
                Tag::LongArray(self.steps.iter().copied().map(crate::state::pack).collect()),
            );
        } else {
            tag.remove(&"entry".into());
            tag.remove(&"steps".into());
        }
        root.insert("СвояШахта".into(), Tag::Compound(tag));
    }

    pub fn establish(&mut self, entrance: Pos) -> bool {
        let Some((floor, head, above)) = cells(entrance) else {
            return false;
        };
        *self = Self::default();
        self.entrance = Some(entrance);
        self.insert(entrance, floor, head, above);
        true
    }

    pub fn add(&mut self, feet: Pos) -> bool {
        if self.entrance.is_none() {
            return false;
        }
        let Some((floor, head, above)) = cells(feet) else {
            return false;
        };
        self.insert(feet, floor, head, above);
        true
    }

    fn insert(&mut self, feet: Pos, floor: Pos, head: Pos, above: Pos) {
        self.steps.push(feet);
        self.places.insert(feet);
        self.floors.insert(floor);
        self.own.extend([feet, head, above]);
    }

    pub fn is_place(&self, pos: Pos) -> bool {
        self.places.contains(&pos)
    }
    pub fn is_floor(&self, pos: Pos) -> bool {
        self.floors.contains(&pos)
    }
    pub fn is_own(&self, pos: Pos) -> bool {
        self.own.contains(&pos)
    }
    pub fn steps(&self) -> &[Pos] {
        &self.steps
    }
}

fn cells([x, y, z]: Pos) -> Option<(Pos, Pos, Pos)> {
    Some((
        [x, y.checked_sub(1)?, z],
        [x, y.checked_add(1)?, z],
        [x, y.checked_add(2)?, z],
    ))
}

#[derive(Default)]
struct Work {
    block: Option<Pos>,
    progress: f64,
    last_navigation: i64,
    search: Option<route::Search>,
}
static WORK: std::sync::Mutex<Option<HashMap<u128, Work>>> = std::sync::Mutex::new(None);

pub fn reset() {
    WORK.lock().unwrap_or_else(|e| e.into_inner()).take();
}

pub fn active(host: &dyn Host, entity: mod_api::EntityRef) -> bool {
    crate::borya::mine_data(host, entity)
        .is_some_and(|tag| matches!(tag.get(&"hcaActive".into()), Some(Tag::Byte(v)) if *v != 0))
}

fn pickaxe(host: &dyn Host, entity: mod_api::EntityRef) -> Option<mod_api::ItemStack> {
    let stack = host.living(entity)?.hand_item(host, mod_api::Hand::Main)?;
    let id = stack.item().id(host);
    matches!(
        id.as_str(),
        "minecraft:wooden_pickaxe"
            | "minecraft:stone_pickaxe"
            | "minecraft:iron_pickaxe"
            | "minecraft:golden_pickaxe"
            | "minecraft:diamond_pickaxe"
            | "minecraft:netherite_pickaxe"
    )
    .then_some(stack)
}

/// Reuse only an actual recorded descending staircase, never reconstruct one
/// from a malformed or incomplete entry.
fn resume_start(mine: &Compound, current: Pos) -> Result<Option<(Pos, [i32; 2])>, String> {
    if let Some(Tag::Compound(trip)) = mine.get(&"trip".into()) {
        if MineTrip::load(trip.clone()).active() {
            return Err("Предыдущий поход ещё не завершён".into());
        }
    }
    let Some(Tag::Long(entry)) = mine.get(&"entry".into()) else {
        return if mine.contains_key(&"steps".into()) || mine.contains_key(&"trip".into()) {
            Err("Неполное состояние шахты".into())
        } else {
            Ok(None)
        };
    };
    let entrance = crate::state::unpack(*entry);
    let dx = f64::from(entrance[0]) - f64::from(current[0]);
    let dz = f64::from(entrance[2]) - f64::from(current[2]);
    if dx.hypot(dz) > 200.0 {
        return Err("Вход в шахту слишком далеко".into());
    }
    let Some(Tag::LongArray(steps)) = mine.get(&"steps".into()) else {
        return Err("Нет сохранённых ступеней шахты".into());
    };
    if steps.len() < 2 || steps.first().copied() != Some(*entry) {
        return Err("Недостаточно сохранённых ступеней шахты".into());
    }
    let previous = crate::state::unpack(steps[steps.len() - 2]);
    let last = crate::state::unpack(steps[steps.len() - 1]);
    let dx = last[0].checked_sub(previous[0]).ok_or("Неверная ступень")?;
    let dz = last[2].checked_sub(previous[2]).ok_or("Неверная ступень")?;
    if !matches!([dx, dz], [0, 1] | [0, -1] | [1, 0] | [-1, 0])
        || !matches!(last[1].checked_sub(previous[1]), Some(-1 | 0))
    {
        return Err("Неподдерживаемая последняя ступень".into());
    }
    Ok(Some((last, [dx, dz])))
}

/// Begin through WheelPick, using the same saved trip envelope as СвояШахта.
pub fn request(
    host: &mut dyn ServerHost,
    player: mod_api::PlayerRef,
    entity: mod_api::EntityRef,
) -> Result<(), String> {
    if !crate::skills::MineProgress::taken("сам") {
        return Err("Навык самостоятельной шахты не открыт".into());
    }
    if active(host, entity) {
        return Err("Боря уже копает".into());
    }
    if pickaxe(host, entity).is_none() {
        return Err("Боре нужна кирка в руке".into());
    }
    let level = entity.level(host).ok_or("Нет мира")?;
    if player.entity().level(host) != Some(level) {
        return Err("Другой мир".into());
    }
    let now = level.game_time(host).ok_or("Нет времени мира")?;
    let current = entity
        .position(host)
        .ok_or("Нет позиции Бори")?
        .map(|v| v.floor() as i32);
    let mut root = Compound::new();
    let mut resume = None;
    if let Some(old) = crate::borya::mine_data(host, entity) {
        resume = resume_start(&old, current)?;
        root.insert("СвояШахта".into(), Tag::Compound(old));
    }
    let (start, direction) = resume.unwrap_or((current, [0, 0]));
    if resume.is_none() {
        let mut trail = MineTrail::default();
        if !trail.establish(start) {
            return Err("Неверный вход".into());
        }
        trail.save(&mut root);
    }
    let Some(Tag::Compound(mine)) = root.get_mut(&"СвояШахта".into()) else {
        return Err("Нет состояния шахты".into());
    };
    let trip = MineTrip::new(
        player.uuid(),
        now,
        quota(
            crate::skills::MineProgress::level(),
            crate::skills::MineProgress::LAST as i32,
        ),
        crate::borya::follows(host, entity),
        true,
    );
    mine.insert("trip".into(), Tag::Compound(trip.save()));
    mine.insert("hcaActive".into(), Tag::Byte(1));
    mine.insert("hcaStart".into(), Tag::IntArray(start.to_vec()));
    mine.insert("hcaDirection".into(), Tag::IntArray(direction.to_vec()));
    mine.insert("hcaStep".into(), Tag::Int(0));
    mine.insert("hcaLayer".into(), Tag::Int(-1));
    mine.remove(&"hcaPath".into());
    mine.insert("hcaDug".into(), Tag::Int(0));
    mine.insert("hcaResume".into(), Tag::Byte(i8::from(resume.is_some())));
    crate::borya::set_mine_data(host, entity, mine.clone())?;
    if let Some(uuid) = entity.uuid(host) {
        if let Some(work) = WORK.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
            work.remove(&uuid);
        }
    }
    crate::talk::mine_solo_go(host, player);
    Ok(())
}

fn ore_weight(name: &str) -> Option<i32> {
    match name {
        "minecraft:coal_ore" | "minecraft:deepslate_coal_ore" => Some(1),
        "minecraft:iron_ore"
        | "minecraft:deepslate_iron_ore"
        | "minecraft:redstone_ore"
        | "minecraft:deepslate_redstone_ore" => Some(2),
        "minecraft:lapis_ore"
        | "minecraft:deepslate_lapis_ore"
        | "minecraft:gold_ore"
        | "minecraft:deepslate_gold_ore" => Some(3),
        "minecraft:diamond_ore"
        | "minecraft:deepslate_diamond_ore"
        | "minecraft:emerald_ore"
        | "minecraft:deepslate_emerald_ore" => Some(6),
        _ => None,
    }
}

fn allowed_stone(name: &str) -> bool {
    matches!(
        name,
        "minecraft:stone"
            | "minecraft:deepslate"
            | "minecraft:granite"
            | "minecraft:diorite"
            | "minecraft:andesite"
            | "minecraft:tuff"
    )
}

fn safe_block(host: &mut dyn ServerHost, level: mod_api::LevelRef, pos: Pos) -> Option<bool> {
    if !level.is_loaded(host, pos) {
        return None;
    }
    if !level.structures_at(host, pos)?.is_empty() {
        return Some(false);
    }
    let placed = crate::state::read(host, crate::state::PLACED).ok()?;
    if !crate::state::nearby(&placed, pos, 1, 1).is_empty() {
        return Some(false);
    }
    for dx in -3i32..=3 {
        for dy in -3i32..=3 {
            for dz in -3i32..=3 {
                let p = [
                    pos[0].checked_add(dx)?,
                    pos[1].checked_add(dy)?,
                    pos[2].checked_add(dz)?,
                ];
                if !level.is_loaded(host, p) {
                    return None;
                }
                let value = host.block_state_string(level.block_state(host, p)?)?;
                let name = value.split('[').next()?;
                if matches!(name, "minecraft:lava" | "minecraft:water")
                    || value.contains("waterlogged=true")
                {
                    return Some(false);
                }
            }
        }
    }
    Some(true)
}

// The pinned SDK does not expose all of Terrain, Heat and the support-shape
// query. Reject unknown materials, fluids, unsupported floors and falling
// columns rather than permitting a potentially unsafe route.
fn route_column(
    host: &mut dyn ServerHost,
    level: mod_api::LevelRef,
    trail: &MineTrail,
    tool: &mod_api::ItemStack,
    feet: Pos,
    height: u8,
) -> Option<i32> {
    let mut cost = 0i32;
    for layer in 0..i32::from(height) {
        let pos = [feet[0], feet[1].checked_add(layer)?, feet[2]];
        if trail.is_floor(pos) || safe_block(host, level, pos) != Some(true) {
            return None;
        }
        let state = level.block_state(host, pos)?;
        let value = host.block_state_string(state)?;
        let name = value.split('[').next()?;
        if matches!(
            name,
            "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air"
        ) {
            cost += 30;
        } else {
            if !(allowed_stone(name) || ore_weight(name).is_some())
                || host.block_states().is_correct_tool_for_drops(state, tool) != Some(true)
            {
                return None;
            }
            let hardness = host.block_states().destroy_speed(state)?;
            if !hardness.is_finite() || hardness < 0.0 {
                return None;
            }
            cost = cost.saturating_add(6 + (hardness * 8.0) as i32);
        }
    }
    let floor = [feet[0], feet[1].checked_sub(1)?, feet[2]];
    if !level.is_loaded(host, floor) || trail.is_own(floor) {
        return None;
    }
    let floor_state = level.block_state(host, floor)?;
    let floor_name = host.block_state_string(floor_state)?;
    let floor_name = floor_name.split('[').next()?;
    if !allowed_stone(floor_name) && ore_weight(floor_name).is_none() {
        return None;
    }
    let above = [feet[0], feet[1].checked_add(i32::from(height))?, feet[2]];
    if !level.is_loaded(host, above) {
        return None;
    }
    let above_state = level.block_state(host, above)?;
    let above_name = host.block_state_string(above_state)?;
    let above_name = above_name.split('[').next()?;
    if matches!(
        above_name,
        "minecraft:sand" | "minecraft:red_sand" | "minecraft:gravel"
    ) || above_name.ends_with("_concrete_powder")
    {
        return None;
    }
    Some(cost)
}

fn danger_cost(mine: &Compound, start: Pos, pos: Pos) -> Option<i32> {
    let Some(Tag::LongArray(danger)) = mine.get(&"danger".into()) else {
        return Some(0);
    };
    let mut cost = 0i32;
    for packed in danger {
        let threat = crate::state::unpack(*packed);
        let distance = |point: Pos| {
            (0..3)
                .map(|i| {
                    let diff = f64::from(point[i]) - f64::from(threat[i]);
                    diff * diff
                })
                .sum::<f64>()
        };
        let d = distance(pos);
        if d < 36.0 && d <= distance(start) {
            return None;
        }
        if d < 196.0 {
            cost = cost.saturating_add(150);
        }
    }
    Some(cost)
}

fn stop(host: &mut dyn ServerHost, entity: mod_api::EntityRef, mut mine: Compound, reason: &str) {
    mine.insert("hcaActive".into(), Tag::Byte(0));
    if let Some(Tag::Compound(trip)) = mine.get_mut(&"trip".into()) {
        trip.insert("quit".into(), Tag::String(reason.into()));
        trip.insert("step".into(), Tag::String("ПРИ_ВСТРЕЧЕ".into()));
    }
    if let Err(error) = crate::borya::set_mine_data(host, entity, mine) {
        eprintln!("mcfriend: mine save: {error}");
    }
}

/// Process one remembered staircase cell. This limited slice never deletes
/// placed blocks, structures, block entities, fluids or unsupported block types.
pub fn tick(host: &mut dyn ServerHost, entity: mod_api::EntityRef, uuid: u128) -> bool {
    let Some(mut mine) = crate::borya::mine_data(host, entity) else {
        return false;
    };
    if !matches!(mine.get(&"hcaActive".into()), Some(Tag::Byte(v)) if *v != 0) {
        return false;
    }
    let (
        Some(Tag::IntArray(start)),
        Some(Tag::IntArray(direction)),
        Some(Tag::Int(step)),
        Some(Tag::Int(layer)),
    ) = (
        mine.get(&"hcaStart".into()),
        mine.get(&"hcaDirection".into()),
        mine.get(&"hcaStep".into()),
        mine.get(&"hcaLayer".into()),
    )
    else {
        stop(host, entity, mine, "неверное состояние");
        return false;
    };
    if start.len() != 3
        || direction.len() != 2
        || !matches!(
            direction.as_slice(),
            [0, 0] | [0, 1] | [0, -1] | [1, 0] | [-1, 0]
        )
        || *step < 0
        || !(-1..=2).contains(layer)
    {
        stop(host, entity, mine, "неверная трасса");
        return false;
    }
    if matches!(mine.get(&"hcaResume".into()), Some(Tag::Byte(v)) if *v != 0) {
        let Some(pos) = entity.position(host) else {
            return true;
        };
        let distance = (0..3)
            .map(|i| (pos[i] - (f64::from(start[i]) + if i == 1 { 0.0 } else { 0.5 })).powi(2))
            .sum::<f64>();
        if distance > 2.25 {
            if let Some(mob) = host.mob(entity) {
                let _ = mob.move_to(
                    host,
                    [
                        f64::from(start[0]) + 0.5,
                        f64::from(start[1]),
                        f64::from(start[2]) + 0.5,
                    ],
                    1.0,
                );
            }
            return true;
        }
        mine.insert("hcaResume".into(), Tag::Byte(0));
        if let Err(error) = crate::borya::set_mine_data(host, entity, mine) {
            eprintln!("mcfriend: mine save: {error}");
        }
        return true;
    }
    let (step, layer) = (*step, *layer);
    let Some(level) = entity.level(host) else {
        return true;
    };
    let mut root = Compound::new();
    root.insert("СвояШахта".into(), Tag::Compound(mine.clone()));
    let trail = MineTrail::load(&root);
    let Some(&bottom) = trail.steps().last() else {
        stop(host, entity, mine, "нет ступеней шахты");
        return false;
    };
    if !mine.contains_key(&"hcaPath".into()) {
        let Some(tool) = pickaxe(host, entity) else {
            stop(host, entity, mine, "нет кирки");
            return false;
        };
        let side = trail
            .steps()
            .iter()
            .rev()
            .nth(1)
            .and_then(|&p| route::side(p, bottom));
        let mut guard = WORK.lock().unwrap_or_else(|e| e.into_inner());
        let work = guard
            .get_or_insert_with(HashMap::new)
            .entry(uuid)
            .or_default();
        let search = work
            .search
            .get_or_insert_with(|| route::Search::new(bottom, side, -58));
        search.advance(
            16,
            |p, h| route_column(host, level, &trail, &tool, p, h),
            |p| danger_cost(&mine, bottom, p),
        );
        let Some(result) = search.result().cloned() else {
            return true;
        };
        work.search = None;
        let Some(path) = result.filter(|p| !p.is_empty()) else {
            stop(host, entity, mine, "трассу проложить не удалось");
            return false;
        };
        mine.insert(
            "hcaPath".into(),
            Tag::LongArray(path.into_iter().map(crate::state::pack).collect()),
        );
        mine.insert("hcaLayer".into(), Tag::Int(-1));
        if let Err(error) = crate::borya::set_mine_data(host, entity, mine) {
            eprintln!("mcfriend: mine save: {error}");
        }
        return true;
    }
    let Some(Tag::LongArray(path)) = mine.get(&"hcaPath".into()) else {
        stop(host, entity, mine, "неверная трасса");
        return false;
    };
    let Some(&packed) = path.first() else {
        stop(host, entity, mine, "трасса пройдена");
        return false;
    };
    let feet = crate::state::unpack(packed);
    if route::side(bottom, feet).is_none()
        || !matches!(feet[1].checked_sub(bottom[1]), Some(-1 | 0))
    {
        stop(host, entity, mine, "неверная следующая ступень");
        return false;
    }
    let height = if feet[1] == bottom[1] { 2 } else { 3 };
    if layer >= i32::from(height) {
        stop(host, entity, mine, "неверный слой ступени");
        return false;
    }
    if layer == -1 {
        let Some(tool) = pickaxe(host, entity) else {
            stop(host, entity, mine, "нет кирки");
            return false;
        };
        if danger_cost(&mine, bottom, feet).is_none()
            || route_column(host, level, &trail, &tool, feet, height).is_none()
        {
            stop(host, entity, mine, "трасса стала опасной");
            return false;
        }
        let highest = if feet[1] == bottom[1] { 1 } else { 2 };
        mine.insert("hcaLayer".into(), Tag::Int(highest));
        if let Err(error) = crate::borya::set_mine_data(host, entity, mine) {
            eprintln!("mcfriend: mine save: {error}");
        }
        return true;
    }
    let Some(y) = feet[1].checked_add(layer) else {
        stop(host, entity, mine, "неверная высота");
        return false;
    };
    let [x, _, z] = feet;
    let target = [x, y, z];
    if trail.is_floor(target) {
        stop(host, entity, mine, "ступень пересекает сохранённый пол");
        return false;
    }
    if !level.is_loaded(host, target) {
        return true;
    }
    let Some(state) = level.block_state(host, target) else {
        return true;
    };
    let Some(value) = host.block_state_string(state) else {
        return true;
    };
    let name = value.split('[').next().unwrap_or("");
    let air = matches!(
        name,
        "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air"
    );
    let ore = ore_weight(name);
    if !air && !allowed_stone(name) && ore.is_none() {
        stop(host, entity, mine, "неподдерживаемый блок");
        return false;
    }
    if layer == 0 {
        let Some(floor_y) = y.checked_sub(1) else {
            stop(host, entity, mine, "нет пола");
            return false;
        };
        let floor = [x, floor_y, z];
        if !level.is_loaded(host, floor) {
            return true;
        }
        let Some(floor_state) = level.block_state(host, floor) else {
            return true;
        };
        let Some(floor_value) = host.block_state_string(floor_state) else {
            return true;
        };
        let floor_name = floor_value.split('[').next().unwrap_or("");
        if !allowed_stone(floor_name) && ore_weight(floor_name).is_none() {
            stop(host, entity, mine, "нет известного прочного пола");
            return false;
        }
    }
    let Some(mob) = host.mob(entity) else {
        return true;
    };
    let Some(now) = level.game_time(host) else {
        return true;
    };
    let Some(pos) = entity.position(host) else {
        return true;
    };
    let distance = (0..3)
        .map(|i| (pos[i] - (f64::from(target[i]) + 0.5)).powi(2))
        .sum::<f64>();
    let mut guard = WORK.lock().unwrap_or_else(|e| e.into_inner());
    let work = guard
        .get_or_insert_with(HashMap::new)
        .entry(uuid)
        .or_default();
    if distance > 3.2 * 3.2 {
        if now.saturating_sub(work.last_navigation) >= 10 {
            let _ = mob.move_to(
                host,
                [f64::from(x) + 0.5, f64::from(y), f64::from(z) + 0.5],
                1.0,
            );
            work.last_navigation = now;
        }
        return true;
    }
    if !air {
        let Some(tool) = pickaxe(host, entity) else {
            stop(host, entity, mine, "нет кирки");
            return false;
        };
        if host.block_states().is_correct_tool_for_drops(state, &tool) != Some(true) {
            stop(host, entity, mine, "нужна другая кирка");
            return false;
        }
        if work.block != Some(target) {
            match safe_block(host, level, target) {
                Some(true) => {
                    work.block = Some(target);
                    work.progress = 0.0;
                }
                Some(false) => {
                    stop(host, entity, mine, "опасный блок");
                    return false;
                }
                None => return true,
            }
        }
        let Some(hardness) = host.block_states().destroy_speed(state) else {
            return true;
        };
        let Some(speed) = level.block_break_speed(host, target, Some(&tool)) else {
            return true;
        };
        work.progress += 1.0
            / crate::wood::break_ticks(hardness as f64, speed as f64, 0.0, 1.0, true, true)
                .max(1.0);
        let _ = level.set_break_progress(
            host,
            entity.id() as i32,
            target,
            (work.progress * 10.0).min(9.0) as i32,
        );
        if work.progress < 1.0 {
            return true;
        }
        if danger_cost(&mine, bottom, feet).is_none()
            || route_column(host, level, &trail, &tool, feet, height).is_none()
        {
            stop(host, entity, mine, "трасса стала опасной");
            return false;
        }
        let _ = level.set_break_progress(host, entity.id() as i32, target, -1);
        let Ok(Some(_)) = level.destroy_block(host, target, ore.is_some(), Some(&tool), false)
        else {
            return true;
        };
        let dug = match mine.get(&"hcaDug".into()) {
            Some(Tag::Int(n)) => *n,
            _ => 0,
        };
        mine.insert("hcaDug".into(), Tag::Int(dug.saturating_add(1)));
        if let Some(weight) = ore {
            crate::skills::MineProgress::add_xp(weight);
        }
        work.block = None;
        work.progress = 0.0;
    }
    if layer > 0 {
        mine.insert("hcaLayer".into(), Tag::Int(layer - 1));
    } else {
        let feet = [x, y, z];
        let mut root = Compound::new();
        root.insert("СвояШахта".into(), Tag::Compound(mine));
        let mut trail = MineTrail::load(&root);
        let _ = trail.add(feet);
        trail.save(&mut root);
        let Some(Tag::Compound(updated)) = root.remove(&"СвояШахта".into()) else {
            return true;
        };
        mine = updated;
        mine.insert("hcaStep".into(), Tag::Int(step.saturating_add(1)));
        mine.insert("hcaLayer".into(), Tag::Int(-1));
        if let Some(Tag::LongArray(path)) = mine.get_mut(&"hcaPath".into()) {
            path.remove(0);
        }
        if step == 2 && matches!(mine.get(&"hcaDug".into()), Some(Tag::Int(n)) if *n > 0) {
            println!("mcfriend_mine_dug");
        }
        if matches!(mine.get(&"hcaPath".into()), Some(Tag::LongArray(path)) if path.is_empty()) {
            stop(host, entity, mine, "трасса пройдена");
            return false;
        }
    }
    if let Err(error) = crate::borya::set_mine_data(host, entity, mine) {
        eprintln!("mcfriend: mine save: {error}");
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resume_uses_recorded_bottom_and_direction_without_replacing_trail() {
        let mut trail = MineTrail::default();
        assert!(trail.establish([2, 50, 3]));
        assert!(trail.add([3, 49, 3]));
        assert!(trail.add([4, 48, 3]));
        let mut root = Compound::new();
        trail.save(&mut root);
        let Some(Tag::Compound(mine)) = root.get(&"СвояШахта".into()) else {
            panic!("no mine")
        };
        assert_eq!(
            resume_start(mine, [2, 50, 3]).unwrap(),
            Some(([4, 48, 3], [1, 0]))
        );
        assert!(resume_start(mine, [500, 50, 3]).is_err());
        assert_eq!(MineTrail::load(&root).steps(), trail.steps());
    }

    #[test]
    fn resume_refuses_incomplete_or_active_mines() {
        let mut mine = Compound::new();
        mine.insert("entry".into(), Tag::Long(crate::state::pack([0, 50, 0])));
        assert!(resume_start(&mine, [0, 50, 0]).is_err());
        mine.insert(
            "steps".into(),
            Tag::LongArray(vec![
                crate::state::pack([0, 50, 0]),
                crate::state::pack([0, 49, 1]),
            ]),
        );
        mine.insert(
            "trip".into(),
            Tag::Compound(MineTrip::new(1, 0, 8, false, true).save()),
        );
        assert!(resume_start(&mine, [0, 50, 0]).is_err());
    }

    #[test]
    fn quota_matches_original_boundaries_and_rounding() {
        assert_eq!(quota(0, 10), 8);
        assert_eq!(quota(10, 10), 32);
        assert_eq!(quota(5, 10), 19);
        assert_eq!(quota(1, 1), 32);
    }

    #[test]
    fn trip_distributes_quota_and_preserves_unknown_fields() {
        let trip = MineTrip::new(0x1234, 55, 8, true, false);
        let mut tag = trip.save();
        assert_eq!(
            tag.get(&"share".into()),
            Some(&Tag::IntArray(vec![3, 3, 2]))
        );
        assert_eq!(tag.get(&"step".into()), Some(&Tag::String("МЕСТО".into())));
        tag.insert("future".into(), Tag::Int(42));
        let trip = MineTrip::load(tag.clone());
        assert!(trip.active());
        assert_eq!(trip.save(), tag);
    }

    #[test]
    fn trail_round_trips_without_erasing_existing_trip() {
        let mut root = Compound::new();
        let mut other = Compound::new();
        other.insert(
            "trip".into(),
            Tag::Compound(MineTrip::new(9, 0, 8, false, false).save()),
        );
        root.insert("СвояШахта".into(), Tag::Compound(other));
        let mut original = MineTrail::default();
        assert!(original.establish([-2, 60, 3]));
        assert!(original.add([-1, 59, 3]));
        original.save(&mut root);
        let restored = MineTrail::load(&root);
        assert_eq!(restored.steps(), original.steps());
        assert!(restored.is_floor([-1, 58, 3]));
        assert!(
            matches!(root.get(&"СвояШахта".into()), Some(Tag::Compound(tag)) if tag.contains_key(&"trip".into()))
        );
    }
    #[test]
    fn tracks_feet_floor_and_three_tall_tunnel() {
        let mut mine = MineTrail::default();
        assert!(!mine.add([0, 50, 0]));
        assert!(mine.establish([2, 50, 3]));
        assert!(mine.add([3, 49, 3]));
        assert_eq!(mine.steps(), &[[2, 50, 3], [3, 49, 3]]);
        assert!(mine.is_floor([3, 48, 3]));
        assert!(mine.is_place([3, 49, 3]));
        assert!(mine.is_own([3, 51, 3]));
        assert!(!mine.is_own([3, 48, 3]));
    }

    #[test]
    fn rejects_overflow_without_destroying_existing_mine() {
        let mut mine = MineTrail::default();
        assert!(mine.establish([0, 60, 0]));
        assert!(!mine.establish([0, i32::MAX, 0]));
        assert!(!mine.add([0, i32::MIN, 0]));
        assert_eq!(mine.steps(), &[[0, 60, 0]]);
    }
}
