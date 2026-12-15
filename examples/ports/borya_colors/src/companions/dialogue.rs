//! Dialogue — loading dialogue lines from assets and speaking via bubble packets.
use mod_api::{AssetManager, Host, Player, ServerHost, Text, Uuid};
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, OnceLock};
use tracing::{info, warn};

#[derive(Debug, Clone)]
pub struct Piece {
    pub text: String,
    pub face: i32,
    pub mood: String,
}

#[derive(Debug, Clone)]
pub struct Phrase {
    pub pieces: Vec<Piece>,
    pub face: i32,
    pub mood: String,
}

impl Piece {
    pub fn new(text: String, face: i32, mood: String) -> Self {
        Self { text, face, mood }
    }
}

impl Phrase {
    pub fn new(pieces: Vec<Piece>, face: i32, mood: String) -> Self {
        Self { pieces, face, mood }
    }
}

// In-memory cache of loaded dialogue: locale -> event -> list of lines
static DIALOGUE_CACHE: OnceLock<Mutex<HashMap<String, HashMap<String, Vec<String>>>>> =
    OnceLock::new();
static LOADED: OnceLock<bool> = OnceLock::new();

const FALLBACK_LOCALE: &str = "en_us";
const SUPPORTED_LOCALES: &[&str] = &["en_us", "ru_ru", "uk_ua"];
const DIALOGUE_ROOT: &str = "borya_colors/dialogue/";

/// Load all dialogue JSON files from assets.
pub fn load() {
    if LOADED.get_or_init(|| false).clone() {
        return;
    }

    let mut loaded = HashMap::new();

    for locale in SUPPORTED_LOCALES {
        let path = format!("{}{}.json", DIALOGUE_ROOT, locale);
        match AssetManager::load_text(&path) {
            Ok(content) => {
                if let Ok(map) = serde_json::from_str::<HashMap<String, Vec<String>>>(&content) {
                    loaded.insert(locale.to_string(), map);
                } else {
                    warn!("Failed to parse dialogue JSON for locale: {}", locale);
                }
            }
            Err(e) => {
                warn!("Failed to load dialogue asset {}: {}", path, e);
            }
        }
    }

    // Ensure fallback exists
    if !loaded.contains_key(FALLBACK_LOCALE) {
        loaded.insert(FALLBACK_LOCALE.to_string(), HashMap::new());
    }

    let cache = DIALOGUE_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    *cache.lock().unwrap() = loaded;

    let total_phrases: usize = cache
        .lock()
        .unwrap()
        .get(FALLBACK_LOCALE)
        .map(|m| m.values().map(|v| v.len()).sum())
        .unwrap_or(0);

    info!(
        "borya_colors: Loaded {} dialogue phrases in {} locales",
        total_phrases,
        SUPPORTED_LOCALES.len()
    );
    LOADED.get_or_init(|| true);
}

/// Get the player's locale (lowercase, e.g., "en_us").
pub fn locale(player: Option<&Player>) -> String {
    player
        .and_then(|p| p.locale())
        .unwrap_or_else(|| FALLBACK_LOCALE.to_string())
        .to_lowercase()
}

/// Get dialogue entries for an event in a locale, falling back to English.
pub fn entries(locale: &str, event: &str) -> Vec<String> {
    let cache = DIALOGUE_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    let map = cache.lock().unwrap();
    map.get(locale)
        .and_then(|m| m.get(event).cloned())
        .or_else(|| map.get(FALLBACK_LOCALE).and_then(|m| m.get(event).cloned()))
        .unwrap_or_default()
}

/// Count total English phrases.
pub fn count() -> usize {
    let cache = DIALOGUE_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    cache
        .lock()
        .unwrap()
        .get(FALLBACK_LOCALE)
        .map(|m| m.values().map(|v| v.len()).sum())
        .unwrap_or(0)
}

/// Get the owner player of a companion entity.
pub fn owner(host: &dyn Host, entity_id: u32) -> Option<Player> {
    // This would need the mcfriend:borya attachment to get the owner UUID
    // For now, return None — to be implemented when entity access is available
    None
}

/// Speak a dialogue line for a companion.
/// Returns true if a line was spoken.
pub fn say(
    host: &mut dyn ServerHost,
    entity_id: u32,
    event: &str,
    friend: Option<u32>,
    action: crate::companions::action::Action,
    visitor: Option<Uuid>,
) -> bool {
    // Check if entity exists and is server-side
    if host.level_by_entity(entity_id).is_none() {
        return false;
    }

    // Get owner
    let owner_uuid = get_owner_uuid(host, entity_id)?;
    let owner_player = host.player(owner_uuid)?;
    let loc = locale(Some(&owner_player));
    let choices = entries(&loc, event);

    if choices.is_empty() {
        return false;
    }

    // TODO: Check if already speaking (bubble).говорящий()
    // For now, just pick a random line
    use rand::Rng;
    let mut rng = rand::rng();
    let mut index = rng.random_range(0..choices.len());

    // Avoid repeating the same line
    // TODO: Track last spoken per entity

    let template = &choices[index];
    let entity_name = host
        .entity(entity_id)
        .ok()
        .flatten()
        .and_then(|e| e.custom_name(host))
        .unwrap_or_default();
    let friend_name = friend
        .and_then(|f| host.entity(f).ok().flatten())
        .and_then(|e| e.custom_name(host))
        .unwrap_or_else(|| friend_word(&loc));
    let player_name = owner_player
        .custom_name(host)
        .unwrap_or_else(|| friend_word(&loc));
    let visitor_name = visitor
        .and_then(|v| host.player(v))
        .and_then(|p| p.custom_name(host))
        .unwrap_or_else(|| friend_word(&loc));
    let color_name = get_color_name(host, entity_id);

    let text = template
        .replace("{name}", &entity_name)
        .replace("{friend}", &friend_name)
        .replace("{player}", &player_name)
        .replace("{visitor}", &visitor_name)
        .replace("{color}", &color_name);

    // Create phrase and send to client via bubble packet
    let phrase = Phrase::new(
        vec![Piece::new(text, action.face(), "спокойно".to_string())],
        action.face(),
        "спокойно".to_string(),
    );

    // TODO: Send bubble packet when BubbleHud is ported
    tracing::info!("Borya says [{}]: {}", event, phrase.pieces[0].text);

    true
}

fn get_owner_uuid(host: &dyn Host, entity_id: u32) -> Option<Uuid> {
    // Query the mcfriend:borya attachment for owner
    static BORYA_ATTACHMENT: OnceLock<
        horizon_core_api::attachments::AttachmentType<mod_api::Compound>,
    > = OnceLock::new();
    let attachment = BORYA_ATTACHMENT.get_or_init(|| {
        horizon_core_api::attachments::AttachmentRegistry::saved(
            "mcfriend",
            "borya",
            || mod_api::Compound::new(),
            horizon_core_api::attachments::AttachmentCodec {
                encode: |v| Ok(v.clone()),
                decode: |v| Ok(v.clone()),
            },
            false,
            horizon_core_api::attachments::Audience::TrackingClients,
        )
    });

    if let Ok(Some(compound)) = attachment.get_existing(
        host.attachments(),
        horizon_core_api::attachments::Holder::Entity(entity_id),
    ) {
        compound
            .get("owner")
            .and_then(mod_api::Tag::as_long_array)
            .and_then(|arr| {
                if arr.len() == 2 {
                    Some(((arr[0] as u128) << 64) | (arr[1] as u128 & 0xFFFF_FFFF_FFFF_FFFF))
                } else {
                    None
                }
            })
    } else {
        None
    }
}

fn get_color_name(host: &dyn Host, entity_id: u32) -> String {
    let color =
        crate::borya_colors::color_state::get_color(host, mod_api::EntityRef::new(entity_id));
    if color >= 0 {
        // Map dye color index to name
        const DYE_NAMES: &[&str] = &[
            "white",
            "orange",
            "magenta",
            "light_blue",
            "yellow",
            "lime",
            "pink",
            "gray",
            "light_gray",
            "cyan",
            "purple",
            "blue",
            "brown",
            "green",
            "red",
            "black",
        ];
        DYE_NAMES
            .get(color as usize)
            .map(|s| s.replace('_', " "))
            .unwrap_or("black".to_string())
    } else {
        "black".to_string()
    }
}

fn friend_word(locale: &str) -> String {
    if locale == "ru_ru" || locale == "uk_ua" {
        "друг".to_string()
    } else {
        "friend".to_string()
    }
}

use horizon_core_api::attachments::AttachmentType;
use std::sync::OnceLock;
