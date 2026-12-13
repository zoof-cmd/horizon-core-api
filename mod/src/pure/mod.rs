//! The game-free core of Horizon Core API: plain Rust, no `mod_api`, tested with `cargo test`
//! (`pure-tests/`). The `fabric` and `forge` layers are thin names over it.

pub mod bedrock;
pub mod block_transform;
pub mod deferred_register;
pub mod registry;
pub mod bus;
pub mod setup;
pub mod cca;
pub mod saved;
pub mod event;
pub mod fuel;
pub mod support;
pub mod catalog;
pub mod config;
pub mod auto_config;
pub mod fluids;
pub mod entity_menu;
pub mod menu;
pub mod inventory;
pub mod entity_type;
pub mod item_properties;
pub mod recipe_type;
pub mod trinkets;
pub mod command;
pub mod geckolib;
pub mod world;
pub mod sound;
pub mod blocks;
pub mod bytebuf;
pub mod stream_codec;
pub mod payload;
pub mod gui;
pub mod chat_formatting;
pub mod slider;
pub mod goal;
