//! Packet registration re-export.
use crate::companions::buddy_packets;
use mod_api::Registrar;

pub fn register(registrar: &mut dyn Registrar) -> Result<(), String> {
    buddy_packets::register(registrar);
    Ok(())
}
