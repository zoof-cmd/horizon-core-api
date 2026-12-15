//! Companions module — persistent companion state, dialogue, social games, commands, and packets.
pub mod action;
pub mod buddy_commands;
pub mod buddy_packets;
pub mod companion;
pub mod dialogue;
pub mod manager;
pub mod names;
pub mod owner_context;
pub mod social_engine;
pub mod social_task;
pub mod store;

use crate::companions::manager;
use crate::companions::store::CompanionStore;
use mod_api::Registrar;

/// Register all companion systems.
pub fn register(registrar: &mut dyn Registrar) {
    // Register the persistent store (SavedData equivalent)
    CompanionStore::register(registrar);

    // Register manager hooks (lifecycle, entity load, player join, tick, etc.)
    manager::register(registrar);

    // Register commands
    buddy_commands::register(registrar);

    // Register packets
    buddy_packets::register(registrar);

    tracing::info!("borya_colors: companions registered");
}
