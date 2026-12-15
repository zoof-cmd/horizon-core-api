//! Packet registration re-export.
use crate::companions::buddy_packets;
use mod_api::{Registrar, Result};

pub fn register(registrar: &mut dyn Registrar) -> Result<()> {
    buddy_packets::register(registrar);
    Ok(())
}
