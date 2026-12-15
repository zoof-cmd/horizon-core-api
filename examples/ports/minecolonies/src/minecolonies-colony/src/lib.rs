//! MineColonies' colony core without a game platform: citizens, and later buildings, jobs,
//! requests and work orders. The platform supplies the world through traits.

mod buildings_json;
pub mod buildings;
pub mod chronicle;
pub mod citizen;
pub mod colony;
pub mod jobs;
pub mod permissions;
pub mod population;
pub mod raids;
pub mod requests;
pub mod resources;
pub mod storage;
pub mod state_machine;
pub mod worker_ai;
pub mod workorders;
