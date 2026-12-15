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

use crate::companions::manager::CompanionManager;
use crate::companions::store::CompanionStore;
use mod_api::{Hooks, Registrar, RegistrationContext, ServerHost};

/// Register all companion systems.
pub fn register(registrar: &mut dyn Registrar) {
    // Register the persistent store (SavedData equivalent)
    CompanionStore::register(registrar);

    // Register commands
    buddy_commands::register(registrar);

    // Register packets
    buddy_packets::register(registrar);

    // Register server tick for social engine and companion management
    registrar.hook_tick(CompanionManager::server_tick);

    tracing::info!("borya_colors: companions registered");
}