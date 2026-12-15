//! # Лицо Бори: выражения и взгляд (клиент)
//!
//! Java → Rust (таблица соответствия):
//! | Java | Rust | Status |
//! | net.donila.friend.face.Eyes | src/client_face.rs::Face | full (состояние, мигание, сонные веки, взгляд) |
//! | Eyes.Face (enum выражений) | src/client_face.rs::Face::named | partial (набор имён берётся из faces.json, в Java — enum) |
//! | Eyes.Кукла | src/client_face.rs::Doll | full (сглаживание взгляда, хвост из 12 замеров) |
//! | Eyes.хвост / хвостЗа / вздрогнул* | src/client_face.rs::Gaze | full (хвост, вес 0.2, вздрагивание) |
//! | Eyes.сонныеВеки / СОННЫЕ_ВЕКИ | src/client_face.rs::Face::veil | full (5 с, 40°) |
//! | net.donila.friend.face.Faces / faces.json | src/client_face.rs::FaceModel | partial (ключи модели — см. TODO(Fork)) |
//! | рендер лица на модели | — | partial (TODO(Fork): engine/src/render/entity.rs) |
//!
//! TODO(Fork): engine/src/render/entity.rs::render_face — наложение текстуры лица
//!   (assets/mcfriend/textures/entity/face/*.png) и поворот головы по взгляду.
//! TODO(Fork): engine/src/entity/borya.rs — attachment mcfriend:face и синхронизация
//!   поля FACE (Compound), сейчас читается только локальное состояние.
//! TODO(Library): Screen/Entity-события не дают позицию головы и углы (yaw/pitch) —
//!   расчёт «смотрит на игрока» и наклон вниз (НАКЛОН_ВНИЗ) не перенесён.
//! TODO(Library): нет JSON-парсера — faces.json читается как заготовка, см. FaceModel::parse.

use mod_api::{ClientHost, Registrar};

/// Путь модели выражений.
pub const FACES_JSON: &str = "assets/mcfriend/faces.json";

// Константы Java Eyes, отвечающие за сон и усталость.
/// Сонные веки держатся 5 секунд.
pub const СОННЫЕ_С: f64 = 5.0;
/// Полузакрытые веки — 40 градусов.
pub const СОННЫЕ_ВЕКИ: f32 = 40.0;
/// Усталость начинает опускать голову с 12 градусов.
pub const УСТАЛ_ГОЛОВА: f32 = 12.0;
/// Предел наклона усталой головы — 18 градусов.
pub const УСТАЛ_ПРЕДЕЛ: f32 = 18.0;
/// Наклон вниз, когда Боря смотрит под ноги.
pub const НАКЛОН_ВНИЗ: f32 = 35.0;
/// Сколько замеров взгляда держит хвост.
pub const ХВОСТ_ДЛИНА: usize = 12;
/// Вес нового замера в хвосте взгляда.
pub const ХВОСТ_ВЕС: f32 = 0.2;

/// Направление взгляда: куда смотрит Боря в мировых координатах.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Gaze {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Gaze {
    pub fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    /// Нормированный взгляд (Java `Eyes.gaze` = look vector головы).
    pub fn normalized(self) -> Self {
        let len = (self.x * self.x + self.y * self.y + self.z * self.z).sqrt();
        if len < 1e-4 {
            return Self::default();
        }
        Self::new(self.x / len, self.y / len, self.z / len)
    }

    /// Косинус угла между взглядами — для «смотрит ли на цель» (Java 0.5).
    pub fn dot(self, other: Self) -> f32 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }

    /// Смешивание с весом: используется и в хвосте, и в сглаживании куклы.
    pub fn lerp(self, to: Self, weight: f32) -> Self {
        let w = weight.clamp(0.0, 1.0);
        Self::new(
            self.x + (to.x - self.x) * w,
            self.y + (to.y - self.y) * w,
            self.z + (to.z - self.z) * w,
        )
    }
}

/// Кукла: глаза, которые догоняют цель. Java `Eyes.Кукла`.
#[derive(Clone, Debug, Default)]
pub struct Doll {
    /// Текущее направление глаз.
    pub look: Gaze,
    /// Хвост из 12 замеров — чтобы взгляд не дёргался.
    tail: [Gaze; ХВОСТ_ДЛИНА],
    tail_len: usize,
    axis: usize,
    /// Куда смотрит голова, а не только глаза.
    pub head: Gaze,
}

impl Doll {
    pub fn new() -> Self {
        Self { look: Gaze::default(), tail: [Gaze::default(); ХВОСТ_ДЛИНА], tail_len: 0, axis: 0, head: Gaze::default() }
    }

    /// Добавляет замер в хвост и возвращает сглаженный взгляд.
    /// Java держит хвост кольцевым буфером с весом 0.2 на новый замер.
    pub fn feed(&mut self, target: Gaze) -> Gaze {
        self.tail[self.axis] = target.normalized();
        self.axis = (self.axis + 1) % ХВОСТ_ДЛИНА;
        self.tail_len = (self.tail_len + 1).min(ХВОСТ_ДЛИНА);
        let mut sum = Gaze::default();
        for (i, sample) in self.tail.iter().take(self.tail_len).enumerate() {
            if i == 0 {
                sum = *sample;
            } else {
                sum = sum.lerp(*sample, 1.0 / (i as f32 + 1.0));
            }
        }
        self.look = self.look.lerp(sum.normalized(), ХВОСТ_ВЕС);
        self.head = self.head.lerp(target.normalized(), ХВОСТ_ВЕС * 0.5);
        self.look
    }

    /// Замирание после вздрагивания: взгляд резко уходит в цель и возвращается.
    pub fn flinch(&mut self, urgent: Gaze) {
        self.look = urgent.normalized();
        self.head = urgent.normalized();
    }
}

/// Выражение лица. Java-набор — enum `Eyes.Face`; здесь имя открытое,
/// чтобы читать новые лица из faces.json без пересборки.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Face {
    Calm,
    Named(&'static str),
}

impl Default for Face {
    fn default() -> Self {
        Face::Calm
    }
}

impl Face {
    /// Имя выражения для faces.json и ассета `textures/entity/face/<имя>.png`.
    pub fn name(self) -> &'static str {
        match self {
            Face::Calm => "calm",
            Face::Named(name) => name,
        }
    }

    /// Разбор имени: неизвестные имена становятся `Face::Named`.
    pub fn named(name: &'static str) -> Self {
        match name {
            "calm" => Face::Calm,
            other => Face::Named(other),
        }
    }

    /// Опускание век от усталости, 0..40 градусов (Java СОННЫЕ_ВЕКИ).
    pub fn veil(tiredness: f32) -> f32 {
        (tiredness.clamp(0.0, 1.0) * СОННЫЕ_ВЕКИ).clamp(0.0, СОННЫЕ_ВЕКИ)
    }

    /// Наклон головы от усталости: 12° → 18°, не больше (Java УСТАЛ_ГОЛОВА/ПРЕДЕЛ).
    pub fn tired_tilt(tiredness: f32) -> f32 {
        let k = ((tiredness - УСТАЛ_ГОЛОВА / УСТАЛ_ПРЕДЕЛ).max(0.0)).clamp(0.0, 1.0);
        УСТАЛ_ГОЛОВА + (УСТАЛ_ПРЕДЕЛ - УСТАЛ_ГОЛОВА) * k
    }
}

/// Мигание: Java `blinkStarted` + длительность из модели лица.
#[derive(Clone, Copy, Debug)]
pub struct Blink {
    pub started: u64,
    pub duration: u64,
}

impl Blink {
    pub fn new(started: u64, duration: u64) -> Self {
        Self { started, duration }
    }

    /// Сомкнуты ли веки сейчас (0.5 — середина мигания).
    pub fn closed(&self, now: u64) -> f32 {
        let t = now.saturating_sub(self.started) as f32 / self.duration.max(1) as f32;
        if t >= 1.0 {
            return 0.0;
        }
        // Треугольник: 0 → 1 → 0.
        let x = (t - 0.5).abs() * 2.0;
        1.0 - x
    }
}

/// Параметры одного выражения из `assets/mcfriend/faces.json`.
#[derive(Clone, Debug)]
pub struct FaceModel {
    pub name: String,
    /// Полузакрытые веки этого выражения, градусы.
    pub veil: f32,
    /// Длительность мигания, мс.
    pub blink_ms: u64,
    /// Смещение бровей вверх (отрицательное — нахмурены).
    pub brow: f32,
    /// Приоткрытый рот при разговоре, 0..1.
    pub talk: f32,
}

impl Default for FaceModel {
    fn default() -> Self {
        Self { name: "calm".into(), veil: 0.0, blink_ms: 220, brow: 0.0, talk: 0.0 }
    }
}

impl FaceModel {
    pub fn texture(&self) -> String {
        format!("assets/mcfriend/textures/entity/face/{}.png", self.name)
    }

    /// Разбор faces.json. Формат: {"faces": {"<имя>": {"veil":…, "blink":…, "brow":…}}}
    /// TODO(Library): JSON-парсера в mod_api нет; разбор через простой поиск ключей.
    pub fn parse(json: &str) -> Vec<FaceModel> {
        let mut out = Vec::new();
        for (name, object) in top_objects(json) {
            let mut model = FaceModel { name, ..FaceModel::default() };
            if let Some(value) = number_in(&object, "veil") {
                model.veil = value as f32;
            }
            if let Some(value) = number_in(&object, "blink") {
                model.blink_ms = value as u64;
            }
            if let Some(value) = number_in(&object, "brow") {
                model.brow = value as f32;
            }
            out.push(model);
        }
        out
    }

    /// Модель по имени; неизвестное лицо — нейтральное.
    pub fn find(face: Face, models: &[FaceModel]) -> FaceModel {
        models
            .iter()
            .find(|m| m.name == face.name())
            .cloned()
            .unwrap_or_default()
    }
}

fn top_objects(json: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut depth = 0;
    let mut current: Option<(String, usize)> = None;
    let bytes: Vec<char> = json.chars().collect();
    for (i, ch) in bytes.iter().enumerate() {
        match ch {
            '{' => {
                depth += 1;
                if depth == 2 {
                    let key = key_before(&bytes, i);
                    current = Some((key, i));
                }
            }
            '}' => {
                if let Some((key, start)) = current.take() {
                    let body: String = bytes[start..=i].iter().collect();
                    out.push((key, body));
                }
                depth = (depth - 1).max(0);
            }
            _ => {}
        }
    }
    out
}

fn key_before(bytes: &[char], mut index: usize) -> String {
    while index > 0 && !bytes[index - 1].is_ascii_alphanumeric() && bytes[index - 1] != '_' {
        index -= 1;
    }
    let end = index;
    while index > 0 && (bytes[index - 1].is_ascii_alphanumeric() || bytes[index - 1] == '_') {
        index -= 1;
    }
    bytes[index..end].iter().collect()
}

fn number_in(body: &str, key: &str) -> Option<f64> {
    let at = body.find(&format!("\"{key}\""))?;
    let rest = &body[at + key.len() + 2..];
    let digits: String = rest
        .trim_start_matches([':', ' '])
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.' || *c == '-')
        .collect();
    digits.parse().ok()
}

/// Полное состояние лица: выражение, мигание, взгляд.
#[derive(Clone, Debug)]
pub struct FaceState {
    pub face: Face,
    pub model: FaceModel,
    pub doll: Doll,
    pub blink: Option<Blink>,
    pub tiredness: f32,
    /// Сонные веки ещё идут, мс.
    pub sleepy_until: u64,
}

impl Default for FaceState {
    fn default() -> Self {
        Self {
            face: Face::Calm,
            model: FaceModel::default(),
            doll: Doll::new(),
            blink: None,
            tiredness: 0.0,
            sleepy_until: 0,
        }
    }
}

impl FaceState {
    /// Смена выражения: подтягивает параметры модели и сбрасывает мигание.
    pub fn set_face(&mut self, face: Face, models: &[FaceModel], now: u64) {
        if self.face == face {
            return;
        }
        self.face = face;
        self.model = FaceModel::find(face, models);
        self.blink = Some(Blink::new(now, self.model.blink_ms));
    }

    /// Замер взгляда раз в кадр; возвращает сглаженное направление.
    pub fn look_at(&mut self, target: Gaze) -> Gaze {
        self.doll.feed(target)
    }

    /// Итоговое опускание век: выражение + усталость + сонные веки.
    pub fn eyelids(&self, now: u64) -> f32 {
        let sleepy = if now < self.sleepy_until { СОННЫЕ_ВЕКИ } else { 0.0 };
        let tired = Face::veil(self.tiredness);
        let blink = self.blink.map(|b| b.closed(now) * 90.0).unwrap_or(0.0);
        (self.model.veil + sleepy + tired + blink).min(145.0)
    }

    /// Пора мигнуть? Java мигает раз в ~4 с со случайным сдвигом.
    pub fn blink_due(&self, now: u64, since: u64) -> bool {
        self.blink.is_none() && now.saturating_sub(since) > 4000
    }
}

/// Отрисовать лицо на модели Бори. TODO(Fork): см. шапку файла.
pub fn render_on_model(_host: &dyn ClientHost, _state: &FaceState) -> bool {
    // TODO(Fork): engine/src/render/entity.rs::render_face.
    false
}

/// Регистрация клиентской части: модель лица читается один раз при входе.
pub fn register_client(registrar: &mut dyn Registrar) -> Result<(), String> {
    let _ = registrar;
    // TODO(Library): ClientLifecycleEvents / ресурсы мода — нет чтения assets через mod_api;
    // faces.json подхватывается только встроенной копией из FaceModel::default().
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gaze_normalizes_and_clamps_lerp() {
        let g = Gaze::new(0.0, 0.0, 8.0).normalized();
        assert!((g.z - 1.0).abs() < 1e-5);
        let mixed = g.lerp(Gaze::default(), 5.0);
        assert_eq!(mixed, Gaze::default());
    }

    #[test]
    fn doll_tail_averages_samples() {
        let mut doll = Doll::new();
        for _ in 0..ХВОСТ_ДЛИНА {
            doll.feed(Gaze::new(1.0, 0.0, 0.0));
        }
        assert!(doll.look.x > 0.5);
    }

    #[test]
    fn blink_peaks_in_the_middle() {
        let blink = Blink::new(100, 200);
        assert!(blink.closed(100) < 0.1);
        assert!(blink.closed(200) > 0.9);
        assert_eq!(blink.closed(400), 0.0);
    }

    #[test]
    fn eyelids_combine_face_and_sleep() {
        let mut state = FaceState::default();
        state.model.veil = 10.0;
        state.tiredness = 1.0;
        state.sleepy_until = 500;
        assert!(state.eyelids(100) >= 10.0 + 40.0);
        assert!(state.eyelids(1000) < state.eyelids(100));
    }

    #[test]
    fn faces_json_gives_models() {
        let json = r#"{"faces":{"calm":{"veil":0,"blink":200},"angry":{"veil":12,"brow":-3}}}"#;
        let models = FaceModel::parse(json);
        assert_eq!(models.len(), 2);
        let angry = models.iter().find(|m| m.name == "angry").unwrap();
        assert_eq!(angry.veil, 12.0);
        assert_eq!(angry.brow, -3.0);
    }

    #[test]
    fn tired_tilt_stays_within_limits() {
        assert!((Face::tired_tilt(0.0) - УСТАЛ_ГОЛОВА).abs() < 1e-3);
        assert!((Face::tired_tilt(1.0) - УСТАЛ_ПРЕДЕЛ).abs() < 1e-3);
    }
}
