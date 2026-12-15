//! Item behaviour for the mcfriend port (Fabric mcfriend 1.0.0 / Minecraft 1.21.1).
//! Source of truth: net/donila/friend/item/*.java (readable: borya-src; decompiled: borya-dec).
//!
//! Java-класс → Rust → степень переноса
//! | Java-класс | Rust | степень |
//! | ModItems.Wand (внутренний класс ModItems) | item_behavior::Wand | partial |
//! | Marker | item_behavior::Marker | partial |
//! | Gauge | item_behavior::Gauge | partial |
//! | Chisel | item_behavior::Chisel | partial |
//! | Frame | item_behavior::Frame | partial |
//! | Stamp | item_behavior::Stamp | partial |
//! | Call | item_behavior::Call | partial |
//! | Exit | item_behavior::Exit | partial |
//! | Recorder | item_behavior::Recorder | partial |

use std::collections::HashMap;
use std::sync::Mutex;

use mod_api::items::register as register_behaviour;
use mod_api::{HostSide, InteractionResult, Item, ItemKey, Registrar, UseItemEvent, UseOnEvent};

// ---------------------------------------------------------------------------
// Игровое состояние на игрока (ключ — строка UUID игрока).
// Перенесено из статических полей Java-предметов (POINTS, STARTS/FINISHES,
// BOXES, PICKED, PLANS, Recorder.writing). Остальные модули (Router, Terrain,
// WalkerEntity, Cut, SpeedTest, JumpTest, Surface, BoxReport, TraceMode,
// RouteReport, ModItems.Wand helpers) ещё не портированы — вызываются через
// `// wired by orchestrator` заглушки ниже.
// ---------------------------------------------------------------------------

static MARKER_POINTS: Mutex<HashMap<String, Vec<[i32; 3]>>> = Mutex::new(HashMap::new());
static GAUGE_STARTS: Mutex<HashMap<String, [i32; 3]>> = Mutex::new(HashMap::new());
static GAUGE_FINISHES: Mutex<HashMap<String, [i32; 3]>> = Mutex::new(HashMap::new());
static FRAME_BOXES: Mutex<HashMap<String, [[i32; 3]; 2]>> = Mutex::new(HashMap::new());
static STAMP_PICKED: Mutex<HashMap<String, usize>> = Mutex::new(HashMap::new());
static WAND_STARTS: Mutex<HashMap<String, [i32; 3]>> = Mutex::new(HashMap::new());
static WAND_PLANS: Mutex<HashMap<String, ([i32; 3], [i32; 3])>> = Mutex::new(HashMap::new());
static RECORDER_WRITING: Mutex<bool> = Mutex::new(false);

/// Поиск ключа игрока в событии (uuid или имя). API доступа к игроку из ивента
/// ещё не сверено — временно возвращаем заглушку.
fn player_key(_event: &UseItemEvent<'_>) -> Option<String> {
    // TODO(Library): UseItemEvent::player / UUID accessor not confirmed; see
    // mod/src/items.rs UseItemEvent fields.
    None
}

/// Отправить игроку сообщение с префиксом предмета.
fn say(_host: HostSide<'_>, _key: &str, _prefix: &str, _text: &str) {
    // TODO(Library): player messaging via ServerHost/Text not wired; see
    // mod_api::ServerPlayer::send_system_message (neoteleport sample).
    let _ = (_host, _key, _prefix, _text);
}

/// Позиция под ногами при целевом блоке (Terrain.footing analogue).
fn footing(_host: HostSide<'_>, _pos: [i32; 3], _side: u8) -> Option<[i32; 3]> {
    // TODO(Fork): horizon-core::world::Terrain::footing(level, pos.offset(side), 1.8)
    None
}

// ---------------------------------------------------------------------------
// Wand (ModItems.Wand): шифт-тычок — начало/конец маршрута (Router), обычный
// тычок — перемещение к ближайшему ходоку. watchTools — перепланировка при
// смене инструмента (сервер-уровень, не inventory_tick одного предмета).
// ---------------------------------------------------------------------------

pub struct Wand;
impl Item for Wand {
    fn r#use(
        &self,
        _host: HostSide<'_>,
        _event: &mut UseItemEvent<'_>,
    ) -> Option<InteractionResult> {
        // Правая кнопка: переключить режим ближайшего ходока (flipMode) в
        // радиусе 256; иначе сообщить "Ходока рядом нет".
        // wired by orchestrator: crate::entities::walker_flip_mode_near(host, player, 256.0)
        let _ = _host;
        let _ = _event;
        None
    }
    fn use_on(
        &self,
        _host: HostSide<'_>,
        _event: &mut UseOnEvent<'_>,
    ) -> Option<InteractionResult> {
        // Шифтом: STARTS.remove(uuid); если нет начала — сохранить и ждать конец,
        // иначе построить маршрут Router.find(start, spot, body), запомнить Plan,
        // нарисовать RouteReport, вывести ходов/цену/мс. Без шифта — телепорт к
        // ближайшему ходоку (send).
        // wired by orchestrator: crate::move::Router::find / crate::entities::teleport_to_walker
        let _ = _host;
        let _ = _event;
        None
    }
    fn inventory_tick(
        &self,
        _host: &mut dyn mod_api::ServerHost,
        _event: &mut mod_api::InventoryTickEvent<'_>,
    ) {
        // watchTools обходит всех игроков и replan'ит при смене инструмента —
        // уровень сервера, а не одного предмета; оставить здесь как TODO.
        // TODO(Fork): horizon-server::tick listener calling ModItems.Wand::watchTools
        let _ = (_host, _event);
    }
}

// ---------------------------------------------------------------------------
// Marker: тычок — добавить точку разметки (max 16); шифт — завершить и отдать
// отчёт по отрезкам в лог (Router.find по парам точек).
// ---------------------------------------------------------------------------

pub struct Marker;
impl Item for Marker {
    fn r#use(
        &self,
        _host: HostSide<'_>,
        _event: &mut UseItemEvent<'_>,
    ) -> Option<InteractionResult> {
        // Маркер не обрабатывает правую кнопку.
        None
    }
    fn use_on(
        &self,
        _host: HostSide<'_>,
        _event: &mut UseOnEvent<'_>,
    ) -> Option<InteractionResult> {
        // spot = Terrain.footing(world, pos.offset(side), 1.8). isSneaking ->
        // finish (удалить список, отчёт, или "разметка пуста"/"нужно хотя бы две
        // точки"). Иначе add (точка, если < 16, иначе "Точек уже 16. Заверши
        // шифтом"), нарисовать, сообщение "Точка N: ...".
        // wired by orchestrator: crate::move::Router / crate::debug::route_report
        let _ = (_host, _event);
        None
    }
    fn inventory_tick(
        &self,
        _host: &mut dyn mod_api::ServerHost,
        _event: &mut mod_api::InventoryTickEvent<'_>,
    ) {
        let _ = (_host, _event);
    }
}

// ---------------------------------------------------------------------------
// Gauge: тычок — старт/финиш/заново ( sneaking — begin SpeedTest или сброс);
// правая кнопка — шифт: переключить WalkerEntity.tracing; иначе JumpTest.start
// (нужен старт + черта) или отмена.
// ---------------------------------------------------------------------------

pub struct Gauge;
impl Item for Gauge {
    fn r#use(
        &self,
        _host: HostSide<'_>,
        _event: &mut UseItemEvent<'_>,
    ) -> Option<InteractionResult> {
        // isSneaking -> WalkerEntity.tracing = !tracing ("След включён/выключен").
        // Иначе если JumpTest.running -> stop ("Прежний замер прыжка оборван").
        // Иначе нужен start+line -> JumpTest.start(server, start, line), иначе
        // fail ("Нужны обе точки...").
        // wired by orchestrator: crate::entities::walker_tracing_toggle / crate::tasks::jump_test
        let _ = (_host, _event);
        None
    }
    fn use_on(
        &self,
        _host: HostSide<'_>,
        _event: &mut UseOnEvent<'_>,
    ) -> Option<InteractionResult> {
        // spot = Terrain.footing(...). !isSneaking -> mark: STARTS/FINISHES по
        // очереди ("Старт: ... Теперь ткни в конец" / "Финиш: ..., длина X бл.
        // Шифт — поехали" / "Начинаю заново..."). isSneaking -> begin:
        // SpeedTest.running? stop : SpeedTest.start(player, start, finish).
        // wired by orchestrator: crate::tasks::speed_test / crate::tasks::jump_test
        let _ = (_host, _event);
        None
    }
    fn inventory_tick(
        &self,
        _host: &mut dyn mod_api::ServerHost,
        _event: &mut mod_api::InventoryTickEvent<'_>,
    ) {
        let _ = (_host, _event);
    }
}

// ---------------------------------------------------------------------------
// Chisel: правая кнопка — ChiselTest.toggle(user) (сервер). Тычок: шиフト —
// Slice.dump(player, pos); иначе ChiselTest.toggle(player). Всегда SUCCESS.
// ---------------------------------------------------------------------------

pub struct Chisel;
impl Item for Chisel {
    fn r#use(
        &self,
        _host: HostSide<'_>,
        _event: &mut UseItemEvent<'_>,
    ) -> Option<InteractionResult> {
        // wired by orchestrator: crate::debug::chisel_test_toggle(host, player)
        let _ = (_host, _event);
        Some(InteractionResult::Success)
    }
    fn use_on(
        &self,
        _host: HostSide<'_>,
        _event: &mut UseOnEvent<'_>,
    ) -> Option<InteractionResult> {
        // isSneaking -> Slice.dump(player, block_pos); иначе
        // ChiselTest.toggle(player). Всегда SUCCESS.
        // wired by orchestrator: crate::debug::slice_dump / crate::debug::chisel_test_toggle
        let _ = (_host, _event);
        Some(InteractionResult::Success)
    }
    fn inventory_tick(
        &self,
        _host: &mut dyn mod_api::ServerHost,
        _event: &mut mod_api::InventoryTickEvent<'_>,
    ) {
        let _ = (_host, _event);
    }
}

// ---------------------------------------------------------------------------
// Frame: тычок — угол A/B выделения (сброс шифтом), показать BoxReport;
// правая кнопка — сохранить срез (Cut.write): нужны оба угла + пара Wand,
// коробка <= 2_000_000 клеток, точки внутри пары, тело Wand.bodyFor, инструмент
// из второй руки, имя "срез-дата". Сообщения и лог.
// ---------------------------------------------------------------------------

pub struct Frame;
impl Item for Frame {
    fn r#use(
        &self,
        _host: HostSide<'_>,
        _event: &mut UseItemEvent<'_>,
    ) -> Option<InteractionResult> {
        // save: BOXES[uuid] оба угла -> ModItems.Wand.lastPair(player) -> Cut.write
        // (world, box0, box1, pair0, pair1, body, tool, name) -> сообщение
        // "записано: ... блоков из ... клеток" + лог. Иначе отказы.
        // wired by orchestrator: crate::items::wand_last_pair / crate::move::cut::write
        let _ = (_host, _event);
        Some(InteractionResult::Consume)
    }
    fn use_on(
        &self,
        _host: HostSide<'_>,
        _event: &mut UseOnEvent<'_>,
    ) -> Option<InteractionResult> {
        // isSneaking -> BOXES.remove + show + "выделение сброшено". Иначе угол
        // A/B, show, сообщение "угол A"/"угол B · коробка N×M×K = X клеток".
        // Всегда CONSUME.
        // wired by orchestrator: crate::debug::box_report
        let _ = (_host, _event);
        Some(InteractionResult::Consume)
    }
    fn inventory_tick(
        &self,
        _host: &mut dyn mod_api::ServerHost,
        _event: &mut mod_api::InventoryTickEvent<'_>,
    ) {
        let _ = (_host, _event);
    }
}

// ---------------------------------------------------------------------------
// Stamp: тычок — поставить оттиск из JSON мира (Z:/polygon/следы/след-*.json)
// со смещением под блок выше целевого, отметки старт/цель стёклами, лимит
// 20000 блоков. Шифтом — следующий мир. Правая кнопка — показать выбранный и
// список, инструкцию.
// ---------------------------------------------------------------------------

pub struct Stamp;
impl Item for Stamp {
    fn r#use(
        &self,
        _host: HostSide<'_>,
        _event: &mut UseItemEvent<'_>,
    ) -> Option<InteractionResult> {
        // Показать выбранный оттиск и список всех "след-*.json" в папке с
        // цветами, инструкцию "тычок по блоку — поставить, шифт-тычок — следующий".
        // wired by orchestrator: crate::port::stamp_worlds (filesystem)
        let _ = (_host, _event);
        Some(InteractionResult::Success)
    }
    fn use_on(
        &self,
        _host: HostSide<'_>,
        _event: &mut UseOnEvent<'_>,
    ) -> Option<InteractionResult> {
        // isSneaking -> next (PICKED+1). Иначе put(world, player, chosen file,
        // block_pos.up()): прочитать JSON, сместить блоки под "м", setBlockState,
        // отметки старт (лайм-стекло) / цель (красное стекло) выше на 0..2,
        // сообщение "Поставлен «...»: блоков N".
        // wired by orchestrator: crate::port::stamp_put (filesystem + setBlockState)
        let _ = (_host, _event);
        Some(InteractionResult::Success)
    }
    fn inventory_tick(
        &self,
        _host: &mut dyn mod_api::ServerHost,
        _event: &mut mod_api::InventoryTickEvent<'_>,
    ) {
        let _ = (_host, _event);
    }
}

// ---------------------------------------------------------------------------
// Call: правая кнопка — найти ближайшего WalkerEntity в радиусе 1024;
// не шифт — телепортировать игрока к ходоку (x+1) с звуком 엔дермена;
// шифт — призвать ходока к игроку (requestTeleport), сброс приказа.
// ---------------------------------------------------------------------------

pub struct Call;
impl Item for Call {
    fn r#use(
        &self,
        _host: HostSide<'_>,
        _event: &mut UseItemEvent<'_>,
    ) -> Option<InteractionResult> {
        // walkers = world.getNonSpectatingEntities(WalkerEntity, bbox.expand(1024));
        // пусто -> fail "Ходока поблизости нет...". сортировка по дистанции,
        // ближайший. !isSneaking -> go (teleport player to walker.x+1, puff x2,
        // "Ты у Ходока (было N бл)"). isSneaking -> bring (walker.stop,
        // requestTeleport к игроку, puff, "Ходок здесь..., приказ снят").
        // wired by orchestrator: crate::entities::walkers_near / teleport / request_teleport
        let _ = (_host, _event);
        Some(InteractionResult::Success)
    }
    fn use_on(
        &self,
        _host: HostSide<'_>,
        _event: &mut UseOnEvent<'_>,
    ) -> Option<InteractionResult> {
        // Call не обрабатывает тычок по блоку.
        None
    }
    fn inventory_tick(
        &self,
        _host: &mut dyn mod_api::ServerHost,
        _event: &mut mod_api::InventoryTickEvent<'_>,
    ) {
        let _ = (_host, _event);
    }
}

// ---------------------------------------------------------------------------
// Exit: правая кнопка — ближайший WalkerEntity в радиусе 256; если под небом —
// fail "Он и так под открытым небом"; иначе Surface.near -> walker.WalkTo к
// ногам выхода, кулдаун 100 тиков. Если выхода нет рядом — Surface.farLater
// (карта мира) асинхронно, тот же wynik. Сообщения "[выход] ...".
// ---------------------------------------------------------------------------

pub struct Exit;
impl Item for Exit {
    fn r#use(
        &self,
        _host: HostSide<'_>,
        _event: &mut UseItemEvent<'_>,
    ) -> Option<InteractionResult> {
        // walkers в радиусе 256; пусто -> fail "Ходока рядом нет".
        // ближайший; Surface.outside(world, where) -> fail "Он и так под
        // открытым небом". Surface.near -> Exit.go (walker.WalkTo к exit.feet,
        // сообщение "Наверх, до ..."). Иначе Surface.farLater асинхронно ->
        // go или "Выхода наверх не нашёл...". Кулдаун set(this, 100).
        // wired by orchestrator: crate::move::surface::{outside, near, far_later}
        let _ = (_host, _event);
        Some(InteractionResult::Success)
    }
    fn use_on(
        &self,
        _host: HostSide<'_>,
        _event: &mut UseOnEvent<'_>,
    ) -> Option<InteractionResult> {
        // Exit не обрабатывает тычок по блоку.
        None
    }
    fn inventory_tick(
        &self,
        _host: &mut dyn mod_api::ServerHost,
        _event: &mut mod_api::InventoryTickEvent<'_>,
    ) {
        let _ = (_host, _event);
    }
}

// ---------------------------------------------------------------------------
// Recorder: правая кнопка или тычок — переключить статические Recorder.writing
// ("самописец: пишу каждый тик..." / "...остановлен, итог в логе"), лог,
// сообщение игроку,送发 TraceMode(payload) игроку. Всегда SUCCESS.
// ---------------------------------------------------------------------------

pub struct Recorder;
impl Item for Recorder {
    fn r#use(
        &self,
        _host: HostSide<'_>,
        _event: &mut UseItemEvent<'_>,
    ) -> Option<InteractionResult> {
        // !client -> toggle (на сервере). Всегда Success.
        // wired by orchestrator: crate::debug::trace_mode_payload
        let _ = (_host, _event);
        Some(InteractionResult::Success)
    }
    fn use_on(
        &self,
        _host: HostSide<'_>,
        _event: &mut UseOnEvent<'_>,
    ) -> Option<InteractionResult> {
        // !client && player != null -> toggle. Всегда SUCCESS.
        let _ = (_host, _event);
        Some(InteractionResult::Success)
    }
    fn inventory_tick(
        &self,
        _host: &mut dyn mod_api::ServerHost,
        _event: &mut mod_api::InventoryTickEvent<'_>,
    ) {
        let _ = (_host, _event);
    }
}

/// Зарегистрировать поведение всех 9 предметов мода (порядок creative-таба).
pub fn register(registrar: &mut dyn Registrar) {
    // Ключи предметов уже созданы в items::register; здесь навешиваем части
    // поведения. item_key вызывается для проверки/существования id.
    let _ids: [ItemKey; 9] = [
        registrar.item_key("mcfriend:wand"),
        registrar.item_key("mcfriend:marker"),
        registrar.item_key("mcfriend:gauge"),
        registrar.item_key("mcfriend:chisel"),
        registrar.item_key("mcfriend:call"),
        registrar.item_key("mcfriend:exit"),
        registrar.item_key("mcfriend:recorder"),
        registrar.item_key("mcfriend:stamp"),
        registrar.item_key("mcfriend:frame"),
    ];
    let _ = _ids;
    register_behaviour(registrar, "mcfriend:wand", Wand);
    register_behaviour(registrar, "mcfriend:marker", Marker);
    register_behaviour(registrar, "mcfriend:gauge", Gauge);
    register_behaviour(registrar, "mcfriend:chisel", Chisel);
    register_behaviour(registrar, "mcfriend:call", Call);
    register_behaviour(registrar, "mcfriend:exit", Exit);
    register_behaviour(registrar, "mcfriend:recorder", Recorder);
    register_behaviour(registrar, "mcfriend:stamp", Stamp);
    register_behaviour(registrar, "mcfriend:frame", Frame);
}
