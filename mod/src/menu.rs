//! Content menu ids come from `data/<namespace>/horizon/menu/<path>.json`.
use mod_api::{BlockEntityError, ClientHost, MenuKey, MenuReplace, OpenMenuError, PlayerRef, ServerHost, Text};
use std::cell::RefCell;
use crate::pure::entity_menu::MAX_EXTRA_LEN;
pub use crate::pure::menu::*;
use crate::pure::event::Event;
use mod_api::{BlockEntityRef, BlockEntityDataError, HostTransaction, ItemPlace, ItemResource, ItemStack, MenuRef};
use std::sync::Arc;
use mod_api::{BlockEntityPart, MenuPart, MenuScreenEvent, Registrar, Screen, ScreenEvent};

pub struct MenuScreens;
pub type HandledScreens = MenuScreens;

struct BlockReach(f64);

#[mod_api::horizon_part]
impl MenuPart for BlockReach {
    fn menu_still_valid(&self, _: &dyn mod_api::LoopContext, event: &mut mod_api::MenuStillValidEvent<'_>) {
        event.valid = still_valid(event.valid, event.eye, event.pos, self.0);
    }
}

/// Limit a block menu's reach at every server validity check, including before clicks.
pub fn register_block_reach(r: &mut dyn Registrar, menu: &str, distance: f64) {
    assert!(distance.is_finite() && distance >= 0.0, "invalid menu distance");
    r.menu_part(menu, BlockReach(distance));
}

/// Accept either a simple layout or a factory that can decline an opening.
pub trait MenuLayout<Output>: Send + Sync + 'static {
    fn create(&self, host: &dyn ClientHost, event: &mut MenuScreenEvent<'_>) -> Option<Screen>;
}
impl<F: Fn(&dyn ClientHost) -> Screen + Send + Sync + 'static> MenuLayout<Screen> for F {
    fn create(&self, host: &dyn ClientHost, _: &mut MenuScreenEvent<'_>) -> Option<Screen> {
        Some(self(host))
    }
}
impl<F> MenuLayout<Option<Screen>> for F
where F: Fn(&dyn ClientHost, &mut MenuScreenEvent<'_>) -> Option<Screen> + Send + Sync + 'static {
    fn create(&self, host: &dyn ClientHost, event: &mut MenuScreenEvent<'_>) -> Option<Screen> {
        self(host, event)
    }
}

struct BlockLayout(fn(&dyn mod_api::Host) -> Screen);

#[mod_api::horizon_part]
impl mod_api::BlockPart for BlockLayout {}

#[mod_api::horizon_part]
impl BlockEntityPart for BlockLayout {
    fn screen(&self, host: &dyn mod_api::Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some((self.0)(host))
    }
}

impl MenuScreens {
    /// Standalone menus must place all slots declared in the content JSON.
    pub fn register<Output>(r: &mut dyn Registrar, menu: &str, layout: impl MenuLayout<Output>) {
        crate::menu_screens::register(r, menu, move |host, event| layout.create(host, event));
    }
    /// A machine layout is queried on both sides: hidden slots affect server routing.
    pub fn register_block(r: &mut dyn Registrar, kind: &mod_api::BlockEntityTypeKey,
        layout: fn(&dyn mod_api::Host) -> Screen) -> Result<(), mod_api::BlockEntityPartError> {
        r.block_entity_part(kind, BlockLayout(layout))
    }
}

pub type Click = dyn Fn(&mut dyn ServerHost, &mod_api::MenuClickedEvent) + Send + Sync;
pub type Close = dyn Fn(&mut dyn ServerHost, &mod_api::MenuClosedEvent) + Send + Sync;
pub static CLICKED: Event<Click> = Event::new();
pub static CLOSED: Event<Close> = Event::new();
impl Event<Click> {
    pub fn register(&self, callback: impl Fn(&mut dyn ServerHost, &mod_api::MenuClickedEvent) + Send + Sync + 'static) {
        self.register_arc(Arc::new(callback));
    }
}
impl Event<Close> {
    pub fn register(&self, callback: impl Fn(&mut dyn ServerHost, &mod_api::MenuClosedEvent) + Send + Sync + 'static) {
        self.register_arc(Arc::new(callback));
    }
}

impl ContainerData {
    pub fn read(host: &dyn mod_api::Host, entity: BlockEntityRef) -> Option<Self> {
        entity.data_slots(host).map(Self)
    }
    /// Size once on creation/load; further changes can use `DataSlot::write`.
    pub fn publish(&self, host: &mut dyn ServerHost, entity: BlockEntityRef) -> Result<bool, BlockEntityDataError> {
        entity.set_data_slots(host, self.0.clone())
    }
}

impl DataSlot {
    pub fn write(self, host: &mut dyn ServerHost, entity: BlockEntityRef, value: i32) -> Result<bool, BlockEntityError> {
        let Ok(index) = u32::try_from(self.0) else { return Ok(false) };
        entity.set_data_slot(host, index, value)
    }
}

/// Run one chest-style shift-click on a live menu. The SDK supplies effective
/// per-slot caps and pickup checks. A stale or partial transfer rolls back.
pub fn quick_move_stack(host: &mut dyn ServerHost, menu: MenuRef, container_slots: usize, source: usize) -> Option<ItemStack> {
    let original = menu.slot(host, source)??;
    if !menu.slot_gives(host, source)? { return None; }
    let mut layout = AbstractContainerMenu::new(container_slots);
    for index in 0..menu.slot_count(host)? {
        let mut slot = Slot::new(menu.slot_holds(host, index, &original)?);
        // slot_holds already accounts for item and component limits.
        slot.stack = menu.slot(host, index)?.map(|s| Stack::new(ItemResource::of(&s), s.count(), u32::MAX));
        layout.add_slot(slot);
    }
    let counts: Vec<_> = layout.slots.iter().map(|s| s.stack.as_ref().map_or(0, |v| v.count)).collect();
    let moved = layout.quick_move_stack(source)?;
    let left = layout.slots[source].stack.as_ref().map_or(0, |s| s.count);
    host.transaction(|host, tx| {
        let from = ItemPlace::MenuSlot { menu, slot: source };
        let amount = moved.count - left;
        if from.extract(host, tx, &moved.resource, amount) != amount { return Err(()); }
        for (slot, target) in layout.slots.iter().enumerate() {
            let Some(stack) = &target.stack else { continue };
            let delta = stack.count.saturating_sub(counts[slot]);
            if delta == 0 { continue; }
            let to = ItemPlace::MenuSlot { menu, slot };
            if to.insert(host, tx, &moved.resource, delta) != delta { return Err(()); }
        }
        Ok(original)
    }).ok()
}

/// A menu id paired with the client decoder for the provider's opening bytes.
pub struct ExtendedScreenHandlerType<T> {
    pub id: &'static str,
    pub decode: fn(&[u8]) -> Option<T>,
}

impl<T> ExtendedScreenHandlerType<T> {
    pub const fn create(id: &'static str, decode: fn(&[u8]) -> Option<T>) -> Self {
        Self { id, decode }
    }
    pub fn key(&self, host: &dyn ServerHost) -> Option<MenuKey> {
        host.menu_keys().into_iter().find(|key| key.id(host) == self.id)
    }
    pub fn opening_data(&self, host: &dyn ClientHost) -> Option<T> {
        let menu = host.screen_menu()?;
        if menu.kind(host)?? != self.id { return None; }
        (self.decode)(&host.screen_extra_data()?)
    }
}
pub type IMenuTypeExtension<T> = ExtendedScreenHandlerType<T>;

pub trait MenuProvider {
    fn create_menu(&self, player: PlayerRef) -> SimpleMenuProvider;
}

#[derive(Clone)]
pub struct SimpleMenuProvider {
    pub menu: MenuKey,
    pub title: Text,
    /// A screen hint; use `open_block_menu` to bind storage to an actual machine.
    pub pos: Option<[i32; 3]>,
    pub replace: MenuReplace,
}
impl SimpleMenuProvider {
    pub fn new(menu: MenuKey, title: Text) -> Self {
        Self { menu, title, pos: None, replace: MenuReplace::CloseFirst }
    }
}
impl MenuProvider for SimpleMenuProvider {
    fn create_menu(&self, _: PlayerRef) -> Self { self.clone() }
}

pub fn open_menu(host: &mut dyn ServerHost, player: PlayerRef, provider: &dyn MenuProvider,
    writer: impl FnOnce(&mut Vec<u8>)) -> Result<Option<i32>, OpenMenuError> {
    let options = provider.create_menu(player);
    let mut bytes = Vec::new();
    writer(&mut bytes);
    if bytes.len() > MAX_EXTRA_LEN { return Err(OpenMenuError::TooLarge); }
    player.open_mod_menu(host, options.menu, options.title, bytes, options.pos, options.replace)
}

#[derive(Debug)]
pub enum BlockOpenError { TooLarge, Unavailable, Entity(BlockEntityError) }

struct Pending { player: u128, pos: [i32; 3], bytes: Option<Vec<u8>> }
thread_local! {
    static OPENING: RefCell<Vec<Pending>> = const { RefCell::new(Vec::new()) };
}

/// Use the block's own provider (including its title, storage and validity checks).
/// `menu_extra_data` is synchronous; nested opens get independent writer scopes.
pub fn open_block_menu(host: &mut dyn ServerHost, player: PlayerRef, pos: [i32; 3],
    writer: impl FnOnce(&mut Vec<u8>)) -> Result<bool, BlockOpenError> {
    let level = player.level(host).ok_or(BlockOpenError::Unavailable)?;
    let entity = host.block_entity(level, pos).ok_or(BlockOpenError::Unavailable)?;
    let mut bytes = Vec::new();
    writer(&mut bytes);
    if bytes.len() > MAX_EXTRA_LEN { return Err(BlockOpenError::TooLarge); }
    struct Scope;
    impl Drop for Scope {
        fn drop(&mut self) { OPENING.with_borrow_mut(|stack| { stack.pop(); }); }
    }
    OPENING.with_borrow_mut(|stack| stack.push(Pending { player: player.uuid(), pos, bytes: Some(bytes) }));
    let _scope = Scope;
    player.open_menu(host, entity).map_err(BlockOpenError::Entity)
}

pub(crate) fn extra(player: u128, pos: [i32; 3]) -> Option<Vec<u8>> {
    OPENING.with_borrow_mut(|stack| {
        let pending = stack.last_mut()?;
        if pending.player == player && pending.pos == pos { pending.bytes.take() } else { None }
    })
}
