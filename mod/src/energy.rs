//! SDK-managed energy transactions and local block entity buffers.
use crate::fabric::Transaction;
use mod_api::{Capability, EnergyHandler, Overanswered, ServerHost, Tag};
pub use crate::pure::energy::EnergyStorage;

impl EnergyStorage {
    /// Persist only the balance; the block defines the capacity and rates.
    pub fn serialize_nbt(&self) -> Tag { Tag::Long(i64::from(self.get_energy_stored())) }
    pub fn deserialize_nbt(&mut self, tag: &Tag) -> bool {
        match tag {
            Tag::Long(n) => self.restore(*n),
            Tag::Int(n) => self.restore(i64::from(*n)),
            _ => return false,
        }
        true
    }
}

pub trait IEnergyStorage: EnergyHandler {
    fn get_energy_stored(&self, host: &mut dyn ServerHost) -> u32 { self.amount(host) }
    fn get_max_energy_stored(&self, host: &mut dyn ServerHost) -> u32 { self.capacity(host) }
    fn receive_energy(&self, host: &mut dyn ServerHost, amount: u32, simulate: bool) -> u32 {
        let mut tx = Transaction::open_outer(host);
        let (host, token) = tx.parts();
        let accepted = self.insert(host, token, amount);
        if accepted > amount { return 0; }
        if !simulate { tx.commit(); }
        accepted
    }
    fn extract_energy(&self, host: &mut dyn ServerHost, amount: u32, simulate: bool) -> u32 {
        let mut tx = Transaction::open_outer(host);
        let (host, token) = tx.parts();
        let taken = self.extract(host, token, amount);
        if taken > amount { return 0; }
        if !simulate { tx.commit(); }
        taken
    }
}
impl<T: EnergyHandler + ?Sized> IEnergyStorage for T {}

pub struct TransactionalEnergy(pub Capability<dyn EnergyHandler>);
impl TransactionalEnergy {
    pub fn insert(&self, amount: u32, tx: &mut Transaction<'_>) -> u32 {
        let (host, token) = tx.parts();
        self.0.insert(host, token, amount)
    }
    pub fn extract(&self, amount: u32, tx: &mut Transaction<'_>) -> u32 {
        let (host, token) = tx.parts();
        self.0.extract(host, token, amount)
    }
}
pub struct EnergyStorageUtil;
impl EnergyStorageUtil {
    pub fn r#move(from: &TransactionalEnergy, to: &TransactionalEnergy, max: u32,
        tx: &mut Transaction<'_>) -> Result<u32, Overanswered> {
        let (host, token) = tx.parts();
        mod_api::move_energy(host, &from.0, &to.0, max, token)
    }
}
