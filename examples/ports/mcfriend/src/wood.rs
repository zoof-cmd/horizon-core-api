//! Pure parts of wood/Axes and the persistent wood/Request envelope.
// TODO(Fork): crates/horizon-mod-vocab/src/host/levels.rs::level_destroy_block
// — нет параметра breaker (источник GameEvent, THIS_ENTITY в луте).
use mod_api::{Compound, HostBlockStates, Tag};
use std::collections::{HashMap, VecDeque};

/// Chops.java tracks the player's recent tree breaks, not Borya's break delay.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chop {
    pub when: i64,
    pub pos: [i32; 3],
    pub species: String,
    pub axe: i32,
}

#[derive(Default)]
pub struct ChopHistory {
    entries: HashMap<u128, VecDeque<Chop>>,
    species: HashMap<u128, VecDeque<String>>,
    series: HashMap<u128, i64>,
}
impl ChopHistory {
    pub fn record(&mut self, player: u128, chop: Chop) {
        let entries = self.entries.entry(player).or_default();
        if entries
            .front()
            .is_none_or(|last| chop.when.saturating_sub(last.when) > 600)
        {
            self.series.insert(player, chop.when);
        }
        let species = self.species.entry(player).or_default();
        if species.front() != Some(&chop.species) {
            species.retain(|name| name != &chop.species);
            species.push_front(chop.species.clone());
            species.truncate(5);
        }
        entries.push_front(chop);
        entries.truncate(40);
    }

    pub fn last(&self, player: u128) -> Option<&Chop> {
        self.entries.get(&player)?.front()
    }
    pub fn entries(&self, player: u128) -> Vec<&Chop> {
        self.entries
            .get(&player)
            .map_or_else(Vec::new, |items| items.iter().collect())
    }
    pub fn species(&self, player: u128) -> Vec<&str> {
        self.species
            .get(&player)
            .map_or_else(Vec::new, |items| items.iter().map(String::as_str).collect())
    }
    pub fn series(&self, player: u128) -> Option<i64> {
        self.series.get(&player).copied()
    }
    pub fn forget(&mut self, player: u128) {
        self.entries.remove(&player);
        self.series.remove(&player);
    }

    pub fn load(tag: &Compound) -> Self {
        let mut history = Self::default();
        let Some(Tag::List(players)) = tag.get(&"players".into()) else {
            return history;
        };
        for player in players {
            let Tag::Compound(player) = player else {
                continue;
            };
            let Some(Tag::IntArray(id)) = player.get(&"id".into()) else {
                continue;
            };
            if id.len() != 4 {
                continue;
            }
            let uuid = id
                .iter()
                .fold(0u128, |uuid, part| (uuid << 32) | *part as u32 as u128);
            if let Some(Tag::Long(series)) = player.get(&"series".into()) {
                history.series.insert(uuid, *series);
            }
            if let Some(Tag::List(values)) = player.get(&"species".into()) {
                let names = values
                    .iter()
                    .filter_map(|value| match value {
                        Tag::String(name) => name.to_string().ok(),
                        _ => None,
                    })
                    .take(5)
                    .collect();
                history.species.insert(uuid, names);
            }
            if let Some(Tag::List(values)) = player.get(&"entries".into()) {
                let entries = values
                    .iter()
                    .filter_map(|value| {
                        let Tag::Compound(value) = value else {
                            return None;
                        };
                        let (
                            Some(Tag::Long(when)),
                            Some(Tag::IntArray(pos)),
                            Some(Tag::String(species)),
                            Some(Tag::Int(axe)),
                        ) = (
                            value.get(&"when".into()),
                            value.get(&"pos".into()),
                            value.get(&"species".into()),
                            value.get(&"axe".into()),
                        )
                        else {
                            return None;
                        };
                        if pos.len() != 3 {
                            return None;
                        }
                        Some(Chop {
                            when: *when,
                            pos: [pos[0], pos[1], pos[2]],
                            species: species.to_string().ok()?,
                            axe: *axe,
                        })
                    })
                    .take(40)
                    .collect();
                history.entries.insert(uuid, entries);
            }
        }
        history
    }

    pub fn save(&self) -> Compound {
        let mut players = Vec::new();
        let ids: std::collections::BTreeSet<_> = self
            .entries
            .keys()
            .chain(self.series.keys())
            .chain(self.species.keys())
            .copied()
            .collect();
        for id in ids {
            let mut player = Compound::new();
            player.insert(
                "id".into(),
                Tag::IntArray([96, 64, 32, 0].map(|shift| (id >> shift) as i32).to_vec()),
            );
            if let Some(series) = self.series.get(&id) {
                player.insert("series".into(), Tag::Long(*series));
            }
            if let Some(species) = self.species.get(&id) {
                player.insert(
                    "species".into(),
                    Tag::List(
                        species
                            .iter()
                            .map(|name| Tag::String(name.as_str().into()))
                            .collect(),
                    ),
                );
            }
            if let Some(entries) = self.entries.get(&id) {
                player.insert(
                    "entries".into(),
                    Tag::List(
                        entries
                            .iter()
                            .map(|entry| {
                                let mut tag = Compound::new();
                                tag.insert("when".into(), Tag::Long(entry.when));
                                tag.insert("pos".into(), Tag::IntArray(entry.pos.to_vec()));
                                tag.insert(
                                    "species".into(),
                                    Tag::String(entry.species.as_str().into()),
                                );
                                tag.insert("axe".into(), Tag::Int(entry.axe));
                                Tag::Compound(tag)
                            })
                            .collect(),
                    ),
                );
            }
            players.push(Tag::Compound(player));
        }
        let mut tag = Compound::new();
        tag.insert("players".into(), Tag::List(players));
        tag
    }
}

/// Reads must refuse unloaded positions instead of treating them as air.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TreeCell {
    Log(u32),
    LiveLeaves,
    Sapling,
    Torch,
    Other,
    Unloaded,
}
pub trait TreeView {
    fn cell(&self, pos: [i32; 3]) -> TreeCell;
    fn placed(&self, pos: [i32; 3]) -> bool;
    fn grown(&self, pos: [i32; 3]) -> bool;
    /// Original Trees also checks the canopy, structures and nearby hives.
    /// None means this protection cannot be established; never chop then.
    fn protections_clear(&self, logs: &[[i32; 3]]) -> Option<bool>;
}
#[derive(Debug, PartialEq, Eq)]
pub struct Tree {
    pub logs: Vec<[i32; 3]>,
    pub grown_by_player: bool,
}
pub fn inspect_tree(
    view: &impl TreeView,
    start: [i32; 3],
    started: bool,
) -> Result<Tree, &'static str> {
    use std::collections::{HashSet, VecDeque};
    let TreeCell::Log(species) = view.cell(start) else {
        return Err("not a log");
    };
    let mut seen = HashSet::from([start]);
    let mut queue = VecDeque::from([start]);
    let mut logs = Vec::new();
    while let Some(pos) = queue.pop_front() {
        logs.push(pos);
        if logs.len() > 400 {
            return Err("more than 400 logs");
        }
        for dx in -1i32..=1 {
            for dy in -1i32..=1 {
                for dz in -1i32..=1 {
                    let Some(x) = pos[0].checked_add(dx) else {
                        continue;
                    };
                    let Some(y) = pos[1].checked_add(dy) else {
                        continue;
                    };
                    let Some(z) = pos[2].checked_add(dz) else {
                        continue;
                    };
                    let next = [x, y, z];
                    if (i64::from(x) - i64::from(start[0])).abs() > 12
                        || (i64::from(z) - i64::from(start[2])).abs() > 12
                        || !seen.insert(next)
                    {
                        continue;
                    }
                    match view.cell(next) {
                        TreeCell::Unloaded => return Err("unloaded search block"),
                        TreeCell::Log(found) if found == species => queue.push_back(next),
                        _ => {}
                    }
                }
            }
        }
    }
    logs.sort_by_key(|p| (p[1], p[0], p[2]));
    let mut grown = false;
    let mut leaves = 0;
    for &pos in &logs {
        if view.placed(pos) {
            return Err("player-placed log");
        }
        grown |= view.grown(pos);
        for delta in [
            [1, 0, 0],
            [-1, 0, 0],
            [0, 1, 0],
            [0, -1, 0],
            [0, 0, 1],
            [0, 0, -1],
        ] {
            let Some(x) = pos[0].checked_add(delta[0]) else {
                return Err("position overflow");
            };
            let Some(y) = pos[1].checked_add(delta[1]) else {
                return Err("position overflow");
            };
            let Some(z) = pos[2].checked_add(delta[2]) else {
                return Err("position overflow");
            };
            let adjacent = [x, y, z];
            let cell = view.cell(adjacent);
            if cell == TreeCell::Unloaded {
                return Err("unloaded adjacent block");
            }
            if view.placed(adjacent) && !matches!(cell, TreeCell::Sapling | TreeCell::Torch) {
                return Err("player block beside tree");
            }
            if cell == TreeCell::LiveLeaves {
                leaves += 1;
            }
        }
    }
    if leaves < 4 && !started {
        return Err("too few live leaves");
    }
    if view.protections_clear(&logs) != Some(true) {
        return Err("tree protection unresolved or denied");
    }
    Ok(Tree {
        logs,
        grown_by_player: grown,
    })
}

struct LiveTreeView<'a> {
    host: &'a dyn mod_api::ServerHost,
    level: mod_api::LevelRef,
    species: String,
    placed: std::collections::HashSet<i64>,
}

impl LiveTreeView<'_> {
    fn block(&self, pos: [i32; 3]) -> Option<(String, mod_api::BlockKey)> {
        if !self.level.is_loaded(self.host, pos) {
            return None;
        }
        let state = self.level.block_state(self.host, pos)?;
        let value = self.host.block_state_string(state)?;
        let name = value.split('[').next()?;
        let key = self.host.block_key(name)?;
        Some((value, key))
    }
}

impl TreeView for LiveTreeView<'_> {
    fn cell(&self, pos: [i32; 3]) -> TreeCell {
        let Some((value, key)) = self.block(pos) else {
            return TreeCell::Unloaded;
        };
        let name = value.split('[').next().unwrap_or("");
        match self.host.block_in_tag(key, "minecraft:logs") {
            Some(true) => return TreeCell::Log(if name == self.species { 1 } else { 2 }),
            None => return TreeCell::Unloaded,
            _ => {}
        }
        if self.host.block_in_tag(key, "minecraft:leaves") == Some(true)
            && value.split_once('[').is_some_and(|(_, props)| {
                props
                    .trim_end_matches(']')
                    .split(',')
                    .any(|p| p == "persistent=false")
            })
        {
            return TreeCell::LiveLeaves;
        }
        if self.host.block_in_tag(key, "minecraft:saplings") == Some(true) {
            return TreeCell::Sapling;
        }
        if matches!(
            name,
            "minecraft:torch"
                | "minecraft:wall_torch"
                | "minecraft:soul_torch"
                | "minecraft:soul_wall_torch"
        ) {
            return TreeCell::Torch;
        }
        TreeCell::Other
    }
    fn placed(&self, pos: [i32; 3]) -> bool {
        self.placed.contains(&crate::state::pack(pos))
    }
    fn grown(&self, _: [i32; 3]) -> bool {
        // TODO(Fork): track sapling growth in Placed, including non-player growth.
        false
    }
    fn protections_clear(&self, logs: &[[i32; 3]]) -> Option<bool> {
        let first = *logs.first()?;
        let (mut min, mut max) = (first, first);
        for &p in logs {
            for i in 0..3 {
                min[i] = min[i].min(p[i]);
                max[i] = max[i].max(p[i]);
            }
            // Conservatively protect an entire generated structure, not only adjacent pieces.
            if !self.level.structures_at(self.host, p)?.is_empty() {
                return Some(false);
            }
        }
        for &packed in &self.placed {
            let p = crate::state::unpack(packed);
            if (0..3).all(|i| {
                i64::from(p[i]) >= i64::from(min[i]) - 7 && i64::from(p[i]) <= i64::from(max[i]) + 7
            }) {
                return Some(false);
            }
        }
        for x in min[0].checked_sub(6)?..=max[0].checked_add(6)? {
            for y in min[1].checked_sub(1)?..=max[1].checked_add(4)? {
                for z in min[2].checked_sub(6)?..=max[2].checked_add(6)? {
                    let (_, key) = self.block([x, y, z])?;
                    if self.host.block_in_tag(key, "minecraft:beehives")? {
                        return Some(false);
                    }
                }
            }
        }
        Some(true)
    }
}

pub fn request_wood(
    host: &mut dyn mod_api::ServerHost,
    player: mod_api::PlayerRef,
    borya: mod_api::EntityRef,
) -> Result<(), String> {
    if crate::borya::wood_request(host, borya).is_some_and(|r| r.active()) {
        return Err("Боря уже занят рубкой".into());
    }
    let level = borya.level(host).ok_or("Borya level unavailable")?;
    if player.entity().level(host) != Some(level) {
        return Err("different level".into());
    }
    let origin = player
        .entity()
        .position(host)
        .ok_or("player position unavailable")?
        .map(|v| v.floor() as i32);
    let center = borya
        .position(host)
        .ok_or("Borya position unavailable")?
        .map(|v| v.floor() as i32);
    let placed = crate::state::read(host, crate::state::PLACED).map_err(|e| format!("{e:?}"))?;
    let placed: std::collections::HashSet<_> = crate::state::cells(&placed).into_iter().collect();
    let mut candidates = Vec::new();
    for dx in -10i32..=10 {
        for dy in -5i32..=5 {
            for dz in -10i32..=10 {
                if dx * dx + dz * dz > 100 {
                    continue;
                }
                let Some(x) = center[0].checked_add(dx) else {
                    continue;
                };
                let Some(y) = center[1].checked_add(dy) else {
                    continue;
                };
                let Some(z) = center[2].checked_add(dz) else {
                    continue;
                };
                candidates.push((dx * dx + dy * dy + dz * dz, [x, y, z]));
            }
        }
    }
    candidates.sort_unstable();
    for (_, pos) in candidates {
        if !level.is_loaded(host, pos) {
            continue;
        }
        let Some(state) = level.block_state(host, pos) else {
            continue;
        };
        let Some(value) = host.block_state_string(state) else {
            continue;
        };
        let name = value.split('[').next().unwrap_or("");
        let Some(key) = host.block_key(name) else {
            continue;
        };
        if host.block_in_tag(key, "minecraft:logs") != Some(true) {
            continue;
        }
        let view = LiveTreeView {
            host,
            level,
            species: name.to_owned(),
            placed: placed.clone(),
        };
        let Ok(tree) = inspect_tree(&view, pos, false) else {
            continue;
        };
        let mut request = Request::new(player.uuid(), crate::state::pack(origin));
        request.remember_tree(&tree)?;
        request.set_species(name);
        return crate::borya::set_wood_request(host, borya, &request);
    }
    Err("Поблизости нет безопасного дерева".into())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AxeMaterial {
    Wood,
    Stone,
    Gold,
    Iron,
    Diamond,
    Other,
}
impl AxeMaterial {
    pub fn tier(self) -> i32 {
        match self {
            Self::Wood => 1,
            Self::Stone | Self::Gold => 2,
            Self::Iron => 3,
            Self::Diamond => 4,
            Self::Other => 5,
        }
    }
}
/// `Axes.сколько`: skill tiers 4 and 5 accept only the original choices.
pub fn amount(tier: i32, selected: i32) -> i32 {
    if tier < 4 {
        if tier >= 2 { 32 } else { 16 }
    } else if matches!(selected, 16 | 32 | 64) || tier >= 5 && selected == 128 {
        selected
    } else {
        32
    }
}
/// Caller supplies vanilla's effective speed and already-resolved Efficiency
/// bonus; do not infer item class, tool durability or enchantments from an ID.
pub fn rank(material: Option<AxeMaterial>, vanilla_speed: f64, efficiency: f64) -> i32 {
    let Some(material) = material else { return 0 };
    let speed = if vanilla_speed > 1.0 {
        vanilla_speed + efficiency
    } else {
        vanilla_speed
    };
    let speed = (speed * 10.0 + 0.5).floor() as i64;
    let speed = speed.min(499) as i32;
    (if material == AxeMaterial::Gold {
        1
    } else {
        500
    }) + speed
}

/// Breaking.ticks for a non-air, non-liquid block. The caller resolves the
/// held tool's speed, efficiency enchantment, haste and correct-tool status.
pub fn break_ticks(
    hardness: f64,
    tool_speed: f64,
    efficiency: f64,
    haste: f64,
    on_ground: bool,
    correct_tool: bool,
) -> f64 {
    if hardness < 0.0 {
        return 1_000_000.0;
    }
    if hardness == 0.0 {
        return 0.0;
    }
    let mut speed = tool_speed;
    if speed > 1.0 {
        speed += efficiency;
    }
    speed *= haste;
    if !on_ground {
        speed /= 5.0;
    }
    if speed <= 0.0 {
        return 1_000_000.0;
    }
    let per_hardness = if correct_tool { 30.0 } else { 100.0 } / speed;
    if per_hardness >= 1_000_000.0 {
        1_000_000.0
    } else {
        hardness * per_hardness
    }
}

/// Record the player's tree felling so a later Wood task can offer help.
/// TODO: the original stores one ledger in the overworld even for other dimensions.
pub fn observe_player_chop(
    host: &mut dyn mod_api::ServerHost,
    event: &mod_api::PlayerDestroyedBlockEvent,
) {
    if host.dimension() != "minecraft:overworld" {
        return;
    }
    let Some(state) = host.block_state_string(event.state) else {
        return;
    };
    let species = state.split('[').next().unwrap_or("");
    let Some(block) = host.block_key(species) else {
        return;
    };
    if host.block_in_tag(block, "minecraft:logs") != Some(true) {
        return;
    }
    let Some(level) = host.level(host.dimension()) else {
        return;
    };
    let mut live_leaves = false;
    'search: for dx in -2i32..=2 {
        for dy in -1i32..=3 {
            for dz in -2i32..=2 {
                let (Some(x), Some(y), Some(z)) = (
                    event.pos[0].checked_add(dx),
                    event.pos[1].checked_add(dy),
                    event.pos[2].checked_add(dz),
                ) else {
                    continue;
                };
                let Some(block) = level.block_state(host, [x, y, z]) else {
                    continue;
                };
                let Some(value) = host.block_state_string(block) else {
                    continue;
                };
                let Some((name, properties)) = value.split_once('[') else {
                    continue;
                };
                if !properties
                    .trim_end_matches(']')
                    .split(',')
                    .any(|p| p == "persistent=false")
                {
                    continue;
                }
                let Some(key) = host.block_key(name) else {
                    continue;
                };
                if host.block_in_tag(key, "minecraft:leaves") == Some(true) {
                    live_leaves = true;
                    break 'search;
                }
            }
        }
    }
    if !live_leaves {
        return;
    }
    let Some(player) = host.players().acting_player() else {
        return;
    };
    let Some(now) = level.game_time(host) else {
        return;
    };
    let axe = host
        .living(player.entity())
        .and_then(|living| living.hand_item(host, mod_api::Hand::Main))
        .map(|item| match item.item().id(host).as_str() {
            "minecraft:wooden_axe" => 1,
            "minecraft:stone_axe" | "minecraft:golden_axe" => 2,
            "minecraft:iron_axe" => 3,
            "minecraft:diamond_axe" => 4,
            "minecraft:netherite_axe" => 5,
            _ => 0,
        })
        .unwrap_or(0);
    let Ok(state) = crate::state::read(host, crate::state::CHOPS) else {
        return;
    };
    let mut history = ChopHistory::load(&state.0);
    history.record(
        player.uuid(),
        Chop {
            when: now,
            pos: event.pos,
            species: species.to_owned(),
            axe,
        },
    );
    if let Err(error) = crate::state::write(
        host,
        crate::state::CHOPS,
        crate::state::State(history.save()),
    ) {
        eprintln!("mcfriend: chop history save: {error:?}");
    }
}

struct WoodContext<'a> {
    host: &'a mut dyn mod_api::ServerHost,
    entity: mod_api::EntityRef,
    request: Request,
}

#[derive(Default)]
struct WoodTask {
    target: Option<[i32; 3]>,
    progress: f64,
}

impl<'a> crate::tasks::Task<WoodContext<'a>> for WoodTask {
    fn name(&self) -> &str {
        "Wood"
    }
    fn rank(&self) -> i32 {
        2
    }
    fn claims(&mut self, cx: &mut WoodContext<'a>) -> Result<bool, String> {
        Ok(
            matches!(cx.request.step().as_deref(), Some("ИДТИ" | "РУБИТЬ"))
                && !cx.request.tree_logs().is_empty(),
        )
    }
    fn begin(&mut self, _: &mut WoodContext<'a>) -> Result<(), String> {
        Ok(())
    }
    fn done(&mut self, cx: &mut WoodContext<'a>) -> Result<bool, String> {
        Ok(!self.claims(cx)?)
    }
    fn end(&mut self, cx: &mut WoodContext<'a>) -> Result<(), String> {
        if let Some(mob) = cx.host.mob(cx.entity) {
            let _ = mob.stop(cx.host);
        }
        self.target = None;
        self.progress = 0.0;
        Ok(())
    }
    fn tick(&mut self, cx: &mut WoodContext<'a>) -> Result<(), String> {
        let Some(level) = cx.entity.level(cx.host) else {
            return Ok(());
        };
        let Some(pos) = cx.entity.position(cx.host) else {
            return Ok(());
        };
        let Some(mob) = cx.host.mob(cx.entity) else {
            return Ok(());
        };
        let placed =
            crate::state::read(cx.host, crate::state::PLACED).map_err(|e| format!("{e:?}"))?;
        let placed: std::collections::HashSet<_> =
            crate::state::cells(&placed).into_iter().collect();
        let expected = cx.request.species();
        let mut target = None;
        // A missing read is not air: pause rather than finishing an unloaded tree.
        for p in cx.request.tree_logs() {
            if !level.is_loaded(cx.host, p) {
                return Ok(());
            }
            let Some(state) = level.block_state(cx.host, p) else {
                return Ok(());
            };
            let Some(name) = cx.host.block_state_string(state) else {
                return Ok(());
            };
            let name = name.split('[').next().unwrap_or("");
            let Some(key) = cx.host.block_key(name) else {
                return Ok(());
            };
            if cx.host.block_in_tag(key, "minecraft:logs") == Some(true) {
                if placed.contains(&crate::state::pack(p)) {
                    return Err("player-placed log in remembered tree".into());
                }
                if expected.as_deref().is_some_and(|species| species != name) {
                    continue;
                }
                if expected.is_none() {
                    cx.request.set_species(name);
                    crate::borya::set_wood_request(cx.host, cx.entity, &cx.request)?;
                }
                target = Some((p, state));
                break;
            }
        }
        let Some((p, state)) = target else {
            cx.request.finish();
            crate::borya::set_wood_request(cx.host, cx.entity, &cx.request)?;
            if cx.request.chopped() > 0 {
                println!("mcfriend_wood_chopped");
            }
            return Ok(());
        };
        if self.target != Some(p) {
            self.target = Some(p);
            self.progress = 0.0;
        }
        let distance = (pos[0] - (p[0] as f64 + 0.5)).hypot(pos[2] - (p[2] as f64 + 0.5));
        if distance > 2.5 || (pos[1] - p[1] as f64).abs() > 3.0 {
            if cx.request.step().as_deref() != Some("ИДТИ") {
                cx.request.set_step("ИДТИ");
                crate::borya::set_wood_request(cx.host, cx.entity, &cx.request)?;
            }
            let _ = mob.move_to(
                cx.host,
                [p[0] as f64 + 0.5, p[1] as f64, p[2] as f64 + 0.5],
                1.0,
            );
            return Ok(());
        }
        let _ = mob.stop(cx.host);
        if cx.request.step().as_deref() != Some("РУБИТЬ") {
            cx.request.set_step("РУБИТЬ");
            crate::borya::set_wood_request(cx.host, cx.entity, &cx.request)?;
        }
        let Some(hardness) = cx.host.block_states().destroy_speed(state) else {
            return Ok(());
        };
        let tool = cx
            .host
            .living(cx.entity)
            .and_then(|living| living.hand_item(cx.host, mod_api::Hand::Main));
        let Some(speed) = level.block_break_speed(cx.host, p, tool.as_ref()) else {
            return Ok(());
        };
        // TODO(Fork): resolve Efficiency and mining/haste attributes for the live holder.
        let ticks = break_ticks(
            hardness as f64,
            speed as f64,
            0.0,
            1.0,
            cx.entity.on_ground(cx.host).unwrap_or(false),
            true,
        )
        .max(1.0);
        self.progress += 1.0 / ticks;
        let _ = level.set_break_progress(
            cx.host,
            cx.entity.id() as i32,
            p,
            (self.progress * 10.0).min(9.0) as i32,
        );
        if self.progress >= 1.0 {
            let _ = level.set_break_progress(cx.host, cx.entity.id() as i32, p, -1);
            if level
                .destroy_block(cx.host, p, true, tool.as_ref(), false)
                .map_err(|e| format!("{e:?}"))?
                .is_some()
            {
                cx.request.record_chop();
                crate::borya::set_wood_request(cx.host, cx.entity, &cx.request)?;
            }
            self.target = None;
            self.progress = 0.0;
        }
        Ok(())
    }
}

#[derive(Default)]
struct WoodRunner {
    scheduler: crate::tasks::Scheduler,
    task: WoodTask,
}

static WOOD_RUNNERS: std::sync::Mutex<Option<HashMap<u128, WoodRunner>>> =
    std::sync::Mutex::new(None);

pub fn reset_runners() {
    WOOD_RUNNERS
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .take();
}

pub fn tick_borya(host: &mut dyn mod_api::ServerHost, entity: mod_api::EntityRef, uuid: u128) {
    let mut runners = WOOD_RUNNERS.lock().unwrap_or_else(|e| e.into_inner());
    let runners = runners.get_or_insert_with(HashMap::new);
    let Some(request) = crate::borya::wood_request(host, entity) else {
        runners.remove(&uuid);
        return;
    };
    if !request.active() {
        runners.remove(&uuid);
        return;
    }
    let runner = runners.entry(uuid).or_default();
    let mut cx = WoodContext {
        host,
        entity,
        request,
    };
    if let Err(error) = runner
        .scheduler
        .tick(&mut [&mut runner.task], &mut cx, false)
    {
        eprintln!("mcfriend: wood task: {error}");
    }
}

const STEPS: [&str; 14] = [
    "ТОПОР",
    "ИСКАТЬ",
    "СПРОСИТЬ",
    "ИДТИ",
    "РУБИТЬ",
    "СПУСК",
    "ОТДАТЬ",
    "СУНДУК",
    "ПРЯТАТЬСЯ",
    "ДОЛОЖИТЬ",
    "ПРИ_ВСТРЕЧЕ",
    "МЕСТО",
    "ЖДАТЬ",
    "КРАФТ",
];

/// Preserves every Request.save field and unknown future fields without
/// inventing gameplay state. `from` and `who` retain the original NBT types.
#[derive(Clone)]
pub struct Request {
    tag: Compound,
}
impl Request {
    pub fn new(who: u128, from: i64) -> Self {
        let mut tag = Compound::new();
        tag.insert(
            "who".into(),
            Tag::IntArray([96, 64, 32, 0].map(|s| (who >> s) as i32).to_vec()),
        );
        tag.insert("from".into(), Tag::Long(from));
        tag.insert("step".into(), Tag::String("ТОПОР".into()));
        tag.insert("until".into(), Tag::Long(-1));
        tag.insert("waitDown".into(), Tag::Long(-1));
        tag.insert("notBefore".into(), Tag::Long(-1));
        tag.insert("yourShare".into(), Tag::Int(-1));
        Self { tag }
    }
    pub fn load(mut tag: Compound) -> Self {
        let valid = matches!(tag.get(&"step".into()), Some(Tag::String(s)) if STEPS.contains(&s.to_string_lossy().as_str()));
        if !valid {
            tag.insert("step".into(), Tag::String("ИСКАТЬ".into()));
        }
        Self { tag }
    }
    pub fn save(&self) -> Compound {
        self.tag.clone()
    }
    /// Request owner and origin use the same NBT representation as Java.
    pub fn owner(&self) -> Option<u128> {
        let Tag::IntArray(parts) = self.tag.get(&"who".into())? else {
            return None;
        };
        if parts.len() != 4 {
            return None;
        }
        Some(
            parts
                .iter()
                .fold(0u128, |id, part| (id << 32) | *part as u32 as u128),
        )
    }
    pub fn origin(&self) -> Option<[i32; 3]> {
        let Tag::Long(pos) = self.tag.get(&"from".into())? else {
            return None;
        };
        Some(crate::state::unpack(*pos))
    }
    pub fn step(&self) -> Option<String> {
        let Tag::String(step) = self.tag.get(&"step".into())? else {
            return None;
        };
        step.to_string().ok()
    }
    fn set_step(&mut self, step: &str) {
        self.tag.insert("step".into(), Tag::String(step.into()));
    }
    fn species(&self) -> Option<String> {
        let Tag::String(value) = self.tag.get(&"hcaSpecies".into())? else {
            return None;
        };
        value.to_string().ok()
    }
    fn set_species(&mut self, value: &str) {
        self.tag
            .insert("hcaSpecies".into(), Tag::String(value.into()));
    }
    /// Remember the exact inspected tree, so a resumed request does not
    /// accidentally select a different tree after some logs have been cut.
    pub fn remember_tree(&mut self, tree: &Tree) -> Result<(), &'static str> {
        let Some(first) = tree.logs.first() else {
            return Err("empty tree");
        };
        self.tag
            .insert("tree".into(), Tag::Long(crate::state::pack(*first)));
        self.tag.insert(
            "treeLogs".into(),
            Tag::LongArray(tree.logs.iter().copied().map(crate::state::pack).collect()),
        );
        self.tag.insert(
            "treeYours".into(),
            Tag::Byte(i8::from(tree.grown_by_player)),
        );
        self.tag.insert("step".into(), Tag::String("ИДТИ".into()));
        Ok(())
    }
    pub fn tree_logs(&self) -> Vec<[i32; 3]> {
        match self.tag.get(&"treeLogs".into()) {
            Some(Tag::LongArray(logs)) => logs.iter().copied().map(crate::state::unpack).collect(),
            _ => Vec::new(),
        }
    }
    pub fn chopped(&self) -> i32 {
        match self.tag.get(&"have".into()) {
            Some(Tag::Int(count)) => *count,
            _ => 0,
        }
    }
    /// Only call after a confirmed block destruction.
    pub fn record_chop(&mut self) {
        self.tag
            .insert("have".into(), Tag::Int(self.chopped().saturating_add(1)));
    }
    pub fn finish(&mut self) {
        self.tag
            .insert("step".into(), Tag::String("ДОЛОЖИТЬ".into()));
    }
    pub fn active(&self) -> bool {
        match self.tag.get(&"step".into()) {
            Some(Tag::String(s)) => !matches!(
                s.to_string_lossy().as_str(),
                "ДОЛОЖИТЬ" | "ПРИ_ВСТРЕЧЕ" | "МЕСТО"
            ),
            _ => true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn breaking_time_matches_original_tool_and_ground_rules() {
        assert_eq!(break_ticks(2.0, 1.0, 5.0, 1.0, true, true), 60.0);
        assert_eq!(break_ticks(2.0, 2.0, 3.0, 1.0, true, true), 12.0);
        assert_eq!(break_ticks(2.0, 2.0, 3.0, 1.0, false, true), 60.0);
        assert_eq!(break_ticks(2.0, 1.0, 0.0, 1.0, true, false), 200.0);
        assert_eq!(break_ticks(-1.0, 1.0, 0.0, 1.0, true, true), 1_000_000.0);
    }
    #[test]
    fn request_remembers_tree_and_progress_across_save() {
        let mut request = Request::new(u128::MAX - 7, crate::state::pack([-12, 70, 25]));
        let tree = Tree {
            logs: vec![[-10, 70, 25], [-10, 71, 25]],
            grown_by_player: false,
        };
        request.remember_tree(&tree).unwrap();
        request.set_species("minecraft:oak_log");
        request.record_chop();
        let mut request = Request::load(request.save());
        assert_eq!(request.owner(), Some(u128::MAX - 7));
        assert_eq!(request.origin(), Some([-12, 70, 25]));
        assert_eq!(request.step().as_deref(), Some("ИДТИ"));
        assert_eq!(request.tree_logs(), tree.logs);
        assert_eq!(request.species().as_deref(), Some("minecraft:oak_log"));
        assert_eq!(request.chopped(), 1);
        assert!(request.active());
        request.finish();
        assert!(!Request::load(request.save()).active());
    }
    #[test]
    fn chop_history_keeps_recent_species_and_streaks() {
        let mut history = ChopHistory::default();
        for index in 0..45 {
            history.record(
                7,
                Chop {
                    when: index * 20,
                    pos: [index as i32, 64, 0],
                    species: format!("log{}", index % 7),
                    axe: 1,
                },
            );
        }
        assert_eq!(history.last(7).unwrap().when, 880);
        assert_eq!(history.entries(7).len(), 40);
        assert_eq!(history.species(7).len(), 5);
        assert_eq!(history.series(7), Some(0));
        let history = ChopHistory::load(&history.save());
        assert_eq!(history.entries(7).len(), 40);
        assert_eq!(history.last(7).unwrap().when, 880);
        assert_eq!(history.species(7).len(), 5);
        let mut history = history;
        history.record(
            7,
            Chop {
                when: 1481,
                pos: [0, 64, 0],
                species: "oak".into(),
                axe: 0,
            },
        );
        assert_eq!(history.series(7), Some(1481));
        history.forget(7);
        assert!(history.last(7).is_none());
        assert_eq!(history.species(7)[0], "oak");
    }
    struct View {
        placed: bool,
        safety: Option<bool>,
    }
    impl TreeView for View {
        fn cell(&self, p: [i32; 3]) -> TreeCell {
            if p == [0, 0, 0] {
                TreeCell::Log(1)
            } else if [[1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]].contains(&p) {
                TreeCell::LiveLeaves
            } else {
                TreeCell::Other
            }
        }
        fn placed(&self, p: [i32; 3]) -> bool {
            self.placed && p == [0, 0, 0]
        }
        fn grown(&self, _: [i32; 3]) -> bool {
            false
        }
        fn protections_clear(&self, _: &[[i32; 3]]) -> Option<bool> {
            self.safety
        }
    }
    #[test]
    fn rejects_player_blocks_and_unverified_protection() {
        assert!(
            inspect_tree(
                &View {
                    placed: true,
                    safety: Some(true)
                },
                [0, 0, 0],
                false
            )
            .is_err()
        );
        assert!(
            inspect_tree(
                &View {
                    placed: false,
                    safety: None
                },
                [0, 0, 0],
                false
            )
            .is_err()
        );
        assert_eq!(
            inspect_tree(
                &View {
                    placed: false,
                    safety: Some(true)
                },
                [0, 0, 0],
                false
            )
            .unwrap()
            .logs,
            vec![[0, 0, 0]]
        );
    }
    #[test]
    fn axe_limits_match_tiers() {
        assert_eq!(amount(1, 128), 16);
        assert_eq!(amount(2, 128), 32);
        assert_eq!(amount(4, 128), 32);
        assert_eq!(amount(5, 128), 128);
        assert_eq!(amount(4, 64), 64);
    }
    #[test]
    fn gold_comes_after_other_axes() {
        assert!(
            rank(Some(AxeMaterial::Gold), 12.0, 25.0) < rank(Some(AxeMaterial::Wood), 2.0, 0.0)
        );
        assert_eq!(rank(None, 0.0, 0.0), 0);
    }
}
