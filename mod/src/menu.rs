//! Content menu ids come from `data/<namespace>/horizon/menu/<path>.json`.
use mod_api::{BlockEntityError, ClientHost, MenuKey, MenuReplace, OpenMenuError, PlayerRef, ServerHost, Text};
use std::cell::RefCell;
use crate::pure::entity_menu::MAX_EXTRA_LEN;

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
