//! # Система навыков Бори: серверная часть
//!
//! Java → Rust (таблица соответствия):
//! | Java | Rust | Status |
//! | net.donila.friend.skills.WorldSkills | src/skills.rs::WorldSkills | full (уровень сохранения mcfriend:skills, профили по владельцу) |
//! | net.donila.friend.skills.BoryaProgress | src/skills.rs::BoryaProgress | full |
//! | net.donila.friend.skills.FightProgress | src/skills.rs::FightProgress | full |
//! | net.donila.friend.skills.MineProgress | src/skills.rs::MineProgress | full |
//! | net.donila.friend.skills.OpenSkills | src/skills.rs::OpenSkills | full |
//! | net.donila.friend.skills.SkillTiers | src/skills.rs::SkillTiers | full |
//! | net.donila.friend.skills.ЦепочкиУзлов | src/skills.rs::ЦепочкиУзлов | full |
//! | net.donila.friend.skills.НавыкиСеть | — | partial (клиентские экраны не переносятся; пакеты skills_sync/skills_action не реализованы) |
//! | net.donila.friend.skills.BoryaSkills | — | partial (константы узлов; см. TODO(Fork)) |
//!
//! TODO(Library): fabric::PayloadTypeRegistry / ServerPlayNetworking — нет в mod_api;
//! сетевая синхронизация профиля навыков не реализована.
//! TODO(Library): ServerWorld.getTimeOfDay — нет в mod_api; используется level.day_time.
//! TODO(Fork): engine/src/nodes.rs — константы BoryaSkills (и1..и5, бой, шахта, добыча,
//! фонарик, грядка, звери, удача, сила, быстро, долгожитель, рыбалка).
//! TODO(Fork): engine/src/player.rs — источник событий для начисления опыта боя/шахты.

use horizon_core_api::attachments::AttachmentError;
use horizon_core_api::fabric::{ServerLifecycleEvents, ServerTickEvents, ServerWorldEvents};
use horizon_core_api::saved::{Factory, LevelData, SavedData};
use mod_api::{Compound, Registrar, ServerHost, Tag};
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

thread_local! {
    static CURRENT: RefCell<Option<WorldSkills>> = RefCell::new(None);
    static STACK: RefCell<Vec<Option<WorldSkills>>> = RefCell::new(Vec::new());
}

static ROOT: Mutex<Option<WorldSkills>> = Mutex::new(None);
static SAVE_TICK: AtomicU64 = AtomicU64::new(0);

const SAVED_NAME: &str = "mcfriend:skills";

/// Прогресс навыков Бори: очки, прокачка, сохранение.
#[derive(Clone, Default)]
pub struct WorldSkills {
    pub owner: Option<u128>,
    pub profiles: HashMap<u128, WorldSkills>,
    pub opened: Vec<String>,
    pub fight_points: i32,
    pub fight_level: i32,
    pub fight_xp: i32,
    pub fight_walls_shown: Option<Vec<i32>>,
    pub fight_nodes_shown: Option<Vec<String>>,
    pub fight_tier_shown: Option<i32>,
    pub fight_lock_broken: bool,
    pub lived: i64,
    pub hours_was: i64,
    pub borya_points_taken: i32,
    pub borya_points_shown: i32,
    pub borya_tier_shown: Option<i32>,
    pub mine_points: i32,
    pub mine_level: i32,
    pub mine_xp: i32,
    pub mine_walls_shown: Option<Vec<i32>>,
    pub mine_nodes_shown: Option<Vec<String>>,
    pub mine_tier_shown: Option<i32>,
    pub mine_pick_shown: bool,
    pub together_in_mine: i64,
    pub ore_study: Vec<String>,
    pub first_coal: bool,
    pub first_iron: bool,
    pub first_lapis: bool,
    pub first_ores: Vec<String>,
    pub first_dig_waits: bool,
    pub mine_window_ms: i64,
    pub returned_to_game: bool,
    pub first_dig_waits_ms: i64,
    pub garden_tier: i32,
    pub herd_tier: i32,
    pub friend_tier: i32,
    pub build_tier: i32,
    pub build_points: i32,
    pub garden_points: i32,
    pub herd_points: i32,
    pub friend_points: i32,
    pub version: i64,
    pub legacy: bool,
}

impl WorldSkills {
    fn fresh() -> Self {
        Self {
            lived: -1,
            hours_was: -1,
            ..Self::default()
        }
    }
    /// Текущий профиль этого потока, или общий, если не выбран.
    pub fn get() -> WorldSkills {
        CURRENT
            .with(|c| c.borrow().clone())
            .unwrap_or_else(Self::root)
    }

    /// Хозяин выбранного профиля; None — общий.
    pub fn owner_of() -> Option<u128> {
        Self::get().owner
    }

    /// Все профили (включая общий).
    pub fn all() -> Vec<WorldSkills> {
        let root = Self::root();
        let mut all = vec![root.clone()];
        all.extend(root.profiles.values().cloned());
        all
    }

    fn root() -> WorldSkills {
        ROOT.lock().unwrap().clone().unwrap_or_else(Self::fresh)
    }

    /// Выбрать профиль хозяина на этом потоке (парная к back).
    pub fn select(owner: Option<u128>) {
        let prev = CURRENT.with(|c| c.borrow().clone());
        STACK.with(|s| s.borrow_mut().push(prev));
        let root = Self::root();
        let current = match owner {
            Some(u) => root.profile(u),
            None => root,
        };
        CURRENT.with(|c| *c.borrow_mut() = Some(current));
    }

    /// Вернуться к профилю, который был до последнего select.
    pub fn back() {
        let prev = STACK.with(|s| s.borrow_mut().pop()).flatten();
        CURRENT.with(|c| *c.borrow_mut() = prev);
    }

    /// Выполнить действие в профиле хозяина.
    pub fn for_owner<F, R>(owner: Option<u128>, f: F) -> R
    where
        F: FnOnce(&mut WorldSkills) -> R,
    {
        Self::select(owner);
        let result = Self::mutate(f);
        Self::back();
        result
    }

    /// Применить f к текущему профилю и записать результат обратно в сохранение.
    fn mutate<F, R>(f: F) -> R
    where
        F: FnOnce(&mut WorldSkills) -> R,
    {
        let result = CURRENT.with(|cell| {
            let mut guard = cell.borrow_mut();
            let current = guard.as_mut().expect("skills: current profile missing");
            let r = f(current);
            (r, current.clone())
        });
        Self::save_current(result.1);
        result.0
    }

    fn save_current(current: WorldSkills) {
        match current.owner {
            None => *ROOT.lock().unwrap() = Some(current),
            Some(u) => {
                if let Some(mut root) = ROOT.lock().unwrap().as_mut() {
                    root.profiles.insert(u, current);
                    root.version += 1;
                }
            }
        }
    }

    fn changed_version(&mut self) {
        self.version += 1;
    }

    /// Версия профиля для сети; -1, если профиля нет.
    pub fn version_of(owner: Option<u128>) -> i64 {
        let root = Self::root();
        match owner {
            None => root.version,
            Some(u) => root.profiles.get(&u).map_or(-1, |p| p.version),
        }
    }

    /// Снимок профиля хозяина для сети (не создаёт новый профиль).
    pub fn snapshot(owner: Option<u128>) -> Compound {
        let root = Self::root();
        let p = owner
            .and_then(|u| root.profiles.get(&u).cloned())
            .unwrap_or_else(|| root.clone());
        let mut tag = Compound::new();
        p.write_into(&mut tag);
        if !root.profiles.is_empty() {
            let mut all = Compound::new();
            for (uuid, profile) in &root.profiles {
                let mut sub = Compound::new();
                profile.write_into(&mut sub);
                all.insert(uuid.to_string().as_str().into(), Tag::Compound(sub));
            }
            tag.insert("профили".into(), Tag::Compound(all));
        }
        tag
    }

    fn starting_skills(&mut self) {
        if self.opened.iter().any(|s| s == "build.oak_log") {
            return;
        }
        self.opened.push("build.oak_log".to_string());
        self.changed_version();
    }

    /// Событие загрузки мира: загрузить WorldSkills.
    pub fn open_world(host: &mut dyn ServerHost) -> Result<(), AttachmentError> {
        let mut entry = host
            .get_data_storage()
            .get_or_create(Factory(WorldSkills::fresh, load_skills), SAVED_NAME)?;
        *ROOT.lock().unwrap() = Some(entry.value.clone());
        Self::for_owner(None, |root| root.starting_skills());
        entry.value = Self::root();
        entry.set_dirty()?;
        Ok(())
    }

    fn load_from(tag: &Compound) -> WorldSkills {
        WorldSkills::read(tag)
    }

    fn read(tag: &Compound) -> WorldSkills {
        let mut p = WorldSkills::fresh();
        p.opened = strings(tag, "открытые");
        p.fight_points = i32_tag(tag, "очкиБоя");
        p.fight_level = i32_tag(tag, "уровеньБоя");
        p.fight_xp = i32_tag(tag, "опытБоя");
        p.fight_walls_shown = contains(tag, "стенкиПоказаны").then(|| ints(tag, "стенкиПоказаны"));
        p.fight_nodes_shown = contains(tag, "узлыПоказаны").then(|| strings(tag, "узлыПоказаны"));
        p.fight_tier_shown =
            contains(tag, "ступеньБояПоказана").then(|| i32_tag(tag, "ступеньБояПоказана"));
        p.fight_lock_broken = bool_tag(tag, "замокБояСломан");
        p.lived = contains(tag, "прожито")
            .then(|| i64_tag(tag, "прожито"))
            .unwrap_or(-1);
        p.hours_was = contains(tag, "часыБыли")
            .then(|| i64_tag(tag, "часыБыли"))
            .unwrap_or(-1);
        p.borya_points_taken = i32_tag(tag, "очкиБориВзято");
        p.borya_points_shown = i32_tag(tag, "очкиБориПоказано");
        p.borya_tier_shown =
            contains(tag, "ступеньБориПоказана").then(|| i32_tag(tag, "ступеньБориПоказана"));
        p.mine_points = i32_tag(tag, "очкиШахты");
        p.mine_level = i32_tag(tag, "уровеньШахты");
        p.mine_xp = i32_tag(tag, "опытШахты");
        p.mine_walls_shown =
            contains(tag, "стенкиШахтыПоказаны").then(|| ints(tag, "стенкиШахтыПоказаны"));
        p.mine_nodes_shown =
            contains(tag, "узлыШахтыПоказаны").then(|| strings(tag, "узлыШахтыПоказаны"));
        p.mine_tier_shown =
            contains(tag, "ступеньШахтыПоказана").then(|| i32_tag(tag, "ступеньШахтыПоказана"));
        p.mine_pick_shown = bool_tag(tag, "киркаШахтыПоказана");
        p.together_in_mine = i64_tag(tag, "вместеВШахте");
        p.ore_study = if_contains(tag, "рудыУчёбы", strings(tag, "рудыУчёбы"));
        p.first_coal = bool_tag(tag, "первыйУголь");
        p.first_iron = bool_tag(tag, "первоеЖелезо");
        p.first_lapis = bool_tag(tag, "первыйЛазурит");
        p.first_ores = if_contains(tag, "первыеРуды", strings(tag, "первыеРуды"));
        p.first_dig_waits = bool_tag(tag, "первоеКопаниеЖдёт");
        p.garden_tier = max0(i32_tag(tag, "ступеньСада"));
        p.herd_tier = max0(i32_tag(tag, "ступеньСтада"));
        p.friend_tier = max0(i32_tag(tag, "ступеньДружбы"));
        p.build_tier = max0(i32_tag(tag, "ступеньСтройки"));
        p.build_points = max0(i32_tag(tag, "очкиСтройки"));
        p.garden_points = max0(i32_tag(tag, "очкиСада"));
        p.herd_points = max0(i32_tag(tag, "очкиСтада"));
        p.friend_points = max0(i32_tag(tag, "очкиДружбы"));
        if let Some(Tag::Compound(all)) = tag.get(&"профили".into()) {
            for (uuid, value) in all {
                if let Some(u) = uuid.to_string().ok().and_then(|s| s.parse::<u128>().ok()) {
                    if let Tag::Compound(sub) = value {
                        let mut profile = WorldSkills::read(&sub);
                        profile.owner = Some(u);
                        profile.legacy = false;
                        p.profiles.insert(u, profile);
                    }
                }
            }
        } else {
            p.legacy = true;
        }
        p
    }

    fn write_into(&self, tag: &mut Compound) {
        let mut opened_list = Tag::List(Vec::new());
        if let Tag::List(list) = &mut opened_list {
            for s in &self.opened {
                list.push(Tag::String(s.as_str().into()));
            }
        }
        tag.insert("открытые".into(), opened_list);
        tag.insert("очкиБоя".into(), Tag::Int(self.fight_points));
        tag.insert("уровеньБоя".into(), Tag::Int(self.fight_level));
        tag.insert("опытБоя".into(), Tag::Int(self.fight_xp));
        if let Some(walls) = &self.fight_walls_shown {
            let mut list = Tag::List(Vec::new());
            if let Tag::List(inner) = &mut list {
                for i in walls {
                    inner.push(Tag::Int(*i));
                }
            }
            tag.insert("стенкиПоказаны".into(), list);
        }
        if let Some(nodes) = &self.fight_nodes_shown {
            let mut list = Tag::List(Vec::new());
            if let Tag::List(inner) = &mut list {
                for s in nodes {
                    inner.push(Tag::String(s.as_str().into()));
                }
            }
            tag.insert("узлыПоказаны".into(), list);
        }
        if let Some(n) = self.fight_tier_shown {
            tag.insert("ступеньБояПоказана".into(), Tag::Int(n));
        }
        tag.insert(
            "замокБояСломан".into(),
            Tag::Byte(self.fight_lock_broken as i8),
        );
        tag.insert("прожито".into(), Tag::Long(self.lived));
        tag.insert("часыБыли".into(), Tag::Long(self.hours_was));
        tag.insert("очкиБориВзято".into(), Tag::Int(self.borya_points_taken));
        tag.insert("очкиБориПоказано".into(), Tag::Int(self.borya_points_shown));
        if let Some(n) = self.borya_tier_shown {
            tag.insert("ступеньБориПоказана".into(), Tag::Int(n));
        }
        tag.insert("очкиШахты".into(), Tag::Int(self.mine_points));
        tag.insert("уровеньШахты".into(), Tag::Int(self.mine_level));
        tag.insert("опытШахты".into(), Tag::Int(self.mine_xp));
        if let Some(walls) = &self.mine_walls_shown {
            let mut list = Tag::List(Vec::new());
            if let Tag::List(inner) = &mut list {
                for i in walls {
                    inner.push(Tag::Int(*i));
                }
            }
            tag.insert("стенкиШахтыПоказаны".into(), list);
        }
        if let Some(nodes) = &self.mine_nodes_shown {
            let mut list = Tag::List(Vec::new());
            if let Tag::List(inner) = &mut list {
                for s in nodes {
                    inner.push(Tag::String(s.as_str().into()));
                }
            }
            tag.insert("узлыШахтыПоказаны".into(), list);
        }
        if let Some(n) = self.mine_tier_shown {
            tag.insert("ступеньШахтыПоказана".into(), Tag::Int(n));
        }
        tag.insert(
            "киркаШахтыПоказана".into(),
            Tag::Byte(self.mine_pick_shown as i8),
        );
        tag.insert("вместеВШахте".into(), Tag::Long(self.together_in_mine));
        let mut ores = Tag::List(Vec::new());
        if let Tag::List(inner) = &mut ores {
            for s in &self.ore_study {
                inner.push(Tag::String(s.as_str().into()));
            }
        }
        tag.insert("рудыУчёбы".into(), ores);
        tag.insert("первыйУголь".into(), Tag::Byte(self.first_coal as i8));
        tag.insert("первоеЖелезо".into(), Tag::Byte(self.first_iron as i8));
        tag.insert("первыйЛазурит".into(), Tag::Byte(self.first_lapis as i8));
        let mut firsts = Tag::List(Vec::new());
        if let Tag::List(inner) = &mut firsts {
            for s in &self.first_ores {
                inner.push(Tag::String(s.as_str().into()));
            }
        }
        tag.insert("первыеРуды".into(), firsts);
        tag.insert(
            "первоеКопаниеЖдёт".into(),
            Tag::Byte(self.first_dig_waits as i8),
        );
        tag.insert("ступеньСада".into(), Tag::Int(self.garden_tier));
        tag.insert("ступеньСтада".into(), Tag::Int(self.herd_tier));
        tag.insert("ступеньДружбы".into(), Tag::Int(self.friend_tier));
        tag.insert("ступеньСтройки".into(), Tag::Int(self.build_tier));
        tag.insert("очкиСтройки".into(), Tag::Int(self.build_points));
        tag.insert("очкиСада".into(), Tag::Int(self.garden_points));
        tag.insert("очкиСтада".into(), Tag::Int(self.herd_points));
        tag.insert("очкиДружбы".into(), Tag::Int(self.friend_points));
    }

    fn profile(mut self, owner: u128) -> WorldSkills {
        if let Some(p) = self.profiles.get(&owner).cloned() {
            return p;
        }
        let mut p = WorldSkills::fresh();
        p.owner = Some(owner);
        if self.legacy {
            p.copy_from(&self);
            self.legacy = false;
            self.become_empty();
        }
        self.profiles.insert(owner, p.clone());
        p.starting_skills();
        p
    }

    fn become_empty(&mut self) {
        let mut fresh = WorldSkills::fresh();
        fresh.starting_skills();
        fresh.copy_from(self);
        self.legacy = false;
        *self = fresh;
    }

    fn copy_from(&mut self, source: &WorldSkills) {
        self.opened = source.opened.clone();
        self.fight_points = source.fight_points;
        self.fight_level = source.fight_level;
        self.fight_xp = source.fight_xp;
        self.fight_walls_shown = source.fight_walls_shown.clone();
        self.fight_nodes_shown = source.fight_nodes_shown.clone();
        self.fight_tier_shown = source.fight_tier_shown;
        self.fight_lock_broken = source.fight_lock_broken;
        self.lived = source.lived;
        self.hours_was = source.hours_was;
        self.borya_points_taken = source.borya_points_taken;
        self.borya_points_shown = source.borya_points_shown;
        self.borya_tier_shown = source.borya_tier_shown;
        self.mine_points = source.mine_points;
        self.mine_level = source.mine_level;
        self.mine_xp = source.mine_xp;
        self.mine_walls_shown = source.mine_walls_shown.clone();
        self.mine_nodes_shown = source.mine_nodes_shown.clone();
        self.mine_tier_shown = source.mine_tier_shown;
        self.mine_pick_shown = source.mine_pick_shown;
        self.together_in_mine = source.together_in_mine;
        self.ore_study = source.ore_study.clone();
        self.first_coal = source.first_coal;
        self.first_iron = source.first_iron;
        self.first_lapis = source.first_lapis;
        self.first_ores = source.first_ores.clone();
        self.first_dig_waits = source.first_dig_waits;
        self.mine_window_ms = source.mine_window_ms;
        self.returned_to_game = source.returned_to_game;
        self.first_dig_waits_ms = source.first_dig_waits_ms;
        self.garden_tier = source.garden_tier;
        self.herd_tier = source.herd_tier;
        self.friend_tier = source.friend_tier;
        self.build_tier = source.build_tier;
        self.build_points = source.build_points;
        self.garden_points = source.garden_points;
        self.herd_points = source.herd_points;
        self.friend_points = source.friend_points;
    }
}

impl SavedData for WorldSkills {
    fn save(&self, output: &mut Compound) -> Result<(), AttachmentError> {
        self.write_into(output);
        if !self.profiles.is_empty() {
            let mut profiles = Compound::new();
            for (uuid, profile) in &self.profiles {
                let mut tag = Compound::new();
                profile.write_into(&mut tag);
                profiles.insert(uuid.to_string().as_str().into(), Tag::Compound(tag));
            }
            output.insert("профили".into(), Tag::Compound(profiles));
        }
        Ok(())
    }
}

fn load_skills(value: &Compound) -> Result<WorldSkills, AttachmentError> {
    Ok(WorldSkills::load_from(value))
}

/// Очки Бори за прожитое время: заработано, взято, доступные узлы.
pub struct BoryaProgress;

impl BoryaProgress {
    const STEP: i64 = 6000;
    const FOR_POINT: [&str; 13] = [
        "и1",
        "и2",
        "и3",
        "и4",
        "и5",
        "бой",
        "шахта",
        "добыча",
        "фонарик",
        "грядка",
        "звери",
        "удача",
        "сила",
    ];

    fn needed(points: i32) -> i64 {
        6000 * (points as i64) * (points as i64 + 1) / 2
    }

    pub fn borya_exists(host: &mut dyn ServerHost) {
        let loaded = ROOT.lock().unwrap().is_some();
        if !loaded || WorldSkills::get().lived >= 0 {
            return;
        }
        WorldSkills::for_owner(None, |p| {
            p.lived = 0;
            if let Some(level) = host.level("minecraft:overworld") {
                p.hours_was = level.day_time(host).unwrap_or(p.hours_was);
            }
        });
    }

    pub fn tick(host: &mut dyn ServerHost) {
        let Some(level) = host.level("minecraft:overworld") else {
            return;
        };
        let Some(time) = level.day_time(host) else {
            return;
        };
        let owners: Vec<Option<u128>> = WorldSkills::all().iter().map(|p| p.owner).collect();
        for owner in owners {
            WorldSkills::for_owner(owner, |p| {
                advance_clock(p, time);
            });
        }
    }

    pub fn hours_shifted(host: &mut dyn ServerHost) {
        WorldSkills::for_owner(None, |p| {
            if p.lived >= 0 {
                if let Some(level) = host.level("minecraft:overworld") {
                    p.hours_was = level.day_time(host).unwrap_or(p.hours_was);
                }
            }
        });
    }

    pub fn earned() -> i32 {
        let lived = WorldSkills::get().lived;
        if lived < Self::needed(1) {
            return 0;
        }
        let mut points = (((1.0 + (lived as f64) / 750.0).sqrt() - 1.0) / 2.0).floor() as i32;
        while Self::needed(points + 1) <= lived {
            points += 1;
        }
        while points > 0 && Self::needed(points) > lived {
            points -= 1;
        }
        points
    }

    pub fn share() -> f32 {
        let lived = WorldSkills::get().lived;
        if lived <= 0 {
            return 0.0;
        }
        let was = Self::needed(Self::earned());
        let next = Self::needed(Self::earned() + 1);
        (lived - was) as f32 / (next - was) as f32
    }

    pub fn points() -> i32 {
        (Self::earned() - WorldSkills::get().borya_points_taken).max(0)
    }

    pub fn has_something_to_take() -> bool {
        Self::FOR_POINT.iter().any(|id| Self::available(id))
    }

    pub fn has_anything_to_spend() -> bool {
        Self::points() > 0 && Self::has_something_to_take()
    }

    pub fn available(id: &str) -> bool {
        if OpenSkills::opened("borya", id) {
            return false;
        }
        let mut chars = id.chars();
        if chars.next() == Some('и') {
            if let Some(digit) = chars.next() {
                if digit.is_ascii_digit() {
                    let tier = digit.to_digit(10).unwrap_or(0) as usize;
                    return tier == 1 || OpenSkills::opened("borya", &format!("и{}", tier - 1));
                }
            }
        }
        true
    }

    pub fn take(id: &str) -> bool {
        Self::take_branch("borya", id)
    }

    pub fn take_branch(branch: &str, id: &str) -> bool {
        if Self::points() <= 0 || !Self::available_branch(branch, id) {
            return false;
        }
        WorldSkills::for_owner(None, |p| {
            p.borya_points_taken += 1;
            OpenSkills::open_inside(p, branch, id);
        });
        true
    }

    fn available_branch(branch: &str, id: &str) -> bool {
        if branch != "borya" {
            return false;
        }
        Self::available(id)
    }

    pub fn new_point() -> i32 {
        let earned = Self::earned();
        WorldSkills::for_owner(None, |p| {
            if earned <= p.borya_points_shown {
                return;
            }
            p.borya_points_shown = earned;
        });
        earned
    }
}

fn advance_clock(p: &mut WorldSkills, time: i64) {
    if p.lived < 0 {
        return;
    }
    let passed = time.saturating_sub(p.hours_was);
    p.hours_was = time;
    if (1..=1000).contains(&passed) {
        p.lived = p.lived.saturating_add(passed);
    }
}

/// Бой: очки, уровень, опыт, узлы, замок.
pub struct FightProgress;

impl FightProgress {
    pub const NEED: [i32; 4] = [2, 5, 9, 12];
    const ZOMBIES_PER_LEVEL: [i32; 15] = [2, 3, 4, 5, 6, 8, 11, 15, 20, 27, 36, 47, 63, 84, 112];
    pub const LAST: usize = Self::ZOMBIES_PER_LEVEL.len();

    pub fn points() -> i32 {
        WorldSkills::get().fight_points.max(0)
    }

    pub fn level() -> i32 {
        WorldSkills::get().fight_level.max(0)
    }

    pub fn has_anything_to_spend() -> bool {
        Self::points() > 0 && OpenSkills::fight()
    }

    pub fn taken(id: &str) -> bool {
        OpenSkills::opened("fight", id)
    }

    pub fn take(id: &str) -> bool {
        let mut took = false;
        WorldSkills::for_owner(None, |p| {
            if p.fight_points <= 0
                || Self::taken(id)
                || !ЦепочкиУзлов::can_buy("fight", id)
            {
                return;
            }
            p.fight_points -= 1;
            OpenSkills::open_inside(p, "fight", id);
            took = true;
        });
        took
    }

    pub fn xp() -> i32 {
        WorldSkills::get().fight_xp.max(0)
    }

    pub fn needed_xp() -> i32 {
        let lvl = Self::level() as usize;
        if lvl >= Self::LAST {
            0
        } else {
            Self::ZOMBIES_PER_LEVEL[lvl] * 6
        }
    }

    pub fn share() -> f32 {
        let needed = Self::needed_xp();
        if needed <= 0 {
            return 1.0;
        }
        (Self::xp() as f32 / needed as f32).min(1.0)
    }

    pub fn add_xp(amount: i32) -> i32 {
        let mut result = 0;
        WorldSkills::for_owner(None, |p| {
            if p.fight_level >= Self::LAST as i32 || amount <= 0 {
                return;
            }
            let was = p.fight_level;
            p.fight_xp += amount;
            while p.fight_level < Self::LAST as i32
                && p.fight_xp >= Self::ZOMBIES_PER_LEVEL[p.fight_level as usize] * 6
            {
                p.fight_xp -= Self::ZOMBIES_PER_LEVEL[p.fight_level as usize] * 6;
                p.fight_level += 1;
                p.fight_points += 1;
            }
            if p.fight_level >= Self::LAST as i32 {
                p.fight_xp = 0;
            }
            if p.fight_level > was {
                result = p.fight_level;
            }
        });
        result
    }

    pub fn plus_level() {
        WorldSkills::for_owner(None, |p| {
            p.fight_level += 1;
            p.fight_points += 1;
        });
    }

    pub fn reset() {
        WorldSkills::for_owner(None, |p| {
            OpenSkills::close_branch_inside(p, "fight");
            p.fight_points = 0;
            p.fight_level = 0;
            p.fight_xp = 0;
            p.fight_walls_shown = None;
            p.fight_nodes_shown = None;
            p.fight_tier_shown = None;
        });
    }

    pub fn tier() -> i32 {
        let shown = Self::shown_walls();
        let mut higher = 0;
        for after in &shown {
            higher = higher.max(*after);
        }
        (1 + higher).min(5)
    }

    pub fn shown_tier() -> i32 {
        WorldSkills::get().fight_tier_shown.unwrap_or(1)
    }

    pub fn show_tier(n: i32) {
        WorldSkills::for_owner(None, |p| {
            p.fight_tier_shown = Some(n);
        });
    }

    pub fn shown_walls() -> Vec<i32> {
        WorldSkills::get()
            .fight_walls_shown
            .clone()
            .unwrap_or_default()
    }

    pub fn shown_nodes() -> Vec<String> {
        WorldSkills::get()
            .fight_nodes_shown
            .clone()
            .unwrap_or_default()
    }

    pub fn show(walls: Vec<i32>, nodes: Vec<String>) {
        WorldSkills::for_owner(None, |p| {
            p.fight_walls_shown = Some(walls);
            p.fight_nodes_shown = Some(nodes);
        });
    }

    pub fn lock_broken() -> bool {
        WorldSkills::get().fight_lock_broken
    }

    pub fn set_lock_broken(broken: bool) {
        WorldSkills::for_owner(None, |p| {
            p.fight_lock_broken = broken;
        });
    }
}

/// Шахта: очки, уровень, опыт, первооткрытия, первая кирка.
pub struct MineProgress;

impl MineProgress {
    pub const NEED: [i32; 4] = [1, 2, 4, 7];
    const PRICES: [i32; 9] = [30, 40, 54, 72, 96, 128, 170, 226, 300];
    pub const LAST: usize = Self::PRICES.len() + 1;
    pub const PICKAXE: &str = "к1";
    pub const STONE: &str = "к2";
    pub const FIRST_DIG_WAIT_MS: i64 = 30_000;
    pub const FIRST_DIG_NO_WINDOW_MS: i64 = 120_000;

    pub fn points() -> i32 {
        WorldSkills::get().mine_points.max(0)
    }

    pub fn level() -> i32 {
        WorldSkills::get().mine_level.max(0)
    }

    pub fn xp() -> i32 {
        WorldSkills::get().mine_xp.max(0)
    }

    pub fn needed_xp() -> i32 {
        let lvl = Self::level() as usize;
        if lvl >= Self::LAST {
            0
        } else {
            Self::PRICES[(lvl - 1).max(0).min(8)]
        }
    }

    pub fn share() -> f32 {
        let needed = Self::needed_xp();
        if needed <= 0 {
            return 1.0;
        }
        (Self::xp() as f32 / needed as f32).min(1.0)
    }

    pub fn taken(id: &str) -> bool {
        OpenSkills::opened("mine", id)
    }

    pub fn has_anything_to_spend() -> bool {
        Self::points() > 0 && OpenSkills::mine()
    }

    pub fn soon(_id: &str) -> bool {
        false
    }

    pub fn take(id: &str) -> bool {
        if id == Self::PICKAXE || Self::soon(id) {
            return false;
        }
        let mut took = false;
        WorldSkills::for_owner(None, |p| {
            if p.mine_points <= 0
                || Self::taken(id)
                || !ЦепочкиУзлов::can_buy("mine", id)
            {
                return;
            }
            p.mine_points -= 1;
            OpenSkills::open_inside(p, "mine", id);
            took = true;
        });
        took
    }

    pub fn add_xp(amount: i32) -> i32 {
        let mut result = 0;
        WorldSkills::for_owner(None, |p| {
            if p.mine_level >= Self::LAST as i32 || amount <= 0 {
                return;
            }
            let was = p.mine_level;
            p.mine_xp += amount;
            Self::raise_inside(p);
            if p.mine_level > was {
                result = p.mine_level;
            }
        });
        result
    }

    fn raise_inside(p: &mut WorldSkills) {
        while p.mine_level >= 1
            && p.mine_level < Self::LAST as i32
            && p.mine_xp >= Self::PRICES[(p.mine_level - 1) as usize]
        {
            p.mine_xp -= Self::PRICES[(p.mine_level - 1) as usize];
            p.mine_level += 1;
            p.mine_points += 1;
        }
        if p.mine_level >= Self::LAST as i32 {
            p.mine_xp = 0;
        }
    }

    pub fn plus_level() {
        WorldSkills::for_owner(None, |p| {
            if p.mine_level >= Self::LAST as i32 {
                return;
            }
            if p.mine_level == 0 {
                p.mine_level = 1;
                OpenSkills::open_inside(p, "mine", Self::PICKAXE);
            } else {
                p.mine_level += 1;
                p.mine_points += 1;
            }
            Self::raise_inside(p);
        });
    }

    pub fn reset() {
        WorldSkills::for_owner(None, |p| {
            OpenSkills::close_branch_inside(p, "mine");
            p.mine_points = 0;
            p.mine_level = 0;
            p.mine_xp = 0;
            p.mine_walls_shown = None;
            p.mine_nodes_shown = None;
            p.mine_tier_shown = None;
            p.mine_pick_shown = false;
            p.together_in_mine = 0;
            p.ore_study.clear();
            p.first_coal = false;
            p.first_iron = false;
            p.first_lapis = false;
            p.first_ores.clear();
        });
    }

    pub fn tier() -> i32 {
        let shown = Self::shown_walls();
        let mut higher = 0;
        for after in &shown {
            higher = higher.max(*after);
        }
        (1 + higher).min(5)
    }

    pub fn shown_tier() -> i32 {
        WorldSkills::get().mine_tier_shown.unwrap_or(1)
    }

    pub fn show_tier(n: i32) {
        WorldSkills::for_owner(None, |p| {
            p.mine_tier_shown = Some(n);
        });
    }

    pub fn shown_walls() -> Vec<i32> {
        WorldSkills::get()
            .mine_walls_shown
            .clone()
            .unwrap_or_default()
    }

    pub fn shown_nodes() -> Vec<String> {
        WorldSkills::get()
            .mine_nodes_shown
            .clone()
            .unwrap_or_default()
    }

    pub fn show(walls: Vec<i32>, nodes: Vec<String>) {
        WorldSkills::for_owner(None, |p| {
            p.mine_walls_shown = Some(walls);
            p.mine_nodes_shown = Some(nodes);
        });
    }

    pub fn pick_shown() -> bool {
        WorldSkills::get().mine_pick_shown
    }

    pub fn wait_first_dig() {
        WorldSkills::for_owner(None, |p| {
            p.first_dig_waits = true;
            p.mine_window_ms = 0;
            p.returned_to_game = false;
            p.first_dig_waits_ms = 0; // TODO(Library): System.currentTimeMillis()
        });
    }

    pub fn first_dig_allowed() -> bool {
        let p = WorldSkills::get();
        if !p.first_dig_waits {
            return true;
        }
        let now = 0; // TODO(Library): System.currentTimeMillis()
        if p.first_dig_waits_ms == 0 {
            // setzen
        }
        if p.mine_window_ms > 0 {
            return p.returned_to_game || now - p.mine_window_ms >= Self::FIRST_DIG_WAIT_MS;
        }
        now - p.first_dig_waits_ms >= Self::FIRST_DIG_NO_WINDOW_MS
    }

    pub fn first_dig_was() {
        WorldSkills::for_owner(None, |p| {
            if p.first_dig_waits {
                p.first_dig_waits = false;
            }
        });
    }

    pub fn mine_window_opened() {
        WorldSkills::for_owner(None, |p| {
            if p.first_dig_waits {
                p.mine_window_ms = 0; // TODO(Library): System.currentTimeMillis()
                p.returned_to_game = false;
            }
        });
    }

    pub fn in_game() {
        WorldSkills::for_owner(None, |p| {
            if p.first_dig_waits && p.mine_window_ms > 0 && !p.returned_to_game {
                p.returned_to_game = true;
            }
        });
    }

    pub fn show_pick() {
        WorldSkills::for_owner(None, |p| {
            if !p.mine_pick_shown {
                p.mine_pick_shown = true;
            }
        });
    }

    pub fn together_in_mine() -> i64 {
        WorldSkills::get().together_in_mine.max(0)
    }

    pub fn plus_together(ticks: i64) -> i64 {
        WorldSkills::for_owner(None, |p| {
            p.together_in_mine = p.together_in_mine.max(0) + ticks;
        });
        Self::together_in_mine()
    }

    pub fn together_became(ticks: i64) {
        WorldSkills::for_owner(None, |p| {
            p.together_in_mine = ticks.max(0);
        });
    }

    pub fn ore_study() -> Vec<String> {
        WorldSkills::get().ore_study.clone()
    }

    pub fn plus_ore(label: &str) -> bool {
        let mut result = false;
        WorldSkills::for_owner(None, |p| {
            if p.ore_study.iter().any(|s| s == label) {
                return;
            }
            p.ore_study.push(label.to_string());
            result = true;
        });
        result
    }

    pub fn first_coal() -> bool {
        WorldSkills::get().first_coal
    }

    pub fn first_coal_said() {
        WorldSkills::for_owner(None, |p| {
            p.first_coal = true;
        });
    }

    pub fn first_iron() -> bool {
        WorldSkills::get().first_iron
    }

    pub fn first_iron_said() {
        WorldSkills::for_owner(None, |p| {
            p.first_iron = true;
        });
    }

    pub fn first_lapis() -> bool {
        WorldSkills::get().first_lapis
    }

    pub fn first_lapis_said() {
        WorldSkills::for_owner(None, |p| {
            p.first_lapis = true;
        });
    }

    pub fn first_ores(iron_was: bool, lapis_was: bool) {
        WorldSkills::for_owner(None, |p| {
            p.first_iron = iron_was;
            p.first_lapis = lapis_was;
        });
    }

    pub fn first_was(ore: &str) -> bool {
        WorldSkills::get().first_ores.iter().any(|s| s == ore)
    }

    pub fn first_said(ore: &str) {
        WorldSkills::for_owner(None, |p| {
            if !p.first_ores.iter().any(|s| s == ore) {
                p.first_ores.push(ore.to_string());
            }
        });
    }

    pub fn firsts_were(ores: Vec<String>) {
        WorldSkills::for_owner(None, |p| {
            p.first_ores = ores;
        });
    }

    pub fn luck() -> i32 {
        let tier = if Self::taken("удача4") {
            4
        } else if Self::taken("удача3") {
            3
        } else if Self::taken("удача2") {
            2
        } else if Self::taken("удача1") {
            1
        } else {
            0
        };
        // TODO(Fork): BoryaSkills::has("удача") -> tier += 1
        tier.min(4)
    }
}

/// Открытые узлы и флаги веток.
pub struct OpenSkills;

impl OpenSkills {
    pub const BORYA: &str = "borya";
    pub const FIGHT: &str = "fight";
    pub const MINE: &str = "mine";

    pub fn opened(branch: &str, id: &str) -> bool {
        WorldSkills::get()
            .opened
            .iter()
            .any(|s| s == &format!("{}.{}", branch, id))
    }

    pub fn open(branch: &str, id: &str) {
        WorldSkills::for_owner(None, |p| {
            Self::open_inside(p, branch, id);
        });
    }

    fn open_inside(p: &mut WorldSkills, branch: &str, id: &str) {
        let key = format!("{}.{}", branch, id);
        if p.opened.iter().any(|s| s == &key) {
            return;
        }
        p.opened.push(key);
    }

    pub fn close_branch(branch: &str) {
        WorldSkills::for_owner(None, |p| {
            Self::close_branch_inside(p, branch);
        });
    }

    fn close_branch_inside(p: &mut WorldSkills, branch: &str) {
        let prefix = format!("{}.", branch);
        p.opened.retain(|s| !s.starts_with(&prefix));
    }

    pub fn tools() -> i32 {
        for tier in (1..=5).rev() {
            if !Self::opened(Self::BORYA, &format!("и{}", tier)) {
                continue;
            }
            return tier;
        }
        0
    }

    pub fn fight() -> bool {
        Self::opened(Self::BORYA, "бой")
    }

    pub fn mine() -> bool {
        Self::opened(Self::BORYA, "шахта")
    }

    pub fn loot() -> bool {
        Self::opened(Self::BORYA, "добыча")
    }
}

/// Ступени веток сад/стадо/дружба/строительство.
pub struct SkillTiers;

impl SkillTiers {
    pub const BRANCHES: [&str; 7] = [
        "borya", "mine", "herd", "garden", "fight", "friend", "build",
    ];

    pub fn tier(branch: &str) -> i32 {
        if branch == "fight" {
            return FightProgress::tier();
        }
        if branch == "mine" {
            return MineProgress::tier();
        }
        if branch == "borya" {
            return OpenSkills::tools().max(1);
        }
        Self::stored(branch)
    }

    fn stored(branch: &str) -> i32 {
        let p = WorldSkills::get();
        match branch {
            "garden" => p.garden_tier.max(0),
            "herd" => p.herd_tier.max(0),
            "friend" => p.friend_tier.max(0),
            "build" => p.build_tier.max(0),
            _ => 1,
        }
    }

    pub fn shown(branch: &str) -> i32 {
        if branch == "fight" {
            return Self::tier(branch).min(FightProgress::shown_tier());
        }
        if branch == "mine" {
            return Self::tier(branch).min(MineProgress::shown_tier());
        }
        if branch == "borya" {
            let p = WorldSkills::get();
            let shown = p.borya_tier_shown.unwrap_or(1);
            return Self::tier(branch).min(shown);
        }
        Self::tier(branch).max(1)
    }

    fn own(branch: &str) -> bool {
        matches!(branch, "fight" | "borya" | "mine")
    }

    pub fn set(branch: &str, n: i32) {
        if Self::own(branch) {
            return;
        }
        let tier = n.clamp(1, 3);
        WorldSkills::for_owner(None, |p| match branch {
            "garden" => p.garden_tier = tier,
            "herd" => p.herd_tier = tier,
            "friend" => p.friend_tier = tier,
            "build" => p.build_tier = tier,
            _ => return,
        });
        Self::show(branch, tier);
    }

    pub fn increase(branch: &str) -> bool {
        if Self::own(branch) {
            return false;
        }
        let tier = Self::tier(branch);
        if tier >= 3 {
            return false;
        }
        WorldSkills::for_owner(None, |p| match branch {
            "garden" => p.garden_tier = tier + 1,
            "herd" => p.herd_tier = tier + 1,
            "friend" => p.friend_tier = tier + 1,
            "build" => p.build_tier = tier + 1,
            _ => return,
        });
        Self::show(branch, tier + 1);
        true
    }

    pub fn show(branch: &str, n: i32) {
        let tier = Self::tier(branch).max(1).min(n);
        if branch == "fight" {
            FightProgress::show_tier(tier);
            return;
        }
        if branch == "mine" {
            MineProgress::show_tier(tier);
            return;
        }
        if branch == "borya" {
            WorldSkills::for_owner(None, |p| {
                p.borya_tier_shown = Some(tier);
            });
            return;
        }
        WorldSkills::for_owner(None, |p| match branch {
            "garden" => p.garden_tier = tier,
            "herd" => p.herd_tier = tier,
            "friend" => p.friend_tier = tier,
            "build" => p.build_tier = tier,
            _ => return,
        });
    }

    pub fn exists(branch: &str) -> bool {
        Self::BRANCHES.contains(&branch)
    }
}

/// Серверные цепочки узлов: чей предыдущий.
pub struct ЦепочкиУзлов;

const PRED: [(&str, &str); 36] = [
    ("fight:м2", "fight:м1"),
    ("fight:м3", "fight:м2"),
    ("fight:м4", "fight:м3"),
    ("fight:м5", "fight:м4"),
    ("fight:б2", "fight:б1"),
    ("fight:б3", "fight:б2"),
    ("fight:б4", "fight:б3"),
    ("fight:арбалет", "fight:лук"),
    ("fight:меткость", "fight:лук"),
    ("fight:размах", "fight:м1"),
    ("fight:булава", "fight:м5"),
    ("mine:к2", "mine:к1"),
    ("mine:к3", "mine:к2"),
    ("mine:к4", "mine:к3"),
    ("mine:к5", "mine:к4"),
    ("mine:сам", "mine:к3"),
    ("mine:удача2", "mine:удача1"),
    ("mine:удача3", "mine:удача2"),
    ("mine:удача4", "mine:удача3"),
    ("mine:находки", "mine:сам"),
    ("herd:wheat", "herd:wheat_seeds"),
    ("herd:carrot", "herd:wheat"),
    ("herd:golden_carrot", "herd:golden_carrot"),
    ("herd:enchanted_golden_apple", "herd:golden_carrot"),
    ("garden:stone_hoe", "garden:wooden_hoe"),
    ("garden:iron_hoe", "garden:stone_hoe"),
    ("garden:diamond_hoe", "garden:iron_hoe"),
    ("garden:netherite_hoe", "garden:diamond_hoe"),
    ("friend:heart_2", "friend:heart_1"),
    ("friend:heart_3", "friend:heart_2"),
    ("friend:heart_4", "friend:heart_3"),
    ("friend:heart_5", "friend:heart_4"),
    ("build:bricks", "build:oak_log"),
    ("build:iron_pickaxe", "build:bricks"),
    ("build:chest", "build:iron_pickaxe"),
    ("build:diamond_block", "build:chest"),
];

const KNOWN: [&str; 49] = [
    "fight:м1",
    "fight:м2",
    "fight:м3",
    "fight:м4",
    "fight:м5",
    "fight:б1",
    "fight:б2",
    "fight:б3",
    "fight:б4",
    "fight:лук",
    "fight:скелеты",
    "fight:крипер",
    "fight:арбалет",
    "fight:меткость",
    "fight:размах",
    "fight:щит",
    "fight:прыжок",
    "fight:булава",
    "mine:к1",
    "mine:к2",
    "mine:к3",
    "mine:к4",
    "mine:к5",
    "mine:сам",
    "mine:удача1",
    "mine:удача2",
    "mine:удача3",
    "mine:удача4",
    "mine:находки",
    "herd:wheat_seeds",
    "herd:wheat",
    "herd:carrot",
    "herd:golden_carrot",
    "herd:enchanted_golden_apple",
    "garden:wooden_hoe",
    "garden:stone_hoe",
    "garden:iron_hoe",
    "garden:diamond_hoe",
    "garden:netherite_hoe",
    "friend:heart_1",
    "friend:heart_2",
    "friend:heart_3",
    "friend:heart_4",
    "friend:heart_5",
    "build:oak_log",
    "build:bricks",
    "build:iron_pickaxe",
    "build:chest",
    "build:diamond_block",
];

impl ЦепочкиУзлов {
    pub fn predecessor(branch: &str, id: &str) -> Option<String> {
        let key = format!("{}:{}", branch, id);
        PRED.iter().find_map(|(k, v)| {
            if *k == key {
                v.strip_prefix(&format!("{}:", branch))
                    .map(|s| s.to_string())
            } else {
                None
            }
        })
    }

    pub fn known(branch: &str, id: &str) -> bool {
        KNOWN.iter().any(|k| *k == &format!("{}:{}", branch, id))
    }

    pub fn can_buy(branch: &str, id: &str) -> bool {
        if !Self::known(branch, id) {
            return false;
        }
        match Self::predecessor(branch, id) {
            None => true,
            Some(pred) => OpenSkills::opened(branch, &pred),
        }
    }
}

/// Регистрация серверной части навыков (сохранение, тик, заряд Бори).
pub fn register(registrar: &mut dyn Registrar) {
    let _ = registrar;
    ServerWorldEvents::LOAD.register(|host, dimension| {
        if dimension == "minecraft:overworld" {
            let _ = WorldSkills::open_world(host);
        }
    });
    ServerLifecycleEvents::SERVER_STOPPED.register(|host| {
        save_world(host);
        *ROOT.lock().unwrap() = None;
        SAVE_TICK.store(0, Ordering::Relaxed);
        CURRENT.with(|c| *c.borrow_mut() = None);
        STACK.with(|s| *s.borrow_mut() = Vec::new());
    });
    ServerTickEvents::END_SERVER_TICK.register(|host| {
        BoryaProgress::tick(host);
        if SAVE_TICK.fetch_add(1, Ordering::Relaxed) % 20 == 19 {
            save_world(host);
        }
    });
}

fn save_world(host: &mut dyn ServerHost) {
    let Some(root) = ROOT.lock().unwrap().clone() else {
        return;
    };
    let result = host
        .get_data_storage()
        .get_or_create(Factory(WorldSkills::fresh, load_skills), SAVED_NAME)
        .and_then(|mut entry| {
            entry.value = root;
            entry.set_dirty()
        });
    if let Err(error) = result {
        eprintln!("mcfriend: skills save: {error:?}");
    }
}

#[cfg(test)]
mod integration_tests {
    use super::*;

    #[test]
    fn lifetime_starts_with_borya_and_recovers_after_clock_jumps() {
        let mut profile = WorldSkills::fresh();
        advance_clock(&mut profile, 500);
        assert_eq!(profile.lived, -1);
        profile.lived = 0;
        profile.hours_was = 500;
        advance_clock(&mut profile, 2000);
        assert_eq!((profile.lived, profile.hours_was), (0, 2000));
        advance_clock(&mut profile, 2001);
        assert_eq!(profile.lived, 1);
    }

    #[test]
    fn root_and_owner_mutations_survive_serialization() {
        *ROOT.lock().unwrap() = Some(WorldSkills::default());
        WorldSkills::for_owner(None, |root| root.fight_points = 2);
        WorldSkills::for_owner(Some(7), |profile| profile.mine_points = 3);
        let root = WorldSkills::root();
        let mut tag = Compound::new();
        SavedData::save(&root, &mut tag).unwrap();
        let loaded = WorldSkills::read(&tag);
        assert_eq!(loaded.fight_points, 2);
        assert_eq!(loaded.profiles.get(&7).unwrap().mine_points, 3);
        *ROOT.lock().unwrap() = None;
    }
}

// helpers

fn i32_tag(tag: &Compound, key: &str) -> i32 {
    tag.get(&key.into())
        .and_then(|t| if let Tag::Int(v) = t { Some(*v) } else { None })
        .unwrap_or(0)
}

fn i64_tag(tag: &Compound, key: &str) -> i64 {
    tag.get(&key.into())
        .and_then(|t| if let Tag::Long(v) = t { Some(*v) } else { None })
        .unwrap_or(0)
}

fn bool_tag(tag: &Compound, key: &str) -> bool {
    tag.get(&key.into())
        .and_then(|t| {
            if let Tag::Byte(v) = t {
                Some(*v != 0)
            } else {
                None
            }
        })
        .unwrap_or(false)
}

fn strings(tag: &Compound, key: &str) -> Vec<String> {
    let mut result = Vec::new();
    if let Some(Tag::List(list)) = tag.get(&key.into()) {
        for t in list {
            if let Tag::String(s) = t {
                if let Ok(s) = s.to_string() {
                    result.push(s);
                }
            }
        }
    }
    result
}

fn ints(tag: &Compound, key: &str) -> Vec<i32> {
    let mut result = Vec::new();
    if let Some(Tag::List(list)) = tag.get(&key.into()) {
        for t in list {
            if let Tag::Int(v) = t {
                result.push(*v);
            }
        }
    }
    result
}

fn contains(tag: &Compound, key: &str) -> bool {
    tag.get(&key.into()).is_some()
}

fn if_contains(tag: &Compound, key: &str, value: Vec<String>) -> Vec<String> {
    if tag.get(&key.into()).is_some() {
        value
    } else {
        Vec::new()
    }
}

fn max0(v: i32) -> i32 {
    v.max(0)
}
