//! Server-authoritative citizen quest interaction and BlockUI window.
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use mod_api::{PayloadCodec, PayloadId, Registrar, ServerHost, ToClient};

const WINDOW: &str = "minecolonies:gui/citizen/windowinteraction.xml";
const OPEN: &str = "minecolonies:quest_dialogue";
const RESPONSE: &str = "minecolonies:interaction_response";

#[derive(Clone, Debug, PayloadCodec)]
struct Page {
    dimension: String,
    colony: i32,
    citizen: i32,
    key: String,
    text: String,
    args: Vec<String>,
    answers: Vec<String>,
}
#[derive(Clone, Debug, PayloadCodec)]
struct InteractionResponse {
    dimension: String,
    colony: i32,
    citizen: i32,
    key: String,
    response: i32,
}
struct Session {
    dimension: String,
    colony: i32,
    citizen: i32,
    entity: u32,
    entity_uuid: u128,
    serial: u64,
    registry: Arc<minecolonies_quests::QuestRegistry>,
    conversation: minecolonies_quests::Conversation,
}
static SEND: OnceLock<ToClient<Page>> = OnceLock::new();
static SESSIONS: OnceLock<Mutex<HashMap<u128, Session>>> = OnceLock::new();
static PENDING: Mutex<Option<Page>> = Mutex::new(None);
static CURRENT: Mutex<Option<Page>> = Mutex::new(None);
static ACTION: Mutex<Option<String>> = Mutex::new(None);
static SERIAL: AtomicU64 = AtomicU64::new(1);

fn key(serial: u64) -> String {
    serde_json::json!({"text": format!("minecolonies:quest/{serial}")}).to_string()
}
fn page(session: &Session) -> Option<Page> {
    let current = &session.conversation.current;
    if current.options.len() > 4 || current.text.key.len() > 1024
        || current.options.iter().any(|(text, _)| text.key.len() > 1024) { return None; }
    Some(Page {
        dimension: session.dimension.clone(), colony: session.colony, citizen: session.citizen,
        key: key(session.serial), text: current.text.key.clone(), args: current.text.args.clone(),
        answers: current.options.iter().map(|(text, _)| text.key.clone()).collect(),
    })
}
fn near(host: &dyn ServerHost, player: mod_api::PlayerRef, entity: mod_api::EntityRef) -> bool {
    let (Some(a), Some(b)) = (player.entity().position(host), entity.position(host)) else { return false };
    a.into_iter().zip(b).map(|(a, b)| (a - b) * (a - b)).sum::<f64>() <= 36.0
}
fn permitted(host: &mut dyn ServerHost, player: mod_api::PlayerRef, colony_id: i32) -> bool {
    let Ok(manager) = crate::colony_manager::read_level(host) else { return false };
    let mut colonies = manager.colonies.iter().filter(|c|
        matches!(c.get(&"id".into()), Some(mod_api::Tag::Int(id)) if *id == colony_id));
    let Some(colony) = colonies.next() else { return false };
    if colonies.next().is_some() { return false; }
    let Ok(permissions) = crate::permissions::read(colony) else { return false };
    let bypass = player.permission_level(host).is_some_and(|n| n >= 2)
        && player.game_mode(host) == Some(mod_api::GameMode::Creative);
    crate::permissions::allowed(&permissions, player.uuid(), minecolonies_colony::permissions::Action::ManageHuts, bypass)
}

pub(crate) fn open(host: &mut dyn ServerHost, player: mod_api::PlayerRef, entity_id: u32) -> bool {
    let Some(token) = SEND.get() else { return false };
    let Some(entity) = host.entity(entity_id) else { return false };
    if !near(host, player, entity) || entity.level(host) != player.entity().level(host) { return false; }
    let Some(entity_uuid) = entity.known_uuid(host) else { return false };
    let Some((colony, citizen)) = crate::citizens::quest_identity(host, entity) else { return false };
    if !permitted(host, player, colony) { return false; }
    let Some(registry) = crate::research_data::quests() else { return false };
    let Ok(conversation) = crate::quest_runtime::open_dialogue(host, player, colony, citizen) else { return false };
    let session = Session { dimension: host.dimension().to_owned(), colony, citizen,
        entity: entity_id, entity_uuid, serial: SERIAL.fetch_add(1, Ordering::Relaxed), registry, conversation };
    let Some(page) = page(&session) else { return false };
    let Ok(mut sessions) = SESSIONS.get_or_init(|| Mutex::new(HashMap::new())).lock() else { return false };
    if sessions.len() >= 1024 && !sessions.contains_key(&player.uuid()) { return false; }
    if token.send(host, player, &page).is_err() { return false; }
    sessions.insert(player.uuid(), session);
    true
}

pub(crate) fn register(r: &mut dyn Registrar) {
    let mut handlers = r.payload_handlers();
    let mut reg = handlers.registrar("1").optional();
    let send = reg.play_to_client_typed::<Page>(PayloadId(OPEN.into()), |page, _| {
        if page.answers.len() > 4 || page.args.len() > 16 || page.dimension.len() > 256
            || page.answers.iter().any(|v| v.len() > 1024) || page.args.iter().any(|v| v.len() > 1024)
            || page.text.len() > 1024 || page.key.len() > 4096 || page.colony <= 0 || page.citizen <= 0 {
            return Err("invalid quest dialogue".into());
        }
        *PENDING.lock().map_err(|e| e.to_string())? = Some(page);
        Ok(())
    });
    let _ = SEND.set(send);
    reg.play_to_server_typed::<InteractionResponse>(PayloadId(RESPONSE.into()), |message, cx| {
        let player = cx.player().map_err(|e| format!("{e:?}"))?;
        let host = cx.server_host().map_err(|e| format!("{e:?}"))?;
        if message.dimension.len() > 256 || message.key.len() > 4096 || !(0..4).contains(&message.response) {
            return Err("invalid quest response".into());
        }
        let mut session = SESSIONS.get_or_init(|| Mutex::new(HashMap::new())).lock()
            .map_err(|e| e.to_string())?.remove(&player.uuid()).ok_or("quest session unavailable")?;
        if message.dimension != session.dimension || message.colony != session.colony
            || message.citizen != session.citizen || message.key != key(session.serial)
            || host.dimension() != session.dimension { return Err("stale quest response".into()); }
        if !crate::research_data::quests().is_some_and(|r| Arc::ptr_eq(&r, &session.registry)) {
            return Err("quest data reloaded".into());
        }
        let entity = host.entity(session.entity).ok_or("citizen unavailable")?;
        if entity.known_uuid(host) != Some(session.entity_uuid)
            || crate::citizens::quest_identity(host, entity) != Some((session.colony, session.citizen))
            || !near(host, player, entity) || !permitted(host, player, session.colony) { return Err("citizen out of reach or permission denied".into()); }
        let level = player.entity().level(host).ok_or("level unavailable")?;
        if entity.level(host) != Some(level) { return Err("citizen in another level".into()); }
        let result = crate::quest_runtime::respond_dialogue(
            host, level, player, session.colony, &mut session.conversation, message.response as usize,
        )?;
        if matches!(result, minecolonies_quests::Reply::Show(_)) {
            session.serial = SERIAL.fetch_add(1, Ordering::Relaxed);
            let page = page(&session).ok_or("dialogue too large")?;
            SEND.get().ok_or("dialogue channel unavailable")?.send(host, player, &page).map_err(|e| format!("{e:?}"))?;
            SESSIONS.get().unwrap().lock().map_err(|e| e.to_string())?.insert(player.uuid(), session);
        }
        Ok(())
    });
}

pub(crate) fn tick(host: &mut dyn mod_api::ClientHost) {
    if let Some(page) = PENDING.lock().ok().and_then(|mut p| p.take()) {
        if let Ok(mut action) = ACTION.lock() { *action = None; }
        if blockui::open_xml_with_handler(host, WINDOW, |event| {
            if let Ok(mut action) = ACTION.lock() { *action = Some(event.pane); }
        }).is_ok() {
            blockui::set_visible("requestItem", false);
            blockui::set_text_component("chat", mod_api::Text::translate(&page.text, page.args.iter().map(|s| mod_api::Text::literal(s.clone())).collect()));
            for i in 0..4 {
                let id = format!("questOption{i}");
                blockui::set_visible(&id, i < page.answers.len());
                if let Some(answer) = page.answers.get(i) {
                    blockui::set_text_component(&id, mod_api::Text::translate(answer, vec![]));
                }
            }
            if let Ok(mut current) = CURRENT.lock() { *current = Some(page); }
        }
    }
    if blockui::active_xml().as_deref() != Some(WINDOW) {
        if let Ok(mut current) = CURRENT.lock() { *current = None; }
        if let Ok(mut action) = ACTION.lock() { *action = None; }
        return;
    }
    let Some(action) = ACTION.lock().ok().and_then(|mut a| a.take()) else { return };
    if action == "cancel" { blockui::close_xml(host); return; }
    let Some(index) = action.strip_prefix("questOption").and_then(|n| n.parse::<usize>().ok()) else { return };
    let Some(page) = CURRENT.lock().ok().and_then(|mut c| c.take()) else { return };
    if index >= page.answers.len() { return; }
    let response = InteractionResponse { dimension: page.dimension, colony: page.colony,
        citizen: page.citizen, key: page.key, response: index as i32 };
    if let Ok(bytes) = mod_api::encode_payload(&response, 16 * 1024) {
        let _ = host.queue_payload_to_server(&PayloadId(RESPONSE.into()), mod_api::PayloadBytes(bytes));
    }
    blockui::close_xml(host);
}

pub(crate) fn clear() {
    if let Ok(mut p) = PENDING.lock() { *p = None; }
    if let Ok(mut p) = CURRENT.lock() { *p = None; }
    if let Ok(mut p) = ACTION.lock() { *p = None; }
}
pub(crate) fn clear_sessions() {
    if let Some(sessions) = SESSIONS.get() { if let Ok(mut sessions) = sessions.lock() { sessions.clear(); } }
}
pub(crate) fn player_left(player: u128) {
    if let Some(sessions) = SESSIONS.get() { if let Ok(mut sessions) = sessions.lock() { sessions.remove(&player); } }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn interaction_response_uses_java_field_order() {
        let response = InteractionResponse {
            dimension:"a:b".into(), colony:3, citizen:7, key:r#"{"text":"k"}"#.into(), response:2,
        };
        let bytes = mod_api::encode_payload(&response, 1024).unwrap();
        assert_eq!(&bytes[..12], &[3, b'a', b':', b'b', 0,0,0,3, 0,0,0,7]);
        let decoded: InteractionResponse = mod_api::decode_payload(&bytes).unwrap();
        assert_eq!(decoded.key, response.key);
        assert_eq!(decoded.response, 2);
        assert_ne!(key(1), key(2));
    }
    #[test]
    fn shipped_window_has_each_answer_button() {
        use blockui::blockui::{layout_window, PaneParams, Resources};
        let guis = [(WINDOW.to_owned(), PaneParams::parse(include_str!(
            "../assets/minecolonies/gui/citizen/windowinteraction.xml")).unwrap())].into();
        let layout = layout_window(WINDOW, &Resources { guis: &guis, texture_size: &|_| None }).unwrap();
        for id in ["chat", "questOption0", "questOption1", "questOption2", "questOption3", "cancel"] {
            assert!(layout.find(id).is_some(), "missing {id}");
        }
    }
}
