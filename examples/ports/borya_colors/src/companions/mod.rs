//! Companions are connected incrementally while their SDK ports are checked.
pub mod action;
pub mod companion;
pub mod dialogue;
mod dialogue_assets;
pub mod manager;
pub mod social_engine;
pub mod social_task;
pub mod buddy_commands;
pub mod buddy_packets;
pub mod names;
mod normalization;
pub mod store;
// TODO(port): reconnect manager, social logic and networking.
