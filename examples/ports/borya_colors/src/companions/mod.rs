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

pub use action::Action;
pub use companion::CompanionExt as Companion;
pub use dialogue as Dialogue;
pub use manager as CompanionManager;
pub use names as Names;
pub use social_engine as SocialEngine;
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

    tracing::info!("borya_colors: companions registered");
}
