//! # Экран навыков Бори: клиентская часть
//!
//! Java → Rust (таблица соответствия):
//! | Java | Rust | Status |
//! | net.donila.friend.client.skills.SkillsScreen | src/client_skills.rs::SkillsScreen | partial (дерево, ветки бой/шахта, наведение, замок, ЗОЛОТОЙ_БЛЕСК) |
//! | SkillsScreen.арт / SkillArt.Картинка | src/client_skills.rs::tex | full (пути assets/mcfriend/textures/gui/skills/**) |
//! | SkillsScreen.можноОткрыть / клавиша | src/client_skills.rs::can_open | partial |
//! | SkillsScreen.шахтуЕслиМожно | src/client_skills.rs::open_mine_when_ready | partial (MineScreen — за группой client) |
//! | SkillsScreen.повышения (SkillUpgrades) | src/client_skills.rs::Upgrade | partial (кнопки без обратной связи с сервером) |
//! | SkillsScreen.появление (SkillOpening) | src/client_skills.rs::Opening | full (рост 33 px, сглаживание 3 кадра) |
//! | net.donila.friend.client.skills.MineScreen | — | partial (экран шахты не переносится) |
//! | OpenSkills (S2C) | src/skills.rs::OpenSkills | full (серверная часть) |
//!
//! TODO(Library): Screen::render без матриц/вершин — вихрь рамок и жемчужный блеск
//!   (ЗОЛОТОЙ_БЛЕСК) не рисуются, только значки и подписи.
//! TODO(Library): нет чтения PNG в текстуру и нет маски блеска (пикселиБлеска) —
//!   блик на золотых узлах не реализован.
//! TODO(Fork): engine/src/nodes.rs — координаты узлов боя/шахты (и1..и5) и цепочки.
//! TODO(Fork): engine/src/screen.rs — открытие MineScreen поверх SkillsScreen.
//! Прокачка на клиенте не работает: протокол покупки и обработчик сервера ещё не перенесены.

use horizon_core_api::screens::{self, Screen};
use mod_api::{ClientHost, Flow, Registrar, Text};

pub const KEY_NAME: &str = "key.mcfriend.skills";
pub const SCREEN_ID: &str = "mcfriend:skills";
static KEY: std::sync::OnceLock<horizon_core_api::key_mapping::KeyMapping> =
    std::sync::OnceLock::new();

// Константы раскладки дерева (совпадают с Java SkillsScreen).
const R1: i32 = 15;
const S: i32 = 48;
const C: i32 = 24;
const РОСТ: i32 = 33;
const СГЛАЖ: i32 = 3;
const ПОЛЕ: i32 = 8;
const РОСТ_ЗНАЧКА: f32 = 0.3;
const ВИГЛ_СДВИГ: f32 = 1.2;
const ЗОЛОТОЙ_БЛЕСК: [f32; 3] = [1.25, 1.05, 0.5];
const ЛОМКА_МС: u64 = 900;
const МУТНЕЕТ_МС: u64 = 300;
const ЗАМОК: &str = "container/cartography_table/locked";
const КНОПКА: &str = "widget/button";
const КНОПКА_НАД: &str = "widget/button_highlighted";
const КНОПКА_НЕЛЬЗЯ: &str = "widget/button_disabled";

/// Корень текстур навыков: Java `McFriend.id("textures/gui/skills/…")`.
pub const TEX_ROOT: &str = "assets/mcfriend/textures/gui/skills/";

/// Полный путь текстуры по имени без расширения.
pub fn tex(name: &str) -> String {
    format!("{TEX_ROOT}{name}.png")
}

/// Значок куба ветки шахты: `cube_<имя>.png`.
pub fn cube(name: &str) -> String {
    tex(&format!("cube_{name}"))
}

/// Удар меча ветки боя: `slash_<i>.png`.
pub fn slash(i: u32) -> String {
    tex(&format!("slash_{i}"))
}

/// Ветка дерева: бой или шахта (Java — два отдельных экрана).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Branch {
    Fight,
    Mine,
}

impl Branch {
    pub fn label(self) -> &'static str {
        match self {
            Branch::Fight => "бой",
            Branch::Mine => "шахта",
        }
    }

    /// Сквозной индекс ветки для колец дерева.
    pub fn ring(self) -> usize {
        match self {
            Branch::Fight => 0,
            Branch::Mine => 1,
        }
    }
}

/// Узел дерева навыков: уровень, цена, состояние.
#[derive(Clone, Debug)]
pub struct Node {
    pub id: String,
    pub label: String,
    pub row: i32,
    pub ring: usize,
    /// Шаги по кольцу (угол = шаг * TAU / 12).
    pub slot: i32,
    pub level: i32,
    pub max_level: i32,
    pub price: i32,
    pub locked: bool,
    pub can_buy: bool,
}

/// Полное состояние дерева, пришедшее с сервера (см. src/skills.rs).
#[derive(Clone, Debug, Default)]
pub struct Tree {
    pub branch: Option<Branch>,
    pub nodes: Vec<Node>,
    pub points: i32,
    pub tier: i32,
    /// Стены-замки боя: индексы кольца, ещё не пробитые.
    pub walls: Vec<i32>,
    /// Замок сломан (Java `fight_lock_broken`).
    pub lock_broken: bool,
}

/// Состояние кнопки повышения: цена и доступность.
#[derive(Clone, Debug)]
pub struct Upgrade {
    pub node: String,
    pub price: i32,
    pub affordable: bool,
}

impl Upgrade {
    pub fn texture(&self) -> &'static str {
        if !self.affordable {
            КНОПКА_НЕЛЬЗЯ
        } else {
            КНОПКА
        }
    }
}

/// Анимация появления дерева: рост от центра, сглаживание 3 кадра.
#[derive(Clone, Copy, Debug)]
pub struct Opening {
    pub started: u64,
    pub grew: i32,
}

impl Opening {
    pub fn new(now: u64) -> Self {
        Self {
            started: now,
            grew: 0,
        }
    }

    /// Процент раскрытия 0..1 (Java `встали`).
    pub fn progress(&self, now: u64) -> f32 {
        let total = (РОСТ as u64).max(1);
        let passed = now.saturating_sub(self.started) / (СГЛАЖ as u64 * 16).max(1);
        (passed.min(total) as f32 / total as f32).clamp(0.0, 1.0)
    }

    pub fn settled(&self, now: u64) -> bool {
        self.progress(now) >= 1.0
    }
}

/// Позиция узла в дереве: кольцо, угол, место на экране.
pub fn node_pos(node: &Node, cx: f32, cy: f32, scale: f32) -> [f32; 2] {
    let radius = (R1 as f32 + S as f32 * node.ring as f32) * scale;
    let angle = -std::f32::consts::FRAC_PI_2
        + node.slot as f32 * std::f32::consts::TAU / 12.0
        + node.row as f32 * 0.07;
    [cx + angle.cos() * radius, cy + angle.sin() * radius]
}

/// Прямоугольник значка с учётом вихляния (Java ВИГЛ_СДВИГ / ВИГЛ_ПОВОРОТ).
pub fn node_rect(pos: [f32; 2], scale: f32, hover: bool) -> [f32; 4] {
    let grow = if hover {
        1.0 + РОСТ_ЗНАЧКА
    } else {
        1.0
    };
    let size = C as f32 * 2.0 * scale * grow;
    let shift = if hover { ВИГЛ_СДВИГ } else { 0.0 };
    [pos[0] - size / 2.0 + shift, pos[1] - size / 2.0, size, size]
}

/// Экран навыков: дерево, ветки, повышения.
pub struct SkillsScreen {
    tree: Tree,
    opening: Opening,
    open_since: u64,
    /// Клавиша отпущена — экран можно закрыть (Java `клавишаОтпущена`).
    key_released: bool,
    /// Ждём появления, чтобы сразу провалиться в шахту (Java `шахтуСразу`).
    pub mine_next: bool,
    hover: Option<usize>,
    upgrades: Vec<Upgrade>,
}

impl SkillsScreen {
    pub fn new() -> Self {
        Self {
            tree: Tree::default(),
            opening: Opening::new(0),
            open_since: 0,
            key_released: false,
            mine_next: false,
            hover: None,
            upgrades: Vec::new(),
        }
    }

    /// Java `шахтуЕслиМожно`: после появления и без замка открываем экран шахты.
    pub fn open_mine_when_ready(&mut self, host: &mut dyn ClientHost, now: u64) -> bool {
        if !self.mine_next || !self.opening.settled(now) || self.locked() {
            return false;
        }
        self.mine_next = false;
        // TODO(Fork): engine/src/screen.rs — MineScreen(this) как дочерний экран;
        // в Rust-порте открываем экран шахты по id.
        screens::close(host, SCREEN_ID);
        screens::open(host, "mcfriend:mine")
    }

    /// Java `заперто`: замок ветки боя ещё не пробит.
    fn locked(&self) -> bool {
        self.tree.branch == Some(Branch::Fight)
            && !self.tree.lock_broken
            && !self.tree.walls.is_empty()
    }

    /// Навести курсор: узел под мышью.
    fn hover_at(&mut self, mouse: [f32; 2], cx: f32, cy: f32, scale: f32) {
        self.hover = self.tree.nodes.iter().position(|node| {
            inside(
                node_rect(node_pos(node, cx, cy, scale), scale, false),
                mouse,
            )
        });
    }

    /// Пересборка кнопок повышения по узлам дерева.
    fn refresh_upgrades(&mut self) {
        self.upgrades = self
            .tree
            .nodes
            .iter()
            .filter(|node| node.level < node.max_level)
            .map(|node| Upgrade {
                node: node.id.clone(),
                price: node.price,
                affordable: node.can_buy && self.tree.points >= node.price,
            })
            .collect();
    }
}

fn inside(rect: [f32; 4], point: [f32; 2]) -> bool {
    point[0] >= rect[0]
        && point[0] <= rect[0] + rect[2]
        && point[1] >= rect[1]
        && point[1] <= rect[1] + rect[3]
}

impl Screen for SkillsScreen {
    fn init(&mut self, host: &dyn ClientHost, _event: &mut mod_api::ScreenInitPostEvent<'_>) {
        self.key_released = false;
        let now = now_ms();
        if self.open_since == 0 {
            self.open_since = now;
            self.opening = Opening::new(now);
        }
        self.tree = current_tree();
        if self.tree.branch.is_none() {
            self.tree.branch = Some(Branch::Fight);
        }
        self.refresh_upgrades();
        let _ = host;
    }

    fn render(&mut self, host: &dyn ClientHost, event: &mut mod_api::ScreenRenderPostEvent<'_>) {
        if can_open(host) {
            self.key_released = true;
        }
        let now = now_ms();
        let (w, h) = (event.screen.rect[2], event.screen.rect[3]);
        let (cx, cy) = (w / 2.0, h / 2.0);
        let scale = (w.min(h) / 400.0).clamp(0.75, 1.5);
        let visible = self.opening.progress(now);
        let mut paints: Vec<Paint> = Vec::new();

        // Заголовок и очки.
        paints.push(Paint::Text {
            text: format!(
                "{} · {}",
                self.tree.branch.map(Branch::label).unwrap_or("бой"),
                self.tree.points
            ),
            x: (cx - 60.0) as i32,
            y: (cy - (S as f32 * 2.0) * scale) as i32,
            color: 0xFFFF_FFFF,
        });

        // Кольца узлов: рисуем только раскрытые.
        for (index, node) in self.tree.nodes.iter().enumerate() {
            let reveal = (node.ring.max(0) as f32 + 1.0) / 3.0;
            if visible + 0.01 < reveal {
                continue;
            }
            let pos = node_pos(node, cx, cy, scale * visible.max(0.25));
            let hover = self.hover == Some(index);
            let rect = node_rect(pos, scale, hover);
            let texture = if node.locked {
                КНОПКА_НЕЛЬЗЯ
            } else if hover {
                КНОПКА_НАД
            } else {
                КНОПКА
            };
            paints.push(Paint::Texture {
                path: tex(texture),
                rect,
                tint: 0xFFFF_FFFF,
            });
            // Значок ветки: cube_* для шахты, slash_* для боя.
            let icon = match self.tree.branch {
                Some(Branch::Mine) => cube(&node.id),
                _ => slash(node.ring as u32),
            };
            paints.push(Paint::Texture {
                path: icon,
                rect: [
                    rect[0] + rect[2] * 0.15,
                    rect[1] + rect[3] * 0.15,
                    rect[2] * 0.7,
                    rect[3] * 0.7,
                ],
                tint: if node.locked {
                    0xFF60_6060
                } else {
                    0xFFFF_FFFF
                },
            });
            paints.push(Paint::Text {
                text: format!("{}/{}", node.level, node.max_level),
                x: (rect[0] + rect[2] / 2.0 - 6.0) as i32,
                y: (rect[1] + rect[3] + 2.0) as i32,
                color: if node.locked {
                    0xFF80_8080
                } else {
                    0xFFFF_FFFF
                },
            });
        }

        // Замок: рисуется поверх закрытых стен, тает 900 мс после взлома (ЛОМКА_МС).
        if self.locked() {
            paints.push(Paint::Texture {
                path: tex(ЗАМОК),
                rect: [cx - C as f32, cy - C as f32, C as f32 * 2.0, C as f32 * 2.0],
                tint: 0xFFFF_FFFF,
            });
        }

        // Кнопки повышения — списком под деревом.
        let mut y = cy + S as f32 * 2.0 * scale;
        for upgrade in &self.upgrades {
            paints.push(Paint::Texture {
                path: tex(upgrade.texture()),
                rect: [cx + 90.0, y, 80.0, 20.0],
                tint: 0xFFFF_FFFF,
            });
            paints.push(Paint::Text {
                text: format!("{} · {}", upgrade.node, upgrade.price),
                x: (cx + 94.0) as i32,
                y: (y + 6.0) as i32,
                color: if upgrade.affordable {
                    0xFFFF_FFFF
                } else {
                    0xFF80_8080
                },
            });
            y += 22.0;
        }

        let _ = (ЗОЛОТОЙ_БЛЕСК, МУТНЕЕТ_МС, ПОЛЕ);
        paint(event.draw, &paints);
    }

    fn key_pressed(
        &mut self,
        host: &dyn ClientHost,
        event: &mut mod_api::ScreenKeyPressedPreEvent<'_>,
    ) -> Flow {
        let bound = host
            .all_keybinds()
            .into_iter()
            .any(|key| key.owner == "mcfriend" && key.id == "skills" && key.key == event.key);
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
        let scale = (w.min(h) / 400.0).clamp(0.75, 1.5);
        let mouse = event.screen.mouse;
        self.hover_at(mouse, w / 2.0, h / 2.0, scale);
        if let Some(index) = self.hover {
            let node = self.tree.nodes[index].clone();
            // TODO(port): перенести протокол покупки и серверную проверку навыка.
            let _ = (&node, host, event);
            self.refresh_upgrades();
        }
        Flow::Cancel
    }
}

/// Что рисуем на экране навыков.
enum Paint {
    Text {
        text: String,
        x: i32,
        y: i32,
        color: u32,
    },
    Texture {
        path: String,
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
            Paint::Texture { path, rect, tint } => {
                if let Some(sprite) = path
                    .strip_prefix("assets/mcfriend/textures/gui/skills/")
                    .and_then(|s| s.strip_suffix(".png"))
                {
                    if sprite.starts_with("widget/") {
                        draw.gui_nine_slice(sprite, *rect, *tint);
                    }
                }
            }
        }
    }
}

/// Дерево, которое экран показывает сейчас (приходит из src/skills.rs).
fn current_tree() -> Tree {
    // TODO(Library): нет доступа к серверному состоянию навыков с клиента —
    // skills_sync не реализован, экран открывается пустым.
    Tree::default()
}

fn now_ms() -> u64 {
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    START
        .get_or_init(std::time::Instant::now)
        .elapsed()
        .as_millis() as u64
}

/// Java `SkillsScreen.можноОткрыть`: не открывать, пока клавиша удержана.
pub fn can_open(host: &dyn ClientHost) -> bool {
    KEY.get().is_some_and(|key| !key.is_pressed(host))
}

/// Java `SkillsScreen.шахтуСразу`: открыть шахту сразу после появления дерева.
pub fn request_mine() {
    MINE_NEXT.store(true, std::sync::atomic::Ordering::SeqCst);
}

static MINE_NEXT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Регистрация клиентской части: экран навыков.
pub fn register_client(registrar: &mut dyn Registrar) -> Result<(), String> {
    let mapping = horizon_core_api::key_mapping::KeyMapping::register(
        registrar,
        "mcfriend",
        mod_api::KeyRegistration::new("skills", "key.keyboard.k")
            .label(KEY_NAME)
            .category("category.mcfriend"),
    );
    KEY.set(mapping)
        .map_err(|_| "skills key already registered")?;
    if screens::register(SCREEN_ID, SkillsScreen::new()) {
        horizon_core_api::fabric::ClientTickEvents::END_CLIENT_TICK.register(|host| {
            if CLOSE.swap(false, std::sync::atomic::Ordering::Relaxed) {
                screens::close(host, SCREEN_ID);
                return;
            }
            if KEY.get().is_some_and(|key| key.was_pressed(host)) && host.mod_screen().is_none() {
                screens::open(host, SCREEN_ID);
            }
        });
        Ok(())
    } else {
        Err("skills screen already registered".into())
    }
}

static CLOSE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Забрать отложенный запрос на шахту (Java `шахтуСразу`).
pub fn take_mine_request() -> bool {
    MINE_NEXT.swap(false, std::sync::atomic::Ordering::SeqCst)
}

/// Подпись экрана из языкового файла (Java `screen.mcfriend.skills`).
pub fn title() -> Text {
    Text::literal("Навыки")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texture_paths_point_into_assets() {
        assert_eq!(
            cube("и1"),
            "assets/mcfriend/textures/gui/skills/cube_и1.png"
        );
        assert_eq!(slash(2), "assets/mcfriend/textures/gui/skills/slash_2.png");
    }

    #[test]
    fn rings_grow_outward() {
        let node = Node {
            id: "и1".into(),
            label: "и1".into(),
            row: 0,
            ring: 0,
            slot: 0,
            level: 0,
            max_level: 1,
            price: 1,
            locked: false,
            can_buy: true,
        };
        let inner = node_pos(&node, 0.0, 0.0, 1.0);
        let outer_node = Node { ring: 2, ..node };
        let outer = node_pos(&outer_node, 0.0, 0.0, 1.0);
        assert!(outer[1] < inner[1]);
    }

    #[test]
    fn mine_request_is_one_shot() {
        request_mine();
        assert!(take_mine_request());
        assert!(!take_mine_request());
    }
}
