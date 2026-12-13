//! Unsigned SDK energy units; limits apply per call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnergyStorage {
    capacity: u32,
    max_receive: u32,
    max_extract: u32,
    stored: u32,
}
impl EnergyStorage {
    pub const fn new(capacity: u32, max_receive: u32, max_extract: u32) -> Self {
        Self { capacity, max_receive, max_extract, stored: 0 }
    }
    pub fn get_energy_stored(&self) -> u32 { self.stored }
    pub fn get_max_energy_stored(&self) -> u32 { self.capacity }
    pub fn can_receive(&self) -> bool { self.max_receive != 0 }
    pub fn can_extract(&self) -> bool { self.max_extract != 0 }
    pub fn restore(&mut self, value: i64) {
        self.stored = value.clamp(0, i64::from(self.capacity)) as u32;
    }
    pub fn receive_energy(&mut self, amount: u32, simulate: bool) -> u32 {
        let accepted = amount.min(self.max_receive).min(self.capacity - self.stored);
        if !simulate { self.stored += accepted; }
        accepted
    }
    pub fn extract_energy(&mut self, amount: u32, simulate: bool) -> u32 {
        let taken = amount.min(self.max_extract).min(self.stored);
        if !simulate { self.stored -= taken; }
        taken
    }
}
