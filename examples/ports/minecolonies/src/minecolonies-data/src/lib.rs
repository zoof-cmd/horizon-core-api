//! Simple MineColonies datapack data that other systems look up.
//!
//! - [`names`]: citizen name styles (`citizennames/*.json`) and name generation.
//! - [`rand`]: the random source these modules use.
//! - [`datapack`]: reading `data/<namespace>/<folder>/**.json`.

pub mod blueprint_paths;
pub mod colony;
pub mod datapack;
pub mod names;
pub mod rand;
pub mod recipes;
pub mod tags;
pub mod visitors;
