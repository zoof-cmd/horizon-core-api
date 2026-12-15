//! # Колесо ответов Бори: клиентская часть
//!
//! Java → Rust (таблица соответствия):
//! | Java | Rust | Status |
//! | net.donila.friend.client.wheel.WheelScreen | src/client_wheel.rs::WheelScreen | partial |
//! | WheelScreen.можноОткрыть / клавишаНажата | src/client_wheel.rs::can_open | partial |
//! | WheelScreen.init / разложить / расставитьПапку | src/client_wheel.rs::layout / step | partial |
//! | WheelScreen.выбрать | src/client_wheel.rs::send_pick | partial (серверный wheel_pick ещё не реализован) |
//! | WheelShow (+ вПапке / выше / имяПапки) | src/client_wheel.rs::WheelShow | partial |
//! | WheelAsk (C2S) | src/packets.rs | partial (обработчик — за группой client) |
//! | приём wheel_show → открыть экран | src/client_wheel.rs::on_wheel_show | partial (канал регистрирует packets.rs) |
//!
//! Сектора рисуются кнопками gui_nine_slice, не оригинальной геометрией.
//! TODO(Fork): engine/src/screen.rs — стек экранов и открытие колеса поверх мира.
//! TODO(Fork): engine/src/input.rs — удержание клавиши колеса между кадрами.

use horizon_core_api::network::FriendlyByteBuf;
use horizon_core_api::screens::{self, Screen};
use mod_api::{ClientHost, Flow, Registrar, Text};

/// Клавиша колеса, регистрируется один раз.
pub const KEY_NAME: &str = "key.mcfriend.wheel";
pub const SCREEN_ID: &str = "mcfriend:wheel";
static KEY: std::sync::OnceLock<horizon_core_api::key_mapping::KeyMapping> =
    std::sync::OnceLock::new();

// Геометрия секторов (совпадает с Java-константами WheelScreen).
const Р_МИН: f32 = 52.0;
const Р_МАКС: f32 = 700.0;
const ОТ_ЦЕНТРА: f32 = 24.0;
const ОВАЛ: f32 = 1.3;
const ПОДРАСТАЕТ: f32 = 0.06;
const ЗАТЕМНЕНИЕ: u32 = 0x4000_0000;
const НАЗАД_ТЕКСТ: &str = "‹ назад";
const НАЗАД: f32 = 10.0;
const СМЕНА_УХОД: u64 = 140;
const СМЕНА_ВЫХОД: u64 = 120;
const СТРОКА: i32 = 15;
const ВОПРОС_МАКС: i32 = 150;
const КНОПКА: &str = "widget/button";
const КНОПКА_НАД: &str = "widget/button_highlighted";
const КНОПКА_НЕЛЬЗЯ: &str = "widget/button_disabled";
/// Дальний радиус попадания, чтобы сектора не уходили за край экрана.
const ПОЛЕ_СЕКТОРА: f32 = 320.0;

/// Один ответ в колесе: лист либо папка.
#[derive(Clone, Debug)]
pub struct Answer {
    pub id: String,
    pub label: String,
    /// Непустая папка: ответ раскрывается вместо отправки WheelPick.
    pub folder: String,
    /// Ответ недоступен (нет ресурсов/навыка) — кнопка рисуется как disabled.
    pub disabled: bool,
}

/// S2C `mcfriend:wheel_show`.
#[derive(Clone, Debug, Default)]
pub struct WheelShow {
    pub question: String,
    pub answers: Vec<Answer>,
    /// Кровать-якорь, которую клиент возвращает в WheelPick.
    pub bed: i64,
}

impl WheelShow {
    /// Java `WheelShow.вПапке`: ответы уровня плюс «‹ назад» внутри папки.
    pub fn in_folder(&self, folder: &str) -> Vec<Answer> {
        let mut list = Vec::new();
        let mut seen = std::collections::HashSet::new();
        let prefix = if folder.is_empty() {
            String::new()
        } else {
            format!("{folder}/")
        };
        for answer in &self.answers {
            if answer.folder == folder {
                list.push(answer.clone());
            } else if let Some(rest) = answer.folder.strip_prefix(&prefix) {
                let segment = rest.split('/').next().unwrap_or("");
                if !segment.is_empty() {
                    let path = format!("{prefix}{segment}");
                    if seen.insert(path.clone()) {
                        list.push(Answer {
                            id: format!("папка:{path}"),
                            label: segment.into(),
                            folder: folder.into(),
                            disabled: false,
                        });
                    }
                }
            }
        }
        if !folder.is_empty() {
            list.push(Answer {
                id: format!("@{folder}"),
                label: НАЗАД_ТЕКСТ.to_owned(),
                folder: WheelShow::above(folder),
                disabled: false,
            });
        }
        list
    }

    /// Java `WheelShow.выше`: `a/b` → `a`, `a` → ``.
    pub fn above(folder: &str) -> String {
        match folder.rsplit_once('/') {
            Some((parent, _)) => parent.to_owned(),
            None => String::new(),
        }
    }

    /// Java `WheelShow.имяПапки`: последний сегмент пути.
    pub fn folder_name(folder: &str) -> &str {
        folder.rsplit('/').next().unwrap_or(folder)
    }

    /// Лист ли это: у листа папка пуста и id не начинается с `@`.
    pub fn is_leaf(answer: &Answer) -> bool {
        !answer.id.starts_with("папка:") && !answer.id.starts_with('@')
    }
}

/// Разбор кадра `wheel_show`.
pub fn decode_show(data: &[u8]) -> Result<WheelShow, String> {
    let mut buf = FriendlyByteBuf::from_bytes(data.to_vec());
    let question = read_string(&mut buf)?;
    let count = buf.read_var_int().map_err(|e| format!("{e:?}"))?;
    if !(0..=256).contains(&count) {
        return Err("wheel_show: invalid answer count".into());
    }
    let mut answers = Vec::with_capacity(count as usize);
    for _ in 0..count {
        let id = read_string(&mut buf)?;
        let label = read_string(&mut buf)?;
        let enabled = match buf.read_bytes(1).map_err(|e| format!("{e:?}"))?[0] {
            0 => false,
            1 => true,
            _ => return Err("wheel_show: invalid boolean".into()),
        };
        let _reason = read_string(&mut buf)?;
        let folder = read_string(&mut buf)?;
        answers.push(Answer {
            id,
            label,
            folder,
            disabled: !enabled,
        });
    }
    let bed = i64::from_be_bytes(
        buf.read_bytes(8)
            .map_err(|e| format!("{e:?}"))?
            .try_into()
            .map_err(|_| "wheel_show: bad bed")?,
    );
    if buf.remaining() != 0 {
        return Err("wheel_show: trailing data".into());
    }
    Ok(WheelShow {
        question,
        answers,
        bed,
    })
}

fn read_string(buf: &mut FriendlyByteBuf) -> Result<String, String> {
    let len = buf.read_var_int().map_err(|e| format!("{e:?}"))?;
    if len < 0 {
        return Err("wheel_show: negative string length".into());
    }
    let bytes = buf.read_bytes(len as usize).map_err(|e| format!("{e:?}"))?;
    String::from_utf8(bytes.to_vec()).map_err(|e| format!("wheel_show: {e}"))
}

/// Кодирование WheelPick: id ответа и кровать-якорь.
pub fn encode_pick(id: &str, bed: i64) -> Vec<u8> {
    let mut buf = FriendlyByteBuf::new();
    buf.write_var_int(id.len() as i32);
    buf.write_bytes(id.as_bytes());
    buf.write_bytes(&bed.to_be_bytes());
    buf.finish().expect("unbounded wheel_pick buffer")
}

/// Java `WheelScreen.выбрать`: отправляет WheelPick и закрывает колесо.
pub fn send_pick(
    host: &mut dyn ClientHost,
    show: &WheelShow,
    answer: &Answer,
) -> Result<(), String> {
    let frame = encode_pick(&answer.id, show.bed);
    crate::packets::send_wheel_pick(host, frame)?;
    screens::close(host, SCREEN_ID);
    Ok(())
}

/// Обработчик S2C `mcfriend:wheel_show`. Канал уже зарегистрирован в packets.rs —
/// здесь только разбор и открытие экрана.
pub fn on_wheel_show(host: &mut dyn ClientHost, data: &[u8]) -> Result<(), String> {
    let show = decode_show(data)?;
    if show.answers.is_empty() {
        return Ok(());
    }
    PENDING
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .replace(show);
    if !screens::open(host, SCREEN_ID) {
        PENDING.lock().unwrap_or_else(|e| e.into_inner()).take();
        return Err("wheel screen could not open".into());
    }
    Ok(())
}

/// Клиент держит одно активное колесо.
static PENDING: std::sync::Mutex<Option<WheelShow>> = std::sync::Mutex::new(None);

fn take_show() -> WheelShow {
    PENDING
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .take()
        .unwrap_or_default()
}

struct Node {
    answer: Answer,
    place: [f32; 2],
    at: [f32; 2],
    alpha: f32,
    grow: f32,
    hover: bool,
}

/// Экран колеса: сектора, папки, анимации.
pub struct WheelScreen {
    show: WheelShow,
    folder: String,
    nodes: Vec<Node>,
    question_alpha: f32,
    intro: bool,
    since: u64,
    /// Колесо не закрывается, пока клавиша не отпущена (Java `клавишаОтпущена`).
    key_released: bool,
}

impl WheelScreen {
    pub fn new() -> Self {
        Self {
            show: WheelShow::default(),
            folder: String::new(),
            nodes: Vec::new(),
            question_alpha: 0.0,
            intro: false,
            since: 0,
            key_released: false,
        }
    }

    /// Java `init`: подхватывает пришедшее колесо и раскладывает ответы.
    fn adopt(&mut self, cx: f32, cy: f32, radius: f32, now: u64) {
        let fresh = take_show();
        if !fresh.answers.is_empty() {
            self.show = fresh;
            self.folder.clear();
            self.nodes.clear();
            self.since = now;
            self.intro = true;
        }
        if self.nodes.is_empty() {
            self.layout(cx, cy, radius);
        }
    }

    /// Java `разложить`: места секторов по кругу с учётом овала.
    fn layout(&mut self, cx: f32, cy: f32, radius: f32) {
        let list = self.show.in_folder(&self.folder);
        let n = list.len().max(1) as f32;
        self.nodes.clear();
        for (i, answer) in list.into_iter().enumerate() {
            let angle = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::TAU / n;
            self.nodes.push(Node {
                answer,
                place: [cx + angle.cos() * radius, cy + angle.sin() * radius * ОВАЛ],
                at: [cx, cy],
                alpha: 0.0,
                grow: 0.55,
                hover: false,
            });
        }
    }

    /// Java `расставитьПапку`: вход 260 мс со сдвигом 32 мс на сектор, выход 140 мс.
    fn step(&mut self, now: u64, cx: f32, cy: f32) {
        let elapsed = now.saturating_sub(self.since);
        if self.intro {
            let k = (elapsed as f32 / 260.0).clamp(0.0, 1.0);
            let cubic = 1.0 - (1.0 - k).powi(3);
            self.question_alpha = 0.85 * cubic;
            for (i, node) in self.nodes.iter_mut().enumerate() {
                let start = i as f32 * 32.0;
                let local = ((elapsed as f32 - start) / 260.0).clamp(0.0, 1.0);
                let e = 1.0 - (1.0 - local).powi(3);
                node.alpha = e;
                node.grow = 0.55 + 0.45 * e;
                node.at = [cx + (node.place[0] - cx) * e, cy + (node.place[1] - cy) * e];
            }
            if elapsed >= 260 + 32 * self.nodes.len() as u64 {
                self.intro = false;
            }
        } else {
            for node in self.nodes.iter_mut() {
                node.at = node.place;
                node.alpha = 1.0;
                node.grow = 1.0;
            }
            self.question_alpha = 0.85;
        }
        let _ = СМЕНА_УХОД;
    }

    /// Сектор под курсором: угол плюс попадание в овал.
    fn hit(&self, mouse: [f32; 2], cx: f32, cy: f32) -> Option<usize> {
        if self.nodes.is_empty() {
            return None;
        }
        let dx = mouse[0] - cx;
        let dy = (mouse[1] - cy) / ОВАЛ;
        let dist = (dx * dx + dy * dy).sqrt();
        if dist < ОТ_ЦЕНТРА.max(РАДИУС_НАЗАД) || dist > ПОЛЕ_СЕКТОРА.min(Р_МАКС)
        {
            return None;
        }
        let mut angle = dy.atan2(dx) + std::f32::consts::FRAC_PI_2;
        if angle < 0.0 {
            angle += std::f32::consts::TAU;
        }
        let step = std::f32::consts::TAU / self.nodes.len() as f32;
        Some((angle / step).floor() as usize % self.nodes.len())
    }

    /// Вход в папку или возврат наверх.
    fn enter_folder(&mut self, folder: String, cx: f32, cy: f32, radius: f32, now: u64) {
        self.folder = folder;
        self.nodes.clear();
        self.layout(cx, cy, radius);
        self.since = now;
        self.intro = true;
    }
}

/// Внутренний радиус кольца «назад» (Java `ОТ_ЦЕНТРА` + `НАЗАД`).
const РАДИУС_НАЗАД: f32 = ОТ_ЦЕНТРА + НАЗАД;

impl Screen for WheelScreen {
    fn init(&mut self, _host: &dyn ClientHost, event: &mut mod_api::ScreenInitPostEvent<'_>) {
        self.key_released = false;
        let (w, h) = (event.screen.rect[2], event.screen.rect[3]);
        let radius = radius_for(w, h);
        self.adopt(w / 2.0, h / 2.0, radius, now_ms());
    }

    fn render(&mut self, host: &dyn ClientHost, event: &mut mod_api::ScreenRenderPostEvent<'_>) {
        if can_open(host) {
            self.key_released = true;
        }
        let (w, h) = (event.screen.rect[2], event.screen.rect[3]);
        let (cx, cy) = (w / 2.0, h / 2.0);
        self.adopt(cx, cy, radius_for(w, h), now_ms());
        self.step(now_ms(), cx, cy);
        let mut texts = Vec::with_capacity(1 + self.nodes.len());
        if self.question_alpha > 0.01 {
            let title = if self.folder.is_empty() {
                self.show.question.clone()
            } else {
                WheelShow::folder_name(&self.folder).to_owned()
            };
            texts.push(Paint::Text {
                text: wrap(&title, 4, ВОПРОС_МАКС),
                x: (cx - ВОПРОС_МАКС as f32 / 2.0) as i32,
                y: (cy - 8.0) as i32,
                color: alpha(0xFFFF_FFFF, self.question_alpha),
            });
        }
        for node in &self.nodes {
            let texture = if node.answer.disabled {
                КНОПКА_НЕЛЬЗЯ
            } else if node.hover {
                КНОПКА_НАД
            } else {
                КНОПКА
            };
            let scale = 1.0 + ПОДРАСТАЕТ * node.grow;
            let width = (70.0 * scale).max(48.0);
            let rect = [
                node.at[0] - width / 2.0,
                node.at[1] - НАЗАД * scale,
                width,
                20.0 * scale,
            ];
            texts.push(Paint::Button {
                texture,
                rect,
                tint: alpha(0xFFFF_FFFF, node.alpha),
            });
            texts.push(Paint::Text {
                text: node.answer.label.clone(),
                x: (node.at[0] - width / 2.0 + 4.0) as i32,
                y: (node.at[1] - 4.0) as i32,
                color: alpha(0xFFFF_FFFF, node.alpha),
            });
        }
        // TODO(Library): фон ЗАТЕМНЕНИЕ и кольцо «назад» — нет заполнения фигур.
        paint(event.draw, &texts);
    }

    fn key_pressed(
        &mut self,
        host: &dyn ClientHost,
        event: &mut mod_api::ScreenKeyPressedPreEvent<'_>,
    ) -> Flow {
        let bound = host
            .all_keybinds()
            .into_iter()
            .any(|key| key.owner == "mcfriend" && key.id == "wheel" && key.key == event.key);
        if self.key_released && bound {
            CLOSE.store(true, std::sync::atomic::Ordering::Relaxed);
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn mouse_clicked(
        &mut self,
        host: &dyn ClientHost,
        event: &mut mod_api::ScreenMouseButtonPressedPreEvent<'_>,
    ) -> Flow {
        let (w, h) = (event.screen.rect[2], event.screen.rect[3]);
        let (cx, cy) = (w / 2.0, h / 2.0);
        let radius = radius_for(w, h);
        self.nodes.iter_mut().for_each(|n| n.hover = false);
        let mouse = event.screen.mouse;
        let index = self.hit(mouse, cx, cy);
        if let (Some(i), Some(node)) = (index, index.map(|i| &self.nodes[i])) {
            let answer = node.answer.clone();
            if WheelShow::is_leaf(&answer) {
                if !answer.disabled {
                    *PICK.lock().unwrap_or_else(|e| e.into_inner()) =
                        Some((self.show.clone(), answer));
                }
            } else {
                // Папка: внутрь или наверх по пути из ответа.
                let folder = answer
                    .id
                    .strip_prefix("папка:")
                    .map(str::to_owned)
                    .unwrap_or(answer.folder.clone());
                self.enter_folder(folder, cx, cy, radius, now_ms());
            }
            let _ = i;
        }
        Flow::Cancel
    }
}

/// Что рисуем: кнопку-сектор или строку текста.
enum Paint {
    Text {
        text: String,
        x: i32,
        y: i32,
        color: u32,
    },
    Button {
        texture: &'static str,
        rect: [f32; 4],
        tint: u32,
    },
}

fn paint(draw: &mut dyn mod_api::DrawContext, items: &[Paint]) {
    for item in items {
        match item {
            Paint::Text { text, x, y, color } => {
                let _ = draw.gui_paint(&[mod_api::GuiDraw::Text {
                    text: Text::literal(text),
                    x: *x,
                    y: *y,
                    color: *color,
                    shadow: true,
                }]);
            }
            Paint::Button {
                texture,
                rect,
                tint,
            } => draw.gui_nine_slice(texture, *rect, *tint),
        }
    }
}

fn wrap(text: &str, max_lines: i32, width: i32) -> String {
    let per_line = (width / 6).max(8) as usize;
    let mut lines = 0;
    let mut out = String::new();
    for word in text.split_whitespace() {
        if lines >= max_lines {
            break;
        }
        if out.is_empty() {
            out.push_str(word);
        } else if out.len() % per_line + word.len() > per_line {
            out.push('\n');
            lines += 1;
            out.push_str(word);
        } else {
            out.push(' ');
            out.push_str(word);
        }
    }
    out
}

fn alpha(color: u32, k: f32) -> u32 {
    let a = ((color >> 24) & 0xFF) as f32 * k.clamp(0.0, 1.0);
    (color & 0x00FF_FFFF) | ((a as u32) << 24)
}

fn radius_for(w: f32, h: f32) -> f32 {
    (w.min(h) * 0.3).clamp(Р_МИН, 160.0)
}

fn now_ms() -> u64 {
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    START
        .get_or_init(std::time::Instant::now)
        .elapsed()
        .as_millis() as u64
}

/// Java `WheelScreen.можноОткрыть`: колесо не переоткрывается, пока клавиша удержана.
pub fn can_open(host: &dyn ClientHost) -> bool {
    KEY.get().is_some_and(|key| !key.is_pressed(host))
}

/// Регистрация клиентской части: экран колеса.
/// Сам канал `mcfriend:wheel_show` регистрирует packets.rs — повторно не регистрируем.
pub fn register_client(registrar: &mut dyn Registrar) -> Result<(), String> {
    let mapping = horizon_core_api::key_mapping::KeyMapping::register(
        registrar,
        "mcfriend",
        mod_api::KeyRegistration::new("wheel", "key.keyboard.r")
            .label(KEY_NAME)
            .category("category.mcfriend"),
    );
    KEY.set(mapping)
        .map_err(|_| "wheel key already registered")?;
    if screens::register(SCREEN_ID, WheelScreen::new()) {
        horizon_core_api::fabric::ClientTickEvents::END_CLIENT_TICK.register(|host| {
            if CLOSE.swap(false, std::sync::atomic::Ordering::Relaxed) {
                screens::close(host, SCREEN_ID);
                if let Some(key) = KEY.get() {
                    let _ = key.was_pressed(host);
                }
                return;
            }
            if KEY.get().is_some_and(|key| key.was_pressed(host)) && host.mod_screen().is_none() {
                if let Err(error) = crate::packets::ask_wheel(host) {
                    eprintln!("mcfriend: wheel ask: {error}");
                }
            }
            let pending = PICK.lock().unwrap_or_else(|e| e.into_inner()).take();
            if let Some((show, answer)) = pending {
                if let Err(error) = send_pick(host, &show, &answer) {
                    eprintln!("mcfriend: wheel pick: {error}");
                }
            }
        });
        Ok(())
    } else {
        Err("wheel screen already registered".into())
    }
}

static PICK: std::sync::Mutex<Option<(WheelShow, Answer)>> = std::sync::Mutex::new(None);
static CLOSE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Точка входа для packets.rs: там канал объявлен, здесь — обработчик.
pub fn install_receiver(registrar: &mut dyn Registrar) -> Result<(), String> {
    let _ = registrar;
    // TODO(Library): ClientPlayNetworking::register_global_receiver живёт в packets.rs;
    // без повторной регистрации канала mcfriend:wheel_show отсюда не подключиться.
    // Пока связь — вызов on_wheel_show напрямую из ветки match в packets.rs.
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folder_navigation_walks_up() {
        assert_eq!(WheelShow::above("бои/дальние"), "бои");
        assert_eq!(WheelShow::above("бои"), "");
        assert_eq!(WheelShow::folder_name("бои/дальние"), "дальние");
    }

    #[test]
    fn pick_round_trip_keeps_id_and_bed() {
        let id = "я".repeat(100);
        let frame = encode_pick(&id, -7);
        let mut buf = FriendlyByteBuf::from_bytes(frame);
        assert_eq!(read_string(&mut buf).unwrap(), id);
        assert_eq!(
            i64::from_be_bytes(buf.read_bytes(8).unwrap().try_into().unwrap()),
            -7
        );
        assert_eq!(buf.remaining(), 0);
    }

    #[test]
    fn show_decodes_java_field_order_and_rejects_huge_counts() {
        let mut buf = FriendlyByteBuf::new();
        for value in ["Вопрос"] {
            buf.write_var_int(value.len() as i32);
            buf.write_bytes(value.as_bytes());
        }
        buf.write_var_int(1);
        for value in ["id", "Ответ"] {
            buf.write_var_int(value.len() as i32);
            buf.write_bytes(value.as_bytes());
        }
        buf.write_bytes(&[1]);
        for value in ["", "работа"] {
            buf.write_var_int(value.len() as i32);
            buf.write_bytes(value.as_bytes());
        }
        buf.write_bytes(&(-123_i64).to_be_bytes());
        let show = decode_show(&buf.finish().unwrap()).unwrap();
        assert_eq!(show.bed, -123);
        assert_eq!(show.answers[0].folder, "работа");
        assert!(!show.answers[0].disabled);
        let mut bad = FriendlyByteBuf::new();
        bad.write_var_int(0);
        bad.write_var_int(i32::MAX);
        assert!(decode_show(&bad.finish().unwrap()).is_err());
    }
}
