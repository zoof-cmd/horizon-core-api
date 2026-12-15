//! Placing Structurize blueprints into a world, as Structurize and MineColonies builders do.
//!
//! - [`rules`]: block/item/entity knowledge the platform provides ([`BlockRules`]).
//! - [`world`]: the world interface ([`World`]) and an in-memory world.
//! - [`handlers`]: per-block placement handlers (`PlacementHandlers`).
//! - [`placer`]: blueprint iteration and the placement step (`StructurePlacer`).
//! - [`colony`]: MineColonies build stages and the worker builder.

pub mod colony;
pub mod block_item;
mod entity_requirements;
pub mod handlers;
pub mod placer;
pub mod rules;
pub mod world;

pub use colony::{
    BuildJob, MaterialRequest, RequestStage, Stage, StageBuilder, StepOutcome, WorkerBuilder,
};
pub use handlers::{Action, Handler};
pub use placer::{Builder, CreativeBuilder, Operation, ResultKind, Structure, StructurePlacer};
pub use rules::{BlockRules, HeuristicRules, ItemStack};
pub use world::{MemoryWorld, World};
