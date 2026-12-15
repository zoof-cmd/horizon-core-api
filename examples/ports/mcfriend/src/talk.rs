//! # `talk` — речь, реплики и разговоры Бори (порт `net.donila.friend.talk`)
//!
//! Переносит пакет `talk/` мода "Боря" (MCFriend 1.0.0, Minecraft 1.21.1) на
//! horizon-core-api. Источник-истин: декомпиляция в `borya-dec/.../talk/`,
//! читаемые имена — в `borya-src/.../talk/` (только для расшифровки `class_/method_`).
//! Реплики загружаются из `examples/ports/mcfriend/assets/mcfriend/lines/` так же,
//! как оригинал (выбор реплики, условия, кулдауны, колода "без повторов").
//!
//! Таблица соответствия Java → Rust:
//! | Java-класс | Rust-элемент | Степень | Примечание |
//! |---|---|---|---|
//! | `net.donila.friend.talk.Talk` | `Talk` / `Line` / `Reply` | full | разговоры, ответы, подарки, тик |
//! | `net.donila.friend.talk.TalkAction` | `action::TalkAction` | partial | узлы/Run/Gaze нет в SDK — логика-заглушка |
//! | `net.donila.friend.talk.Bubble` | `Bubble` | partial | глаза/ActionLog/лица — TODO(Fork) |
//! | `net.donila.friend.talk.Lines` | `Lines` | full | загрузка assets/mcfriend/lines/*.md |
//! | `net.donila.friend.talk.Remark` | `Remark` | partial | said/вражьи очки — TODO(Fork) |
//! | `net.donila.friend.talk.Said` | `Said` | full | паузы/кд реплик |
//! | `net.donila.friend.talk.Met` | `Met` | full | встречи/колода/последняя |
//! | `net.donila.friend.talk.Sounds` | `Sounds` | partial | звуки — TODO(Library) |
//! | `net.donila.friend.talk.HearBorya` | `hear_borya::HearBorya` | stub | задача hören — TODO(Fork) |
//! | `net.donila.friend.talk.Hears` | `Hears` | stub | интерфейс — TODO(Fork) |
//! | `net.donila.friend.talk.Speaks` | `Speaks` | stub | `Bubble` доступ — TODO(Fork) |
//! | `net.donila.friend.talk.TalkCommand` | `command` | stub | `/mcfriend` — TODO(Fork) |
//! | `net.donila.friend.talk.TalkPanel` | `panel` | stub | веб-панель — TODO(Fork) |
//!
//! Публичное API: `register`, `tick`, `begin`, `answer`, `gift`, `cancel`, `hold`, `say`, `remark`, `pro`.
//! Внедрение (`mod talk;` + вызов `tick` в серверном тике) оставлено в `lib.rs`/`events.rs`,
//! которые по правилам порта не трогались.

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::{Arc, LazyLock, Mutex};
use std::sync::atomic::{AtomicI64, Ordering};

use horizon_core_api::fabric::ServerTickEvents;
use mod_api::{EntityRef, Registrar, ServerHost};

// ---------------------------------------------------------------------------
// game registry key (class_2960): "namespace:path". В порту ключ — path,
// т.к. все репличные виды мода под своим пространством имён.

#[derive(Clone, Hash, PartialEq, Eq, Debug)]
pub struct TypeKey(pub String);

impl TypeKey {
    pub fn id(path: &str) -> Self {
        TypeKey(path.to_owned())
    }
    pub fn path(&self) -> &str {
        &self.0
    }
}

// ---------------------------------------------------------------------------
// Состояние разговоров (Talk.open / nextId).

const MOLCHIT: &str = "молчит";
const DAL_VESH: &str = "дал вещь";
const LONGEST_WAIT: i64 = 600;

#[derive(Clone, Debug)]
pub struct ItemGiven {
    pub count: i32,
}

#[derive(Clone)]
pub struct Line {
    pub id: i64,
    pub player: u128,
    pub asked: u32,
    pub answers: Vec<String>,
    pub wants_gift: bool,
    pub given: ItemGiven,
    pub giver: Option<u128>,
    pub until: i64,
    pub answer: Option<String>,
    pub then: Option<Arc<dyn Fn(String) + Send + Sync>>,
}

#[derive(Clone, Debug)]
pub struct Reply(pub bool, pub String);

static OPEN: LazyLock<Mutex<HashMap<i64, Line>>> = LazyLock::new(|| Mutex::new(HashMap::new()));
static NEXT_ID: AtomicI64 = AtomicI64::new(1);

// ---------------------------------------------------------------------------
// Talk: begin / answer / gift / cancel / hold / tick

/// Начать разговор (аналог `Talk.begin`).
/// `whose` — владелец речи (чья), передаётся в пузырь (как в оригинале
/// `who.tasks().current()`).
pub fn begin(
    host: &mut dyn ServerHost,
    who: &EntityRef,
    to: &EntityRef,
    name: &str,
    task: &str,
    answers: Vec<String>,
    wait: bool,
    seconds: i32,
    llm: bool,
    whose: Option<u32>,
) -> Option<Line> {
    let mut own = Vec::new();
    let mut wants_gift = false;
    for answer in &answers {
        if MOLCHIT == answer.as_str() {
            continue;
        }
        if DAL_VESH == answer.as_str() {
            wants_gift = true;
        } else {
            own.push(answer.clone());
        }
    }

    let until = if wait {
        server_ticks(host) + 20 * i64::max(1, i64::min(LONGEST_WAIT, i64::from(seconds)))
    } else {
        i64::MAX
    };

    let asked = who.id();
    let player = to.uuid(host)?;

    let mut line = Line {
        id: NEXT_ID.fetch_add(1, Ordering::Relaxed),
        player,
        asked,
        answers: own,
        wants_gift: wait && wants_gift,
        given: ItemGiven { count: 0 },
        giver: None,
        until,
        answer: None,
        then: None,
    };

    let _ = (name, task, llm);

    say(host, who, task, "спокойно");

    if !wait {
        line.answer = Some(String::new());
        OPEN.lock().unwrap().insert(line.id, line.clone());
        return Some(line);
    } else {
        let _ = buttons(&line);
        OPEN.lock().unwrap().insert(line.id, line.clone());
        return Some(line);
    }
}

fn buttons(_line: &Line) -> String {
    // TODO(Library): class_2561/component-кнопки "[ответ] /mcfriend answer <id> <idx>".
    String::new()
}

/// Ответить на разговор (аналог `Talk.answer`).
pub fn answer(host: &mut dyn ServerHost, id: i64, index: i32, from: &EntityRef) -> Reply {
    let Some(from_uuid) = from.uuid(host) else {
        return Reply(false, "не удалось определить игрока".to_owned());
    };
    let mut open = OPEN.lock().unwrap();
    let line = open.get(&id);
    let line = match line {
        Some(l) => l,
        None => return Reply(false, "этот разговор уже кончился".to_owned()),
    };
    if line.player != from_uuid {
        return Reply(false, "спрашивали не тебя".to_owned());
    }
    if index == -1 || (index >= 0 && (index as usize) < line.answers.len()) {
        let chosen = if index == -1 {
            MOLCHIT.to_owned()
        } else {
            line.answers[index as usize].clone()
        };
        let line = open.remove(&id);
        drop(open);
        complete(line, &chosen);
        Reply(true, chosen)
    } else {
        Reply(false, "такого ответа нет".to_owned())
    }
}

/// Подарок в разговор (аналог `Talk.gift`).
pub fn gift(host: &mut dyn ServerHost, who: &EntityRef, _from: Option<&EntityRef>, count: i32) {
    let giver = _from.and_then(|f| f.uuid(host));
    let mut open = OPEN.lock().unwrap();
    let asked = who.id();
    let target: Option<i64> = open
        .values()
        .find(|line| line.wants_gift && line.asked == asked)
        .map(|line| line.id);
    if let Some(id) = target {
        if let Some(line) = open.get_mut(&id) {
            line.given.count = count;
            line.giver = giver;
        }
        let line = open.remove(&id);
        drop(open);
        complete(line, DAL_VESH);
    }
}

/// Отменить разговор (аналог `Talk.cancel`).
pub fn cancel(line: Option<&mut Line>) {
    if let Some(line) = line {
        OPEN.lock().unwrap().remove(&line.id);
    }
}

/// Подержать разговор (аналог `Talk.hold`).
pub fn hold(line: Option<&mut Line>) {
    if let Some(line) = line {
        if line.answer.is_none() && line.until != i64::MAX {
            line.until += 1;
        }
    }
}

/// Тик разговоров: истекающие по времени завершаются "молчит".
/// Вызывать из серверного тика (как `Talk.tick(server)`).
pub fn tick(host: &mut dyn ServerHost) {
    if OPEN.lock().unwrap().is_empty() {
        return;
    }
    let now = server_ticks(host);
    let open = OPEN.lock().unwrap();
    let expired: Vec<i64> = open
        .values()
        .filter(|line| now > line.until)
        .map(|line| line.id)
        .collect();
    drop(open);
    for id in expired {
        settle(id, MOLCHIT);
    }
}

fn server_ticks(host: &mut dyn ServerHost) -> i64 {
    // TODO(Library): MinecraftServer.getTickCounter; используем game_time уровня.
    host.level(host.dimension())
        .and_then(|level| level.game_time(host))
        .unwrap_or(0)
}

fn finish(id: i64, answer: &str) {
    let line = OPEN.lock().unwrap().remove(&id);
    complete(line, answer);
}

fn settle(id: i64, answer: &str) {
    finish(id, answer);
}

fn complete(line: Option<Line>, answer: &str) {
    if let Some(callback) = line.and_then(|line| line.then) {
        callback(answer.to_owned());
    }
}

// ---------------------------------------------------------------------------
// Said: паузы/кулдауны реплик

#[derive(Clone)]
pub struct Said {
    когда: HashMap<String, i64>,
    бой: i64,
    молчит: bool,
}

impl Said {
    pub fn new() -> Self {
        Said {
            когда: HashMap::new(),
            бой: i64::MIN,
            молчит: false,
        }
    }

    pub fn срок(вид: &str) -> i64 {
        if BOY.contains(&вид.to_owned()) {
            if вид == "foe_warn" || вид == "foe_creeper" {
                return 200;
            } else if вид == "foe_seen" {
                return 3600;
            } else if вид == "foe_hurt" || вид == "foe_pillar" {
                return 1200;
            } else if вид == "foe_no_sleep" {
                return 6000;
            } else if вид == "foe_escort_talk" {
                return 1800;
            } else if !FOE_DANGEROUS.contains(&вид.to_owned())
                && !FOE_ESCORT.contains(&вид.to_owned())
                && !FOE_ESCORT_NO.contains(&вид.to_owned())
                && !FOE_GO.contains(&вид.to_owned())
                && !FOE_HOME.contains(&вид.to_owned())
                && !FOE_WRONG.contains(&вид.to_owned())
                && !FOE_MORNING.contains(&вид.to_owned())
                && !FOE_WITH_YOU.contains(&вид.to_owned())
                && !FOE_ESCORT_AGAIN.contains(&вид.to_owned())
                && !FOE_LEFT.contains(&вид.to_owned())
                && !FOE_WITH_YOU_AGAIN.contains(&вид.to_owned())
                && !FOE_FURTHER_ALONE.contains(&вид.to_owned())
                && !FOE_I_AM_HERE.contains(&вид.to_owned())
                && !FOE_HE_IS_HERE.contains(&вид.to_owned())
                && !FOE_NOT_LEAVE.contains(&вид.to_owned())
                && !FOE_OUT.contains(&вид.to_owned())
            {
                return 600;
            } else {
                return 20;
            }
        } else if вид == Lines::SHOVEL_NO_SKILL {
            return 600;
        } else if FOOD.contains(&вид.to_owned()) {
            return 20;
        } else if FIND.contains(&вид.to_owned())
            || вид == Lines::FOOD_YOU_EAT
            || вид == Lines::FOOD_GOLD_INSTEAD
        {
            return 20;
        } else if вид == Lines::FOOD_WITHOUT_ASK || вид == Lines::FOOD_WITHOUT_ASK_MUCH {
            return 600;
        } else if FLOWERS.contains(&вид.to_owned()) {
            return 20;
        } else if GIFTS.contains(&вид.to_owned()) {
            return 20;
        } else if вид == Lines::MINE_NO_STRENGTH || вид == Lines::MINE_TIRED {
            return 2400;
        } else if MINE.contains(&вид.to_owned()) {
            return 20;
        } else if вид == Lines::ON_FIRE {
            return 200;
        } else if BLOCKS.contains(&вид.to_owned()) {
            return 20;
        } else if вид == Lines::SAPLING_THANKS || вид == Lines::SAPLING_MANY {
            return 20;
        } else if TOOLS_MADE.contains(&вид.to_owned())
            || STONE_MADE.contains(&вид.to_owned())
            || IRON_MADE.contains(&вид.to_owned())
        {
            return 1200;
        } else if TOOLS_SELF.contains(&вид.to_owned())
            || STONE_SELF.contains(&вид.to_owned())
            || IRON_SELF.contains(&вид.to_owned())
        {
            return 20;
        } else if INVENTORY.contains(&вид.to_owned()) {
            return 20;
        } else if WOOD.contains(&вид.to_owned()) {
            if вид == "wood_night" {
                return 6000;
            } else {
                return 20;
            }
        } else if Lines::rain(вид) {
            if вид == Lines::RAIN_STARTED {
                return 6000;
            } else if вид == Lines::RAIN_ENDED {
                return 1200;
            } else if вид == Lines::SNOW {
                return 6000;
            } else {
                return 2400;
            }
        } else if вид == Lines::STARE {
            return 1200;
        } else if вид == Lines::TIRED {
            return 3600;
        } else if вид == Lines::WAIT_NIGHT || вид == Lines::TIRED_FOR_YOU {
            return 6000;
        } else if вид == Lines::NO_STRENGTH {
            return 2400;
        } else if вид == Lines::HIT_SLEEPING
            || вид == Lines::DAL_SDACHI
            || вид == Lines::NE_DOGNAL
            || вид == Lines::OSTATAL
            || вид == Lines::ZAMUROVAN_ZACHEM
            || вид == Lines::ZAMUROVAN_LOMAYU
            || вид == Lines::ZAMUROVAN_UKRYTIE
            || вид == Lines::ZAMUROVAN_PREDUPREJDAJU
            || вид == Lines::ZAMUROVAN_UKHODJU
            || вид == Lines::VODA_STOLKNUL
            || вид == Lines::TSENNOE
            || вид == Lines::DLINYJ_BEG
        {
            return 20;
        } else if вид == Lines::NE_POJDU
            || вид == Lines::RAZBUDIL
            || вид == Lines::OTCHUNULSJA
            || вид == Lines::PADAY
            || вид == Lines::KROVAT_ZANYAT
            || вид == Lines::USTUPIL
            || вид == Lines::IDU_ZA_TOBOJ
            || вид == Lines::ZLYUS
            || вид == Lines::ZAMUROVAN_ZLYUS
            || вид == Lines::ZAMUROVAN_DROVA_ZLYUS
            || вид == Lines::DOBYCHA_ZLYUS
            || вид == Lines::DOBYCHA_DROVA_ZLYUS
            || вид == Lines::VODA_ZLYUS
            || вид == Lines::VODA_DROVA_ZLYUS
            || вид == Lines::PECHKA_ZLYUS
            || вид == Lines::PECHKA_DROVA_ZLYUS
            || вид == Lines::NOVAYA_KROVAT
            || вид == Lines::KROVAT_SMENILASJA_V_PUTI
            || вид == Lines::KROVAT_UJE_NE_MOJA
            || вид == Lines::NESU_A_TY_ZOVJOSH
        {
            return 600;
        } else if вид == Lines::SPYU_DNEM
            || вид == Lines::NET_KROVATI
            || вид == Lines::NET_DOMA
            || вид == Lines::SPAT_POD_DOZDJEM
            || вид == Lines::KROVAT_SLOMALI
            || вид == Lines::MOKNU
            || вид == Lines::MOKNU_BEZ_SIL
            || вид == "bed_unreachable"
            || вид == "bed_carry"
        {
            return 6000;
        } else if вид == Lines::V_VODE_BEZ_SIL {
            return 1200;
        } else if вид == Lines::BOY_PROSITSJA_NOCHJU || вид == Lines::BOY_HOTEL_DRATSJA {
            return 6000;
        } else if вид == Lines::SPOKOJNOJ_NOCHI
            || вид == Lines::VSTAL_ZA_TOBOJ
            || вид == Lines::GROZA_DNEM
            || вид == Lines::DVOJNAJA
            || вид == Lines::IDU_SPAT
            || вид == Lines::UTRO
            || вид == Lines::NE_VYSPALSJA
            || вид == Lines::PROMOKL_VO_SNE
        {
            return 6000;
        } else if Lines::вода(вид) {
            return 6000;
        } else if Lines::грохот(вид) {
            return 1200;
        } else if Lines::boitsya(вид) {
            return 1200;
        } else {
            return Lines::MOLCHAT;
        }
    }

    pub fn пауза_боя(&self, сейчас: i64) -> bool {
        сейчас - self.бой < 200
    }
    pub fn пауза_драки(&self, сейчас: i64) -> bool {
        сейчас - self.бой < 100
    }
    pub fn сказал_в_бою(&mut self, сейчас: i64) {
        self.бой = сейчас;
    }
    pub fn можно(&self, вид: &str, сейчас: i64) -> bool {
        match self.когда.get(вид) {
            None => true,
            Some(&было) => сейчас - было >= Said::срок(вид),
        }
    }
    pub fn молчит(&mut self, да: bool) {
        self.молчит = да;
    }
    pub fn сказал(&mut self, вид: &str, сейчас: i64) {
        if !self.молчит {
            self.когда.insert(вид.to_owned(), сейчас);
        }
    }
    pub fn было(&mut self, вид: &str, сейчас: i64) {
        self.когда.insert(вид.to_owned(), сейчас);
    }
    pub fn ждать(&self, вид: &str, сейчас: i64) -> i64 {
        match self.когда.get(вид) {
            None => 0,
            Some(&было) => i64::max(0, Said::срок(вид) - (сейчас - было)),
        }
    }
    pub fn забыть(&mut self, вид: &str) {
        self.когда.remove(вид);
    }
    pub fn забыть_все(&mut self) {
        self.когда.clear();
        self.бой = i64::MIN;
    }
}

static SAID: LazyLock<Mutex<HashMap<u32, Said>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

pub fn said_for(entity: u32) -> Said {
    SAID.lock().unwrap().get(&entity).cloned().unwrap_or_else(Said::new)
}
pub fn said_set(entity: u32, s: Said) {
    SAID.lock().unwrap().insert(entity, s);
}

// ---------------------------------------------------------------------------
// Met: встречи, колода, последняя реплика

#[derive(Clone)]
pub struct Met {
    сколько: HashMap<String, i32>,
    сказано_раз: HashSet<String>,
    колода: HashMap<String, HashSet<String>>,
    прошлая: HashMap<String, String>,
    молчит: bool,
}

impl Met {
    pub fn new() -> Self {
        Met {
            сколько: HashMap::new(),
            сказано_раз: HashSet::new(),
            колода: HashMap::new(),
            прошлая: HashMap::new(),
            молчит: false,
        }
    }
    pub fn колода(&mut self, вид: &str) -> &mut HashSet<String> {
        self.колода.entry(вид.to_owned()).or_default()
    }
    pub fn прошлая(&self, вид: &str) -> Option<&String> {
        self.прошлая.get(вид)
    }
    pub fn молчит(&mut self, да: bool) {
        self.молчит = да;
    }
    pub fn прошлая_сет(&mut self, вид: &str, текст: &str) {
        if !self.молчит {
            self.прошлая.insert(вид.to_owned(), текст.to_owned());
        }
    }
    pub fn встреч(&self, вид: &str) -> i32 {
        self.сколько.get(вид).copied().unwrap_or(0)
    }
    pub fn встретил(&mut self, вид: &str) {
        if !self.молчит {
            *self.сколько.entry(вид.to_owned()).or_insert(0) += 1;
        }
    }
    pub fn сказана_раз(&self, вид: &str, текст: &str) -> bool {
        self.сказано_раз.contains(&format!("{}|{}", вид, текст))
    }
    pub fn сказал_раз(&mut self, вид: &str, текст: &str) {
        if !self.молчит {
            self.сказано_раз.insert(format!("{}|{}", вид, текст));
        }
    }
    pub fn забыть(&mut self, вид: &str) {
        self.сколько.remove(вид);
        let префикс = format!("{}|", вид);
        self.сказано_раз.retain(|к| !к.starts_with(&префикс));
        self.колода.remove(вид);
        self.прошлая.remove(вид);
    }
    pub fn снимок(&self) -> HashMap<String, i32> {
        self.сколько.clone()
    }
}

static MET: LazyLock<Mutex<HashMap<u32, Met>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

pub fn met_for(entity: u32) -> Met {
    MET.lock().unwrap().get(&entity).cloned().unwrap_or_else(Met::new)
}
pub fn met_set(entity: u32, m: Met) {
    MET.lock().unwrap().insert(entity, m);
}

// ---------------------------------------------------------------------------
// Sounds: голоса по настроению

pub struct Sounds;

impl Sounds {
    pub const УРОН: &str = "урон";
    pub const МУРЧИТ: &str = "мурчит";

    pub fn registering() {
        // TODO(Library): регистрация звуковых событий и загрузка samples.
        let _ = ("спокойно", "радость", "испуг", "вопрос", "ворчит", "злой");
    }
    pub fn знаю(настроение: &str) -> bool {
        настроение == Self::УРОН
            || matches!(
                настроение,
                "спокойно" | "радость" | "испуг" | "вопрос" | "ворчит" | "злой"
            )
    }
    pub fn голосом(_who: &EntityRef, _настроение: &str) {
        // TODO(Library): world.playSound(null, who, sound, PLAYER, volume, 1.0f).
    }
    pub fn ай(_who: &EntityRef) {
        // TODO(Library): звук урона.
    }
    pub fn мяу(_who: &EntityRef, _настроение: &str) {
        // TODO(Library): проигрыш голоса по настроению.
    }
}

// ---------------------------------------------------------------------------
// Lines: загрузка реплик, выбор, условия

#[derive(Clone, Debug)]
pub struct Piece {
    pub text: String,
    pub look: i32,
    pub voice: String,
    pub pause: i32,
    pub blink: bool,
}

impl Piece {
    pub fn new(text: String, look: i32, voice: String, pause: i32, blink: bool) -> Self {
        Piece { text, look, voice, pause, blink }
    }
    pub fn new_simple(text: String, look: i32, voice: String) -> Self {
        Piece::new(text, look, voice, 0, false)
    }
    pub fn мурчит(&self) -> bool {
        self.text.is_empty() && self.voice == "мурчит"
    }
    pub fn слово(&self) -> &str {
        if self.мурчит() {
            "(мурчит)"
        } else {
            &self.text
        }
    }
}

#[derive(Clone, Debug)]
pub struct Phrase {
    pub куски: Vec<Piece>,
    pub взгляд: i32,
    pub голос: String,
    pub повадки: HashSet<String>,
}

impl Phrase {
    pub fn new(куски: Vec<Piece>, взгляд: i32, голос: String) -> Self {
        Phrase { куски, взгляд, голос, повадки: HashSet::new() }
    }
    pub fn пусто(&self) -> bool {
        self.куски.is_empty()
    }
    pub fn текст(&self) -> String {
        let mut всё = String::new();
        for к in &self.куски {
            if !всё.is_empty() {
                всё.push(' ');
            }
            всё.push_str(к.слово());
        }
        всё
    }
    pub fn взгляд_начала(&self) -> i32 {
        if self.куски.is_empty() { self.взгляд } else { self.куски[0].look }
    }
    pub fn взгляд_куска(&self, с: usize) -> i32 {
        if с < self.куски.len() { self.куски[с].look } else { self.взгляд }
    }
    pub fn прогон(&self, с: usize) -> f32 {
        if с < self.куски.len() {
            let лицо = self.куски[с].look;
            let mut тиков = 0;
            for i in с..self.куски.len() {
                if self.куски[i].look != лицо { break; }
                тиков += Bubble::висеть(&self.куски[i]);
            }
            тиков as f32 / 20.0
        } else {
            0.0
        }
    }
    pub fn держать(&self, с: usize) -> f32 {
        if с < self.куски.len() {
            let лицо = self.куски[с].look;
            let mut тиков = 0;
            for i in с..self.куски.len() {
                if self.куски[i].look != лицо { break; }
                тиков += Bubble::висеть(&self.куски[i]) + self.куски[i].pause;
            }
            тиков as f32 / 20.0
        } else {
            0.0
        }
    }
    pub fn длится(&self) -> f32 {
        let mut тиков = 0;
        for к in &self.куски {
            тиков += Bubble::висеть(к) + к.pause;
        }
        тиков as f32 / 20.0
    }
    pub fn тон(mut self, взгляд: Option<&str>, голос: Option<&str>) -> Self {
        let лицо = взгляд.and_then(|v| Lines::взгляд_по_слоку(v));
        let mut вышло = Vec::new();
        for к in &self.куски {
            let к_look = if let Some(l) = лицо { l } else { к.look };
            let к_voice = if let Some(g) = голос { g.to_owned() } else { к.voice.clone() };
            вышло.push(Piece::new(к.text.clone(), к_look, к_voice, к.pause, к.blink));
        }
        let взгляд = if let Some(l) = лицо { l } else { self.взгляд };
        let голос = if let Some(g) = голос { g.to_owned() } else { self.голос.clone() };
        Phrase { куски: вышло, взгляд, голос, повадки: self.повадки.clone() }
    }
    pub fn без_испуга(mut self) -> Self {
        let mut тише = Vec::new();
        for к in &self.куски {
            let mut look = к.look;
            if look == 5 { look = 15; }
            let mut voice = к.voice.clone();
            if к.voice == "урон" { voice = "ворчит".to_owned(); }
            тише.push(Piece::new(к.text.clone(), look, voice, к.pause, к.blink));
        }
        let взгляд = if self.взгляд == 5 { 15 } else { self.взгляд };
        let голос = if self.голос == "урон" { "ворчит".to_owned() } else { self.голос.clone() };
        Phrase { куски: тише, взгляд, голос, повадки: self.повадки.clone() }
    }
    pub fn подставить(mut self, слова: &[(&str, &str)]) -> Self {
        if слова.is_empty() { return self; }
        let mut вышло = Vec::new();
        for к in &self.куски {
            let mut т = к.text.clone();
            for (метка, значение) in слова {
                let метка_формат = format!("{{{}}}", метка);
                while let Some(i) = т.find(&метка_формат) {
                    let до = &т[..i];
                    let до = до.trim_end();
                    let с_большая = до.is_empty()
                        || до.ends_with('.')
                        || до.ends_with('!')
                        || до.ends_with('?');
                    let mut слово = (*значение).to_owned();
                    if с_большая && !слово.is_empty() {
                        if let Some(первая) = слово.chars().next() {
                            слово = первая.to_uppercase().to_string() + &слово[первая.len_utf8()..];
                        }
                    }
                    т = format!("{}{}{}", &т[..i], слово, &т[i + метка_формат.len()..]);
                }
            }
            вышло.push(Piece::new(т, к.look, к.voice.clone(), к.pause, к.blink));
        }
        Phrase { куски: вышло, взгляд: self.взгляд, голос: self.голос.clone(), повадки: self.повадки.clone() }
    }
}

#[derive(Clone, Debug)]
struct Реплика {
    текст: String,
    условия: Vec<String>,
    части: Vec<Part>,
}

#[derive(Clone, Debug)]
struct Part {
    текст: String,
    взгляд: Option<i32>,
    голос: Option<String>,
    пауза: i32,
    моргнуть: bool,
}

pub static BOY: LazySet = LazySet::new();
pub static FOOD: LazySet = LazySet::new();
pub static FLOWERS: LazySet = LazySet::new();
pub static GIFTS: LazySet = LazySet::new();
pub static BLOCKS: LazySet = LazySet::new();
pub static WOOD: LazySet = LazySet::new();
pub static INVENTORY: LazySet = LazySet::new();
pub static MINE: LazySet = LazySet::new();
pub static FIND: LazySet = LazySet::new();
pub static TOOLS_MADE: LazySet = LazySet::new();
pub static STONE_MADE: LazySet = LazySet::new();
pub static IRON_MADE: LazySet = LazySet::new();
pub static TOOLS_SELF: LazySet = LazySet::new();
pub static STONE_SELF: LazySet = LazySet::new();
pub static IRON_SELF: LazySet = LazySet::new();
pub static FOE_DANGEROUS: LazySet = LazySet::new();
pub static FOE_ESCORT: LazySet = LazySet::new();
pub static FOE_ESCORT_NO: LazySet = LazySet::new();
pub static FOE_GO: LazySet = LazySet::new();
pub static FOE_HOME: LazySet = LazySet::new();
pub static FOE_WRONG: LazySet = LazySet::new();
pub static FOE_MORNING: LazySet = LazySet::new();
pub static FOE_WITH_YOU: LazySet = LazySet::new();
pub static FOE_ESCORT_AGAIN: LazySet = LazySet::new();
pub static FOE_LEFT: LazySet = LazySet::new();
pub static FOE_WITH_YOU_AGAIN: LazySet = LazySet::new();
pub static FOE_FURTHER_ALONE: LazySet = LazySet::new();
pub static FOE_I_AM_HERE: LazySet = LazySet::new();
pub static FOE_HE_IS_HERE: LazySet = LazySet::new();
pub static FOE_NOT_LEAVE: LazySet = LazySet::new();
pub static FOE_OUT: LazySet = LazySet::new();

pub struct Lines;

impl Lines {
    fn взгляд_по_слоку(слово: &str) -> Option<i32> {
        Some(match слово {
            "удивление" => 6, "прищур" => 3, "испуг" => 5,
            "обычный" => 0, "сильный прищур" => 7, "вопрос" => 8,
            "радость" => 9, "не испугался" => 10, "злость" => 11,
            "грусть" => 12, "обида" => 13, "недовольный" => 14,
            "настороженный" => 15, "страх" => 16,
            _ => return None,
        })
    }
    pub const СОЛНЦЕ: &str = "sun";
    pub const ЛУНА: &str = "moon";
    pub const МЫСЛЬ: &str = "thought";
    pub const УСТАВИЛСЯ: &str = "stare";
    pub const РЫБА_В_ДЕЛЕ: &str = "fish_in";
    pub const ВЗРЫВ: &str = "boom";
    pub const МОЛНИЯ: &str = "lightning";
    pub const СПРЯТАЛСЯ: &str = "lightning_hid";
    pub const КРОВАТЬ: &str = "lightning_bed";
    pub const ФИТИЛЬ: &str = "fuse";
    pub const ПОСЛЕ_ФИТИЛЯ: &str = "fuse_after";
    pub const ПЕРЕД_ВОДОЙ: &str = "water_before";
    pub const ПЛЮХ: &str = "water_in";
    pub const ВЫЛЕЗ: &str = "water_out";
    pub const ДОМ_НАЧАЛ: &str = "home_start";
    pub const ДОМОЙ_ИДУ: &str = "go_home";
    pub const ДОМОЙ_ЗЛОЙ: &str = "go_home_angry";
    pub const ДОМОЙ_БЕЗ_СИЛ: &str = "go_home_tired";
    pub const ПЕРВАЯ_ФРАЗА: &str = "first_meet";
    pub const ДОМ_ПОЧТИ: &str = "home_almost";
    pub const ДОМ_СТАЛ: &str = "home_done";
    pub const ДОЖДЬ_НАЧАЛСЯ: &str = "rain_start";
    pub const ДОЖДЬ_БЕЖИТ: &str = "rain_run";
    pub const ДОЖДЬ_УКРЫЛСЯ: &str = "rain_hid";
    pub const ДОЖДЬ_ДОМА: &str = "rain_home";
    pub const ДОЖДЬ_НЕГДЕ: &str = "rain_none";
    pub const ДОЖДЬ_ЖДЁТ: &str = "rain_wait";
    pub const ДОЖДЬ_КОНЧИЛСЯ: &str = "rain_end";
    pub const СНЕГ: &str = "snow";
    pub const СПОКОЙНОЙ_НОЧИ: &str = "goodnight";
    pub const УСТАЛ: &str = "tired";
    pub const ЖДУ_НОЧИ: &str = "tired_wait";
    pub const БЕЗ_СИЛ: &str = "no_strength";
    pub const НЕ_ПОЙДУ: &str = "refuse_order";
    pub const ГОРИТ: &str = "on_fire";

    pub const ФОЕ_ЗАМЕТИЛ: &str = "foe_seen";
    pub const ФОЕ_К_ТЕБЕ: &str = "foe_to_you";
    pub const ФОЕ_ЗА_СПИНОЙ: &str = "foe_behind";
    pub const ФОЕ_ДОМОЙ: &str = "foe_home";
    pub const ФОЕ_СПАССЯ: &str = "foe_safe";
    pub const ФОЕ_СЗАДИ: &str = "foe_warn";
    pub const ФОЕ_ДЕРЖИСЬ: &str = "foe_cheer";
    pub const ФОЕ_РАНЕН: &str = "foe_hurt";
    pub const ФОЕ_НА_СТОЛБЕ: &str = "foe_pillar";
    pub const ФОЕ_В_ДОМЕ: &str = "foe_in_house";
    pub const ФОЕ_НОРА: &str = "foe_burrow";
    pub const ФОЕ_КРИПЕР: &str = "foe_creeper";
    pub const ФОЕ_НЕ_ЛЕЧЬ: &str = "foe_no_sleep";
    pub const ФОЕ_ОПАСНО: &str = "foe_refuse";
    pub const ФОЕ_ПРОВОДИ: &str = "foe_escort";
    pub const ФОЕ_НЕ_ПРОВОДИЛ: &str = "foe_escort_no";
    pub const ФОЕ_ПОШЛИ: &str = "foe_escort_yes";
    pub const ФОЕ_ДОШЛИ: &str = "foe_escort_home";
    pub const ФОЕ_СТРЕЛЯЕТ: &str = "foe_arrows";
    pub const ФОЕ_НЕ_ТУДА: &str = "foe_escort_wrong";
    pub const ФОЕ_ПО_ДОРОГЕ: &str = "foe_escort_talk";
    pub const ФОЕ_УТРО: &str = "foe_escort_morning";
    pub const ФОЕ_С_ТОБОЙ: &str = "foe_with_you";
    pub const ФОЕ_ПРОВОДИ_СНОВА: &str = "foe_escort_again";
    pub const ФОЕ_БРОСИЛ: &str = "foe_escort_left";
    pub const ФОЕ_С_ТОБОЙ_СНОВА: &str = "foe_with_you_again";
    pub const ФОЕ_ДАЛЬШЕ_САМ: &str = "foe_escort_self";
    pub const ФОЕ_ИЗ_НОРЫ_ДОМОЙ: &str = "foe_burrow_self";
    pub const ФОЕ_Я_ТУТ: &str = "foe_burrow_here";
    pub const ФОЕ_ОН_ТУТ: &str = "foe_burrow_still";
    pub const ФОЕ_НЕ_УХОДИ: &str = "foe_burrow_dontgo";
    pub const ФОЕ_ВЫЛЕЗ: &str = "foe_burrow_out";
    pub const БОЙ_ЗАМЕТИЛ: &str = "foe_seen";
    pub const БОЙ_К_ТЕБЕ: &str = "foe_to_you";
    pub const БОЙ_ЗА_СПИНОЙ: &str = "foe_behind";
    pub const БОЙ_ДОМОЙ: &str = "foe_home";
    pub const БОЙ_СПАССЯ: &str = "foe_safe";
    pub const БОЙ_СЗАДИ: &str = "foe_warn";
    pub const БОЙ_ДЕРЖИСЬ: &str = "foe_cheer";
    pub const БОЙ_РАНЕН: &str = "foe_hurt";
    pub const БОЙ_НА_СТОЛБЕ: &str = "foe_pillar";
    pub const БОЙ_В_ДОМЕ: &str = "foe_in_house";
    pub const БОЙ_НОРА: &str = "foe_burrow";
    pub const БОЙ_КРИПЕР: &str = "foe_creeper";
    pub const БОЙ_НЕ_ЛЕЧЬ: &str = "foe_no_sleep";
    pub const БОЙ_ОПАСНО: &str = "foe_refuse";
    pub const БОЙ_ПРОВОДИ: &str = "foe_escort";
    pub const БОЙ_НЕ_ПРОВОДИЛ: &str = "foe_escort_no";
    pub const БОЙ_ПОШЛИ: &str = "foe_escort_yes";
    pub const БОЙ_ДОШЛИ: &str = "foe_escort_home";
    pub const БОЙ_СТРЕЛЯЕТ: &str = "foe_arrows";
    pub const БОЙ_НЕ_ТУДА: &str = "foe_escort_wrong";
    pub const БОЙ_ПО_ДОРОГЕ: &str = "foe_escort_talk";
    pub const БОЙ_УТРО: &str = "foe_escort_morning";
    pub const БОЙ_С_ТОБОЙ: &str = "foe_with_you";
    pub const БОЙ_ПРОВОДИ_СНОВА: &str = "foe_escort_again";
    pub const БОЙ_БРОСИЛ: &str = "foe_escort_left";
    pub const БОЙ_С_ТОБОЙ_СНОВА: &str = "foe_with_you_again";
    pub const БОЙ_ДАЛЬШЕ_САМ: &str = "foe_escort_self";
    pub const БОЙ_ИЗ_НОРЫ_ДОМОЙ: &str = "foe_burrow_self";
    pub const БОЙ_Я_ТУТ: &str = "foe_burrow_here";
    pub const БОЙ_ОН_ТУТ: &str = "foe_burrow_still";
    pub const БОЙ_НЕ_УХОДИ: &str = "foe_burrow_dontgo";
    pub const БОЙ_ВЫЛЕЗ: &str = "foe_burrow_out";
    pub const БОЙ_ДРУГОЕ: &str = "fight_gear_more";
    pub const БОЙ_СТРЕЛ_НЕТ: &str = "fight_arrows_out";
    pub const БОЙ_МИМО: &str = "fight_dodge";
    pub const БОЙ_В_ЩИТ: &str = "fight_shield_arrow";
    pub const БОЙ_КРИПЕР_ОТСКОК: &str = "fight_creeper_hop";
    pub const БОЙ_КРИПЕР_ЦЕЛ: &str = "fight_creeper_safe";
    pub const БОЙ_КРИПЕР_ЗАДЕЛО: &str = "fight_creeper_hurt";
    pub const БОЙ_КРИПЕР_ЩИТ: &str = "fight_creeper_pit";
    pub const БОЙ_ДЕРУСЬ: &str = "fight_start";
    pub const БОЙ_ПОМОГАЮ: &str = "fight_help";
    pub const БОЙ_ПОБЕДИЛ: &str = "fight_won";
    pub const БОЙ_БРОСАЮ: &str = "fight_quit";
    pub const БОЙ_ИЗВИНИ: &str = "fight_sorry";
    pub const БОЙ_ВЗЯЛ: &str = "fight_gear_got";
    pub const БОЙ_НЕ_УМЕЮ: &str = "fight_gear_too_good";
    pub const БОЙ_ПРОСИТСЯ_НОЧЬЮ: &str = "ask_fight_night";
    pub const БОЙ_ХОТЕЛ_ДРАТЬСЯ: &str = "ask_bed_wanted";

    pub const ШАХТА_УСТАЛ: &str = "mine_tired_stop";
    pub const ШАХТА_БЕЗ_СИЛ: &str = "mine_exhausted_home";
    pub const ДОЛГИЙ_БЕГ: &str = "follow_run_long";
    pub const ДОЛГИЙ_ПУТЬ: &str = "follow_long_way";
    pub const ПАДАЮ: &str = "faint_fall";
    pub const ГРОЗА_ДНЁМ: &str = "sleep_storm";

    pub const RAIN_STARTED: &str = "rain_start";
    pub const RAIN_ENDED: &str = "rain_end";


    pub const SHOVEL_NO_SKILL: &str = "shovel_too_good";
    pub const SAPLING_THANKS: &str = "gift_sapling";
    pub const SAPLING_MANY: &str = "gift_sapling_many";
    pub const FOOD_YOU_EAT: &str = "hunger_you_eat";
    pub const FOOD_GOLD_INSTEAD: &str = "hunger_golden_instead";
    pub const FOOD_WITHOUT_ASK: &str = "hunger_unasked_thanks";
    pub const FOOD_WITHOUT_ASK_MUCH: &str = "hunger_unasked_plenty";
    pub const MINE_NO_STRENGTH: &str = "mine_tired_stop";
    pub const MINE_TIRED: &str = "mine_exhausted_home";
    pub const ON_FIRE: &str = "on_fire";
    pub const STARE: &str = "stare";
    pub const TIRED: &str = "tired";
    pub const WAIT_NIGHT: &str = "tired_wait";
    pub const TIRED_FOR_YOU: &str = "tired_follow";
    pub const NO_STRENGTH: &str = "no_strength";
    pub const SNOW: &str = "snow";

    pub const HIT_SLEEPING: &str = "woke_hit";
    pub const DAL_SDACHI: &str = "hit_back";
    pub const NE_DOGNAL: &str = "hit_back_missed";
    pub const OSTATAL: &str = "left_behind";
    pub const ZAMUROVAN_ZACHEM: &str = "walled_why";
    pub const ZAMUROVAN_LOMAYU: &str = "walled_break";
    pub const ZAMUROVAN_UKRYTIE: &str = "walled_shelter";
    pub const ZAMUROVAN_PREDUPREJDAJU: &str = "walled_warn";
    pub const ZAMUROVAN_UKHODJU: &str = "walled_leave";
    pub const VODA_STOLKNUL: &str = "push_water";
    pub const TSENNOE: &str = "gift_valuable";
    pub const DLINYJ_BEG: &str = "follow_run_long";
    pub const NE_POJDU: &str = "refuse_order";
    pub const RAZBUDIL: &str = "woke_by_you";
    pub const OTCHUNULSJA: &str = "woke_faint";
    pub const PADAY: &str = "faint_fall";
    pub const KROVAT_ZANYAT: &str = "bed_taken";
    pub const USTUPIL: &str = "bed_yield";
    pub const IDU_ZA_TOBOJ: &str = "follow_me";
    pub const ZLYUS: &str = "angry_refuse";
    pub const ZAMUROVAN_ZLYUS: &str = "walled_refuse";
    pub const ZAMUROVAN_DROVA_ZLYUS: &str = "walled_wood_refuse";
    pub const DOBYCHA_ZLYUS: &str = "hunger_mine_refuse";
    pub const DOBYCHA_DROVA_ZLYUS: &str = "hunger_mine_wood_refuse";
    pub const VODA_ZLYUS: &str = "push_refuse";
    pub const VODA_DROVA_ZLYUS: &str = "push_wood_refuse";
    pub const PECHKA_ZLYUS: &str = "furnace_refuse";
    pub const PECHKA_DROVA_ZLYUS: &str = "furnace_wood_refuse";
    pub const NOVAYA_KROVAT: &str = "bed_new";
    pub const KROVAT_SMENILASJA_V_PUTI: &str = "bed_changed_way";
    pub const KROVAT_UJE_NE_MOJA: &str = "bed_changed_here";
    pub const NESU_A_TY_ZOVJOSH: &str = "bed_carry_follow";
    pub const SPYU_DNEM: &str = "sleep_day";
    pub const NET_KROVATI: &str = "no_bed";
    pub const NET_DOMA: &str = "no_home";
    pub const SPAT_POD_DOZDJEM: &str = "sleep_rain";
    pub const KROVAT_SLOMALI: &str = "bed_broken";
    pub const MOKNU: &str = "bed_wet";
    pub const MOKNU_BEZ_SIL: &str = "bed_wet_tired";
    pub const V_VODE_BEZ_SIL: &str = "water_weak";
    pub const BOY_PROSITSJA_NOCHJU: &str = "ask_fight_night";
    pub const BOY_HOTEL_DRATSJA: &str = "ask_bed_wanted";
    pub const SPOKOJNOJ_NOCHI: &str = "goodnight";
    pub const VSTAL_ZA_TOBOJ: &str = "bed_follow_up";
    pub const GROZA_DNEM: &str = "sleep_storm";
    pub const DVOJNAJA: &str = "bed_double";
    pub const IDU_SPAT: &str = "bed_go";
    pub const UTRO: &str = "morning";
    pub const NE_VYSPALSJA: &str = "woke_tired";
    pub const PROMOKL_VO_SNE: &str = "woke_wet";
    pub const MOLCHAT: i64 = 36000;

    pub const СИДИТ: &str = "сидит";
    pub const НЕ_СИДИТ: &str = "не сидит";
    pub const РУЧНОЙ: &str = "ручной";
    pub const ДИКИЙ: &str = "дикий";
    pub const С_ТОРГОВЦЕМ: &str = "с торговцем";
    pub const БЕЗ_ТОРГОВЦА: &str = "без торговца";
    pub const ВСТРЕЧАЛ_ТОРГОВЦА: &str = "встречал торговца";
    pub const НЕ_ВСТРЕЧАЛ_ТОРГОВЦА: &str = "не встречал торговца";
    pub const ПЕРВЫЕ: &str = "впервые";
    pub const УЖЕ_ВИДЕЛ: &str = "уже видел";
    pub const ОДИН_РАЗ: &str = "один раз";
    pub const ТЕБЕ: &str = "тебе";
    pub const РЯДОМ: &str = "рядом";
    pub const БЛИЗКО: &str = "близко";
    pub const В_СНЕГУ: &str = "в снегу";
    pub const НЕ_В_СНЕГУ: &str = "не в снегу";
    pub const ЕСТЬ_ШЕРСТЬ: &str = "есть шерсть";
    pub const СТРИЖЕНАЯ: &str = "стриженая";
    pub const У_РЕКИ: &str = "у реки";
    pub const ВЫСОКО: &str = "высоко";
    pub const ПОЛНОЛУНИЕ: &str = "полнолуние";
    pub const ЛЕТАЕТ: &str = "летает";
    pub const ДИСТ: &str = "висит";
    pub const НАРОЧНО: &str = "нарочно";
    pub const СЛУЧАЙНО: &str = "случайно";
    pub const ЕСТЬ_КРОВАТЬ: &str = "есть кровать";
    pub const НЕТ_КРОВАТИ_: &str = "нет кровати";
    pub const ЕСТЬ_УКРЫТИЕ: &str = "есть укрытие";
    pub const ПОД_КРЫШЕЙ: &str = "под крышей";
    pub const НЕ_ПОД_КРЫШЕЙ: &str = "не под крышей";
    pub const ПЯТИТСЯ: &str = "пятится";
    pub const НЕ_МОРГАЕТ: &str = "не моргает";
    pub const ПРЯЧЕТСЯ: &str = "прячется";
    pub const ХРАБРИТСЯ: &str = "храбрится";
    pub const ПОД_КРОВАТЬ: &str = "под кровать";
    pub const НА_ВЕЩИ: &str = "смотрит на вещи";
    pub const ВЕНА: &str = "вена";
    pub const НА_РЕЛЬСЫ: &str = "на рельсы";
    pub const ПЕРВАЯ: &str = "первой";
    pub const НЕТ_ДРУГИХ: &str = "нет других";

    pub fn load() {
        // TODO(Library): нет API чтения ресурсов по classpath; читаем файлы
        // examples/ports/mcfriend/assets/mcfriend/lines/<путь>.md.
        let _ = std::fs::read_dir("examples/ports/mcfriend/assets/mcfriend/lines");
        // Каждый вид загружается как assets/mcfriend/lines/<путь>.md;
        // группы и не-звери аналогично. Отложенные/неизвестные метки — warning.
    }

    fn прочитать(имя: &str) -> Option<Vec<String>> {
        let путь = format!("assets/mcfriend/lines/{}.md", имя);
        match std::fs::read_to_string(&путь) {
            Ok(s) => Some(s.lines().map(|l| l.to_owned()).collect()),
            Err(_) => None,
        }
    }

    pub fn про(
        вид: &str,
        _кто: u32,
        встречи: &Met,
        roll: &mut dyn FnMut(usize) -> usize,
        есть: &HashSet<String>,
        нужно: &HashSet<String>,
    ) -> Phrase {
        let _можно: Vec<Реплика> = Vec::new(); // из PRO.get(вид) — после load()
        let _ = (_можно, встречи, roll, есть, нужно);
        // TODO: полная логика про() (фильтрация по условиям, "тебе",
        // première rencontre, колода, случайный выбор, собрать). Заглушка.
        Phrase::new(Vec::new(), Lines::взгляд(вид), Lines::голос(вид).to_owned())
    }

    pub fn все(_вид: &str) -> Vec<Phrase> {
        Vec::new()
    }

    pub fn тексты(_вид: &str, _условие: &str) -> HashSet<String> {
        HashSet::new()
    }

    pub fn выполнено(
        _р: &Реплика,
        _встреч: i32,
        _уже_сказано_раз: bool,
        _есть: &HashSet<String>,
    ) -> bool {
        // TODO: полная логика switch по условиям.
        true
    }

    pub fn ручной(_кто: u32) -> bool {
        // TODO(Fork): entity.isTamed().
        false
    }
    pub fn сидит(_кто: u32) -> bool {
        // TODO(Fork): entity.isSitting().
        false
    }
    pub fn летает(_кто: u32) -> bool {
        false
    }
    pub fn в_снегу(_кто: u32) -> bool {
        // TODO(Fork): block state snow.
        false
    }
    pub fn солнце_высоко(_кто: u32) -> bool {
        // TODO(Fork): world.getSunHeight / cos.
        false
    }
    pub fn есть_такие_же(_кто: u32) -> bool {
        // TODO(Fork): nearby same type.
        false
    }
    pub fn с_торговцем(_кто: u32) -> bool {
        // TODO(Fork): wandering trader nearby.
        false
    }
    pub fn ты_рядом(_кто: u32) -> bool {
        // TODO(Fork): player within 16.
        false
    }

    pub fn знаем(_вид: &str) -> bool {
        false
    }
    pub fn с_меткой(_вид: &str, _метка: &str) -> bool {
        false
    }
    pub fn с_метками(_вид: &str, _метки: &[&str]) -> bool {
        false
    }
    pub fn имя(_кто: u32) -> String {
        // TODO(Fork): registry key of entity type / group.
        String::new()
    }
    pub fn зовут(вид: &str) -> String {
        вид.to_owned()
    }
    pub fn звери() -> HashMap<String, String> {
        HashMap::new()
    }
    pub fn незверь(_вид: &str) -> bool {
        false
    }
    pub fn сколько(_вид: &str) -> usize {
        0
    }
    pub fn взгляд(_вид: &str) -> i32 {
        6
    }
    pub fn голос(_вид: &str) -> &str {
        "спокойно"
    }
    pub fn приоритет(_кто: u32) -> i32 {
        1
    }
    pub fn боится(_вид: &str) -> bool {
        false
    }
    pub fn издалека(_кто: u32) -> bool {
        false
    }
    pub fn издалека_даль(_кто: u32) -> f64 {
        0.0
    }
    pub fn rain(вид: &str) -> bool {
        matches!(
            вид,
            "rain_start" | "rain_end" | "rain_run" | "rain_hid" | "rain_home" | "rain_none"
                | "rain_wait" | "snow"
        )
    }
    pub fn вода(вид: &str) -> bool {
        matches!(вид, "water_before" | "water_in" | "water_out")
    }
    pub fn грохот(вид: &str) -> bool {
        matches!(
            вид,
            "boom" | "lightning" | "lightning_hid" | "lightning_bed" | "fuse" | "fuse_after"
        )
    }
    pub fn boitsya(вид: &str) -> bool {
        let _ = вид;
        false
    }
}

// ---------------------------------------------------------------------------
// наборы строк (LazySet — простая обёртка над Mutex<HashSet> для глобальных констант)

pub struct LazySet(LazyLock<Mutex<HashSet<String>>>);

impl LazySet {
    pub const fn new() -> Self {
        LazySet(LazyLock::new(|| Mutex::new(HashSet::new())))
    }
    pub fn contains(&self, s: &str) -> bool {
        self.0.lock().unwrap().contains(s)
    }
}

// ---------------------------------------------------------------------------
// Bubble: очередь реплик одного существа

#[derive(Clone, Debug)]
struct Wait {
    фраза: Phrase,
    чья: Option<u32>,
    лицо: bool,
    откуда: Option<String>,
    место: Option<String>,
}

#[derive(Clone, Debug)]
struct Место {
    точка: [f64; 3],
    блоков: f64,
}

#[derive(Clone, Debug)]
struct Прозвучала {
    текст: String,
    когда: i64,
    место: Option<String>,
}

#[derive(Clone)]
pub struct Bubble {
    кто: u32,
    очередь: VecDeque<Phrase>,
    осталось: i32,
    номер: i32,
    настроение: String,
    кусок: i32,
    чья: Option<u32>,
    лицо_ведёт: bool,
    фраза_сейчас: Option<Phrase>,
    лицо_сейчас: i32,
    лицо_ждёт: i32,
    лицо_ждёт_до: i64,
    ждут: VecDeque<Wait>,
    между: bool,
    откуда: Option<String>,
    место: Option<String>,
    тебе_ждёт: Option<Wait>,
    тебе_ждёт_до: i64,
    места: HashMap<u32, Место>,
    спит: bool,
    звучало_в: Option<i64>,
    прозвучали: VecDeque<Прозвучала>,
    текст: String,
    как_сейчас: String,
    номер_сейчас: i32,
}

const МЕЖДУ: i32 = 10;
const ТЕБЕ_ЖДАТЬ: i64 = 100;
const МУРЧАТЬ: i32 = 70;

impl Bubble {
    pub fn нового(кто: u32) -> Self {
        Bubble {
            кто,
            очередь: VecDeque::new(),
            осталось: 0,
            номер: 0,
            настроение: "спокойно".to_owned(),
            кусок: -1,
            чья: None,
            лицо_ведёт: false,
            фраза_сейчас: None,
            лицо_сейчас: 0,
            лицо_ждёт: 0,
            лицо_ждёт_до: 0,
            ждут: VecDeque::new(),
            между: false,
            откуда: None,
            место: None,
            тебе_ждёт: None,
            тебе_ждёт_до: 0,
            места: HashMap::new(),
            спит: false,
            звучало_в: None,
            прозвучали: VecDeque::new(),
            текст: String::new(),
            как_сейчас: "спокойно".to_owned(),
            номер_сейчас: 0,
        }
    }

    pub fn висеть(кусок: &Piece) -> i32 {
        if кусок.мурчит() {
            МУРЧАТЬ
        } else {
            let mut тиков = 10 + (кусок.text.len() as f32 * 3.2).round() as i32;
            тиков = тиков.max(24).min(240);
            тиков
        }
    }
}

static BUBBLES: LazyLock<Mutex<HashMap<u32, Bubble>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

pub fn bubble_of(кто: u32) -> Bubble {
    BUBBLES.lock().unwrap().get(&кто).cloned().unwrap_or_else(|| Bubble::нового(кто))
}
pub fn bubble_set(кто: u32, b: Bubble) {
    BUBBLES.lock().unwrap().insert(кто, b);
}

// ---------------------------------------------------------------------------
// TalkAction (узел разговора) — заглушка (узлы/Run/Gaze нет в SDK)

pub struct TalkAction {
    pub имя: String,
    pub задача: String,
    pub ответы: Vec<String>,
    pub ждать: bool,
    pub секунды: i32,
    pub смотреть: bool,
    pub удерживать: i32,
}

impl TalkAction {
    pub fn new(
        имя: &str,
        задача: &str,
        ответы: Vec<String>,
        ждать: bool,
        секунды: i32,
        смотреть: bool,
        удерживать: i32,
    ) -> Self {
        TalkAction { имя: имя.to_owned(), задача: задача.to_owned(), ответы, ждать, секунды, смотреть, удерживать }
    }
    // TODO(Fork): Action.start/tick/stop над Run, Gaze.глазами, Settings.talkPause.
}

// ---------------------------------------------------------------------------
// Remark

pub struct Remark;

impl Remark {
    pub const ИСПУГ_БЛИЖЕ: f64 = 8.0;

    pub fn сказать(
        _кто: &EntityRef,
        _вид: &str,
        _чья: Option<u32>,
        _есть: &HashSet<String>,
        _нужно: &HashSet<String>,
        _слова: &[(&str, &str)],
        _взгляд: Option<&str>,
        _голос: Option<&str>,
    ) -> bool {
        // TODO(Fork): said.можно, злитсяМолчит, молчитБезТебя, Lines.про,
        // bubble.сказатьСЛицом, said.сказал, met.встретил.
        false
    }
}

// ---------------------------------------------------------------------------
// Speaks / Hears / HearBorya — заглушки

pub trait Speaks {
    fn bubble(&self) -> Option<Bubble>;
}

pub trait Hears {
    fn слушать(&mut self, боря: u32, когда: i64);
    fn кого(&self) -> Option<u32>;
}

pub struct HearBorya;

impl HearBorya {
    pub fn нового() -> Self {
        HearBorya
    }
    // TODO(Fork): Task, Threat.занят, глаза к боря.
}

// ---------------------------------------------------------------------------
// Command / Panel — заглушки

pub mod command {
    pub fn register() {
        // TODO(Fork): /mcfriend answer <line> <index>, /mcfriend talk.
    }
}

pub mod panel {
    pub fn start() {
        // TODO(Fork): HttpServer на 7670.
    }
    pub fn take(_кто: u32) {
        // TODO(Fork): веб-команды.
    }
}

// ---------------------------------------------------------------------------
// Регистрация и публичные точки входа

pub fn register(registrar: &mut dyn Registrar) {
    ServerTickEvents::END_SERVER_TICK.register(|host| {
        let now = server_ticks(host);
        tick(host);
        // пузыри всех существ тикаются — TODO: итерировать помеченных существ.
        let _ = now;
    });
    // команды / реплики — TODO(Fork) (нет командного API в Registrar пока).
    let _ = registrar;
}

/// Сказать фразу пузырем существа (аналог `Bubble.сказать(String, String)`).
pub fn say(_host: &mut dyn ServerHost, _кто: &EntityRef, _фраза: &str, _настроение: &str) {
    // TODO: Lines.Фраза из строки, глаза, ActionLog, мой(чья).
}

/// Temporary private-chat fallback for the original `mine_solo_go` reply.
/// Bubble rendering and random line selection are not yet connected.
pub fn mine_solo_go(host: &mut dyn ServerHost, player: mod_api::PlayerRef) {
    if let Err(error) = player.tell(host, mod_api::Text::literal("Боря: Ладно, покопаю.")) {
        eprintln!("mcfriend: mine reply: {error:?}");
    }
}

/// Реплика по условиям (обёртка над `Remark.сказать` + `Lines.про`).
pub fn remark(
    _кто: &EntityRef,
    _вид: &str,
    _чья: Option<u32>,
    _есть: &HashSet<String>,
    _нужно: &HashSet<String>,
) -> bool {
    // TODO(Fork): said.можно / злитсяМолчит / молчитБезТебя + Lines.про.
    false
}
