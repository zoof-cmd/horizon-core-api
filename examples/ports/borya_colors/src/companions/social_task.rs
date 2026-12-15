//! SocialTask — task "играет с друзьями" for mcfriend's task system.
use crate::companions::{CompanionManager, SocialEngine};
use mod_api::{EntityRef, ServerHost};

/// Task implementation for social games.
/// In the mcfriend port, this would be registered in the task system.
/// For now, it's a standalone struct that the SocialEngine uses.
pub struct SocialTask;

impl SocialTask {
    pub fn name() -> &'static str {
        "играет с друзьями"
    }

    pub fn rank() -> i32 {
        12
    }

    pub fn claims(entity: EntityRef) -> bool {
        SocialEngine::active(entity)
    }

    pub fn begin(entity: EntityRef) {
        entity.stop(entity.host());
    }

    pub fn tick(entity: EntityRef) {
        SocialEngine::step(entity);
    }

    pub fn end(entity: EntityRef) {
        entity.stop(entity.host());
        SocialEngine::cancel(entity);
    }

    pub fn done(entity: EntityRef) -> bool {
        !SocialEngine::active(entity)
    }
}
