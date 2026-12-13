//! The game-free core of Horizon Core API: plain Rust, no `mod_api`, tested with `cargo test`
//! (`pure-tests/`). The `fabric` and `forge` layers are thin names over it.

pub mod bedrock;
pub mod bus;
pub mod event;
pub mod support;
pub mod catalog;
pub mod entity_menu;
pub mod entity_type;
pub mod item_properties;
pub mod recipe_type;
pub mod trinkets;
