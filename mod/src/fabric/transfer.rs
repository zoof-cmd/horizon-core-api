//! Sided block inventories backed by the game's capability resolver and journal.
use mod_api::{Capability, Direction, ITEMS, LevelRef, Overanswered, ResourceHandler,
    ServerHost, TransactionSeal, move_resources};
pub use mod_api::ItemResource as ItemVariant;
pub type Storage<R> = Capability<dyn ResourceHandler<R>>;

pub struct ItemStorage;
pub struct Sided;
impl ItemStorage { pub const SIDED: Sided = Sided; }
impl Sided {
    pub fn find(&self, host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3],
        side: Option<Direction>) -> Option<Storage<ItemVariant>> {
        level.capability(host, &ITEMS, pos, side)
    }
}
pub struct InventoryStorage;
impl InventoryStorage {
    /// A block container is addressed by its level and position.
    pub fn of(host: &mut dyn ServerHost, container: (LevelRef, [i32; 3]), side: Option<Direction>)
        -> Option<Storage<ItemVariant>> {
        ItemStorage::SIDED.find(host, container.0, container.1, side)
    }
}

#[must_use = "dropping an uncommitted transaction rolls it back"]
pub struct Transaction<'a> {
    host: &'a mut dyn ServerHost,
    seal: TransactionSeal,
    commit: bool,
}
impl<'a> Transaction<'a> {
    pub fn open_outer(host: &'a mut dyn ServerHost) -> Self {
        let seal = host.transaction_open();
        Self { host, seal, commit: false }
    }
    pub fn commit(mut self) { self.commit = true; }
    pub fn parts(&mut self) -> (&mut dyn ServerHost, &mod_api::Transaction) {
        (self.host, self.seal.transaction())
    }
}
impl Drop for Transaction<'_> {
    fn drop(&mut self) { self.host.transaction_close(&self.seal, self.commit); }
}

pub struct StorageUtil;
impl StorageUtil {
    /// Use `?` on errors to drop the transaction without committing.
    pub fn r#move<R: 'static>(from: &Storage<R>, to: &Storage<R>, filter: impl Fn(&R) -> bool,
        max: u32, tx: &mut Transaction<'_>) -> Result<u32, Overanswered> {
        let (host, token) = tx.parts();
        move_resources(host, from, to, filter, max, token)
    }
}
