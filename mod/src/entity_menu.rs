//! Menus bound to an entity rather than a block.
//!
//! The engine does not enforce `stillValid` for these menus; this module checks
//! validity once per server tick and closes menus whose entity is no longer usable.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use mod_api::{ClientHost, EntityRef, MenuKey, MenuReplace, OpenMenuError, PlayerRef, ServerHost, Text};

use crate::pure::entity_menu;

/// Options used when opening an entity-bound menu.
pub struct EntityMenuOptions {
    pub max_distance: f64,
    pub replace: MenuReplace,
}

impl Default for EntityMenuOptions {
    fn default() -> Self {
        Self { max_distance: 8.0, replace: MenuReplace::CloseFirst }
    }
}

/// A server-side association between a player window and its entity.
#[derive(Clone, Debug)]
pub struct EntityMenuBinding {
    pub player: u128,
    pub window: i32,
    pub entity: EntityRef,
    pub max_distance: f64,
    generation: u64,
}

type Bindings = HashMap<(u128, i32), EntityMenuBinding>;
type Rule = dyn Fn(&mut dyn ServerHost, &EntityMenuBinding) -> bool + Send + Sync;
static BINDINGS: OnceLock<Mutex<Bindings>> = OnceLock::new();
static HAS_BINDINGS: AtomicBool = AtomicBool::new(false);
static NEXT_GENERATION: AtomicU64 = AtomicU64::new(1);
static RULE: OnceLock<Mutex<Option<Arc<Rule>>>> = OnceLock::new();

fn bindings() -> &'static Mutex<Bindings> {
    BINDINGS.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Replace the optional additional validity rule. The rule runs without holding the table lock.
pub fn set_still_valid(rule: impl Fn(&mut dyn ServerHost, &EntityMenuBinding) -> bool + Send + Sync + 'static) {
    *RULE.get_or_init(|| Mutex::new(None)).lock().unwrap_or_else(|e| e.into_inner()) = Some(Arc::new(rule));
}

/// Open a mod menu and bind its window to `entity` on success.
pub fn open(host: &mut dyn ServerHost, player: PlayerRef, entity: EntityRef, menu: MenuKey, title: Text, extra: &[u8], options: EntityMenuOptions) -> Result<Option<i32>, OpenMenuError> {
    let data = entity_menu::encode(entity.id(), extra).map_err(|_| OpenMenuError::TooLarge)?;
    let window = player.open_mod_menu(host, menu, title, data, None, options.replace)?;
    if let Some(window) = window {
        let mut table = bindings().lock().unwrap_or_else(|e| e.into_inner());
        table.retain(|(uuid, _), _| *uuid != player.uuid());
        table.insert((player.uuid(), window), EntityMenuBinding { player: player.uuid(), window, entity, max_distance: options.max_distance, generation: NEXT_GENERATION.fetch_add(1, Ordering::Relaxed) });
        HAS_BINDINGS.store(true, Ordering::Release);
    }
    Ok(window)
}

/// Look up the entity associated with a player's window.
pub fn entity_for(player: u128, window: i32) -> Option<EntityMenuBinding> {
    bindings().lock().unwrap_or_else(|e| e.into_inner()).get(&(player, window)).cloned()
}

/// Read the entity runtime ID from the current screen's extra data.
pub fn client_entity(host: &dyn ClientHost) -> Option<u32> {
    let data = host.screen_extra_data()?;
    entity_menu::decode(&data).map(|(id, _)| id)
}

/// Read the user portion of the current screen's extra data.
pub fn client_extra(host: &dyn ClientHost) -> Option<Vec<u8>> {
    let data = host.screen_extra_data()?;
    entity_menu::decode(&data).map(|(_, extra)| extra.to_vec())
}

pub(crate) fn closed(uuid: u128, window: i32) {
    if !HAS_BINDINGS.load(Ordering::Acquire) { return; }
    let mut table = bindings().lock().unwrap_or_else(|e| e.into_inner());
    table.remove(&(uuid, window));
    HAS_BINDINGS.store(!table.is_empty(), Ordering::Release);
}

fn valid(host: &mut dyn ServerHost, binding: &EntityMenuBinding) -> bool {
    let Some(player) = host.player(binding.player) else { return false; };
    if !host.entity_is_valid(binding.entity) { return false; }
    if let Some(living) = host.living(binding.entity) {
        if living.alive(host) != Some(true) { return false; }
    }
    let Some(level) = binding.entity.level(host) else { return false; };
    if player.level(host) != Some(level) { return false; }
    let Some(a) = binding.entity.position(host) else { return false; };
    let Some(b) = player.entity().position(host) else { return false; };
    if !entity_menu::within_distance(a, b, binding.max_distance) { return false; }
    let rule = RULE.get().and_then(|r| r.lock().unwrap_or_else(|e| e.into_inner()).clone());
    rule.is_none_or(|rule| rule(host, binding))
}

pub(crate) fn tick(host: &mut dyn ServerHost) {
    if !HAS_BINDINGS.load(Ordering::Acquire) { return; }
    let snapshot: Vec<_> = bindings().lock().unwrap_or_else(|e| e.into_inner()).values().cloned().collect();
    for binding in snapshot {
        if !valid(host, &binding) {
            // Remove first: close_menu can synchronously dispatch menu_closed.
            let removed = {
                let mut table = bindings().lock().unwrap_or_else(|e| e.into_inner());
                let key = (binding.player, binding.window);
                let same = table.get(&key).is_some_and(|current| current.generation == binding.generation);
                let removed = same && table.remove(&key).is_some();
                HAS_BINDINGS.store(!table.is_empty(), Ordering::Release);
                removed
            };
            if removed { host.close_menu(binding.player); }
        }
    }
}
