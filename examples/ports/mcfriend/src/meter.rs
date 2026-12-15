//! # Шкалы состояния Бори: Meter, Meters, Tiredness
//!
//! Java → Rust (таблица соответствия):
//! | Java | Rust | Status |
//! | net.donila.friend.meter.Meter | src/meter.rs::Meter | full |
//! | net.donila.friend.meter.Meters | src/meter.rs::Meters | full |
//! | net.donila.friend.meter.Meters.Change | src/meter.rs::Change | full |
//! | net.donila.friend.meter.Tiredness | src/meter.rs::Tiredness | partial (нет BoryaEntity; тик принимает флаги активности и ссылки на шкалы) |
//! | net.donila.friend.nodes.built.Belts | — | stub (константы поясов вlined; см. Meter::new edges) |
//!
//! TODO(Library): System.currentTimeMillis / ServerWorld.getTimeOfDay — нет в mod_api;
//! вызовы сообщают время суток извне.
//! TODO(Fork): engine/src/player.rs — методы копает/дерётся/кладёт/усталость/вОбмороке/уровеньВыносливости,
//! передаваемые в Tiredness::tick.

use horizon_core_api::saved::{Factory, LevelData, SavedData};
use mod_api::{Compound, ServerHost, Tag};

const TICKS_PER_MINUTE: f64 = 1200.0;

/// Одна шкала: значение, минимум, максимум, пояса (edges), скорость изменения в минуту.
pub struct Meter {
    pub name: String,
    min: f64,
    max: f64,
    edges: Vec<f64>,
    value: f64,
    per_minute: f64,
    speed: f64,
}

impl Meter {
    pub fn new(name: &str, min: f64, max: f64, start: f64, per_minute: f64, edges: &[f64]) -> Self {
        Self {
            name: name.to_string(),
            min,
            max,
            edges: edges.to_vec(),
            value: start.clamp(min, max),
            per_minute,
            speed: 1.0,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn value(&self) -> f64 {
        self.value
    }
    pub fn min(&self) -> f64 {
        self.min
    }
    pub fn max(&self) -> f64 {
        self.max
    }
    pub fn edges(&self) -> &[f64] {
        &self.edges
    }
    pub fn level(&self) -> usize {
        let mut level = 0usize;
        for &edge in &self.edges {
            if self.value >= edge {
                level += 1;
            }
        }
        level
    }
    pub fn levels(&self) -> usize {
        self.edges.len() + 1
    }
    pub fn set(&mut self, to: f64) {
        self.value = to.clamp(self.min, self.max);
    }
    pub fn add(&mut self, how_much: f64) {
        self.set(self.value + how_much);
    }
    pub fn drain(&mut self) {
        if self.per_minute == 0.0 || self.speed == 0.0 {
            return;
        }
        self.set(self.value - self.per_minute * self.speed / TICKS_PER_MINUTE);
    }
    pub fn per_minute(&self) -> f64 {
        self.per_minute
    }
    pub fn set_per_minute(&mut self, how_much: f64) {
        self.per_minute = how_much;
    }
    pub fn speed(&self) -> f64 {
        self.speed
    }
    pub fn set_speed(&mut self, multiplier: f64) {
        self.speed = multiplier.max(0.0);
    }
}

/// Набор шкал одного Бори с отслеживанием изменения уровня пояса.
pub struct Meters {
    all: Vec<Meter>,
    was_level: std::collections::HashMap<String, usize>,
}

impl Meters {
    pub fn new() -> Self {
        Self {
            all: Vec::new(),
            was_level: std::collections::HashMap::new(),
        }
    }

    pub fn for_borya(
        satiety_per_minute: f64,
        attention_per_minute: f64,
        energy_per_minute: f64,
    ) -> Self {
        let mut m = Self::new();
        m.add(Meter::new(
            "сытость",
            0.0,
            10.0,
            10.0,
            satiety_per_minute,
            &[3.0, 5.0, 7.0],
        ));
        m.add(Meter::new(
            "отношения",
            0.0,
            10.0,
            5.0,
            0.0,
            &[1.0, 4.0, 6.0, 8.0],
        ));
        m.add(Meter::new(
            "желание внимания",
            0.0,
            10.0,
            0.0,
            -attention_per_minute,
            &[],
        ));
        m.add(Meter::new(
            "энергия",
            0.0,
            10.0,
            10.0,
            energy_per_minute,
            &[1.0, 3.0, 5.0],
        ));
        m
    }

    pub fn add(&mut self, meter: Meter) {
        let level = meter.level();
        self.was_level.insert(meter.name.clone(), level);
        self.all.push(meter);
    }

    pub fn get(&self, name: &str) -> Option<&Meter> {
        self.all.iter().find(|m| m.name == name)
    }

    pub fn get_mut(&mut self, name: &str) -> Option<&mut Meter> {
        self.all.iter_mut().find(|m| m.name == name)
    }

    pub fn value(&self, name: &str) -> f64 {
        self.get(name).map_or(0.0, |m| m.value())
    }

    pub fn level(&self, name: &str) -> isize {
        self.get(name).map_or(-1, |m| m.level() as isize)
    }

    pub fn set(&mut self, name: &str, to: f64) -> bool {
        match self.get_mut(name) {
            Some(m) => {
                m.set(to);
                let level = m.level();
                self.was_level.insert(name.to_string(), level);
                true
            }
            None => false,
        }
    }

    pub fn all(&self) -> &[Meter] {
        &self.all
    }

    /// Тик всех шкал. Возвращает изменения уровня пояса.
    pub fn tick(&mut self) -> Vec<Change> {
        let mut changes = Vec::new();
        for meter in &mut self.all {
            meter.drain();
            let now = meter.level();
            let was = self.was_level.get(&meter.name).copied().unwrap_or(now);
            if now != was {
                self.was_level.insert(meter.name.clone(), now);
                changes.push(Change {
                    meter: meter.name.clone(),
                    from: was as isize,
                    to: now as isize,
                });
            }
        }
        changes
    }

    pub fn save(&self, tag: &mut Compound) {
        let mut mine = Compound::new();
        for meter in &self.all {
            // TODO(Library): проверить вариант тега для f64 в mod_api::Compound (Tag::Double).
            mine.insert(
                meter.name.as_str().into(),
                Tag::Double(meter.value().to_bits()),
            );
        }
        tag.insert("Показатели".into(), Tag::Compound(mine));
    }

    pub fn load(&mut self, tag: &Compound) {
        let Some(Tag::Compound(mine)) = tag.get(&"Показатели".into()) else {
            return;
        };
        for meter in &mut self.all {
            if let Some(value) = mine.get(&meter.name.as_str().into()) {
                let value = match value {
                    Tag::Double(v) => Some(f64::from_bits(*v)),
                    Tag::Float(v) => Some(f32::from_bits(*v) as f64),
                    _ => None,
                };
                if let Some(value) = value.filter(|v| v.is_finite()) {
                    meter.set(value);
                }
            }
            self.was_level.insert(meter.name.clone(), meter.level());
        }
    }
}

/// Изменение уровня пояса шкалы за один тик.
pub struct Change {
    pub meter: String,
    pub from: isize,
    pub to: isize,
}

impl Change {
    pub fn down(&self) -> bool {
        self.to < self.from
    }
}

/// Усталость: тик шкалы энергии от активности, сон, обморок, голод.
///
/// Частично: оригинальный tick(BoryaEntity) зависит от engine-специфичных
/// методов сущности. Здесь сигнатура принимает флаги активности и ссылки на
/// шкалы; вызывающий код (движок) подставляет реальные значения.
pub struct Tiredness {
    pub taken_from_hunger: f64,
    was_day: i64,
    pub resting: bool,
    pub refused_follow: bool,
}

impl Tiredness {
    pub const DIG: f64 = 2.0;
    pub const BUILD: f64 = 1.5;
    pub const SWIM: f64 = 1.5;
    pub const SPRINT: f64 = 1.1;
    pub const HUNGRY: f64 = 1.2;
    pub const VERY_HUNGRY: f64 = 2.0;
    pub const NIGHT_TICKS: f64 = 10918.0;
    pub const PER_TICK_SLEEP: f64 = 9.159186664224216e-4;
    pub const TIRED: f64 = 3.0;
    pub const EXHAUSTED: f64 = 1.0;
    pub const RESTED: f64 = 5.0;

    pub fn new() -> Self {
        Self {
            taken_from_hunger: 0.0,
            was_day: -1,
            resting: false,
            refused_follow: false,
        }
    }

    /// Тик усталости. `now` — время суток мира (тики), `energy` — шкала энергии,
    /// `satiety` — значение шкалы сытости, остальные флаги — активность Бори.
    pub fn tick(
        &mut self,
        now: i64,
        energy: &mut Meter,
        satiety: f64,
        digging: bool,
        fighting: bool,
        placing: bool,
        in_water_moving: bool,
        sprinting: bool,
        sleeping: bool,
        fainted: bool,
        heal_while_sleeping: bool,
    ) {
        let passed = if self.was_day < 0 {
            1
        } else {
            now - self.was_day
        };
        self.was_day = now;

        if energy.value() <= Self::EXHAUSTED {
            self.resting = true;
        } else if energy.value() >= Self::RESTED {
            self.resting = false;
            self.refused_follow = false;
        }

        if fainted {
            energy.set_speed(0.0);
            energy.add(8.333333333333334e-4);
            if passed > 400 && energy.value() < 3.0 {
                energy.set(3.0);
            }
            return;
        }
        // TODO(Fork): engine/src/player.rs — who.вОбмороке().
        if false {
            energy.set_speed(0.0);
            return;
        }
        if sleeping {
            let slept = passed.max(1);
            energy.set_speed(0.0);
            energy.add(Self::PER_TICK_SLEEP * slept as f64);
            if heal_while_sleeping {
                // TODO(Library): who.heal(max_health * slept / 10918).
            }
            return;
        }

        let mut work: f64 = 1.0;
        if digging || fighting {
            work = work.max(2.0);
        }
        if placing {
            work = work.max(1.5);
        }
        if in_water_moving {
            work = work.max(1.5);
        }
        if sprinting {
            work = work.max(1.1);
        }

        let hunger = if satiety < 2.0 {
            Self::VERY_HUNGRY
        } else if satiety < 5.0 {
            Self::HUNGRY
        } else {
            1.0
        };
        // TODO(Fork): engine/src/player.rs — who.уровеньВыносливости().
        let stamina = 1.0; // 1.0 - 0.07 * who.уровеньВыносливости()
        energy.set_speed(work * hunger * 0.3_f64.max(stamina));

        if energy.value() > energy.min() {
            self.taken_from_hunger +=
                energy.per_minute() * work * (hunger - 1.0) / TICKS_PER_MINUTE;
        }
    }

    pub fn ate(&mut self, energy: Option<&mut Meter>) {
        if let Some(mut energy) = energy.filter(|_| self.taken_from_hunger > 0.0) {
            energy.add(self.taken_from_hunger);
        }
        self.taken_from_hunger = 0.0;
    }

    pub fn taken_from_hunger(&self) -> f64 {
        self.taken_from_hunger
    }

    pub fn tired(energy: &Meter) -> bool {
        energy.value() < Self::TIRED
    }
    pub fn exhausted(energy: &Meter) -> bool {
        energy.value() <= Self::EXHAUSTED
    }
    pub fn resting(&self, energy: &Meter) -> bool {
        Self::exhausted(energy) || (self.resting && energy.value() < Self::RESTED)
    }
    pub fn walk(&self, energy: &Meter) -> bool {
        Self::tired(energy) || self.resting(energy)
    }

    pub fn refused_follow(&self) -> bool {
        self.refused_follow
    }
    pub fn set_refused_follow(&mut self, refused: bool) {
        self.refused_follow = refused;
    }

    pub fn save(&self, tag: &mut Compound) {
        tag.insert(
            "отнялГолод".into(),
            Tag::Double(self.taken_from_hunger.to_bits()),
        );
        tag.insert("отдыхает".into(), Tag::Byte(self.resting as i8));
        tag.insert("отказалЗаМной".into(), Tag::Byte(self.refused_follow as i8));
    }

    pub fn load(&mut self, tag: &Compound) {
        let lost = tag
            .get(&"отнялГолод".into())
            .and_then(|t| {
                if let Tag::Double(v) = t {
                    Some(f64::from_bits(*v))
                } else {
                    None
                }
            })
            .unwrap_or(0.0);
        self.taken_from_hunger = if lost.is_finite() { lost.max(0.0) } else { 0.0 };
        self.resting = tag
            .get(&"отдыхает".into())
            .and_then(|t| {
                if let Tag::Byte(v) = t {
                    Some(*v != 0)
                } else {
                    None
                }
            })
            .unwrap_or(false);
        self.refused_follow = tag
            .get(&"отказалЗаМной".into())
            .and_then(|t| {
                if let Tag::Byte(v) = t {
                    Some(*v != 0)
                } else {
                    None
                }
            })
            .unwrap_or(false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn meter_levels_and_clamp() {
        let mut m = Meter::new("е", 0.0, 10.0, 5.0, 0.0, &[3.0, 6.0]);
        assert_eq!(m.level(), 1);
        m.add(-4.0);
        assert_eq!(m.value(), 1.0);
        m.add(-100.0);
        assert_eq!(m.value(), 0.0);
        assert_eq!(m.level(), 0);
    }

    #[test]
    fn meters_change_detection() {
        let mut ms = Meters::for_borya(0.0, 0.0, 0.0);
        assert_eq!(ms.tick().len(), 0);
        ms.get_mut("энергия").unwrap().set(2.0);
        let changes = ms.tick();
        assert_eq!(changes.len(), 1);
        assert_eq!((changes[0].from, changes[0].to), (3, 1));
    }

    #[test]
    fn original_borya_meter_belts() {
        let meters = Meters::for_borya(0.0, 0.0, 0.0);
        assert_eq!(meters.get("сытость").unwrap().edges(), &[3.0, 5.0, 7.0]);
        assert_eq!(
            meters.get("отношения").unwrap().edges(),
            &[1.0, 4.0, 6.0, 8.0]
        );
        assert_eq!(meters.level("отношения"), 2);
    }

    #[test]
    fn tiredness_round_trip() {
        let mut t = Tiredness::new();
        t.taken_from_hunger = 1.5;
        t.resting = true;
        let mut tag = Compound::new();
        t.save(&mut tag);
        let mut t2 = Tiredness::new();
        t2.load(&tag);
        assert!((t2.taken_from_hunger - 1.5).abs() < f64::EPSILON);
        assert!(t2.resting);
    }
}
