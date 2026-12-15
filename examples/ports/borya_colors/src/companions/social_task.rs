//! Social task adapter; the base mod's task registry is not yet public.
use super::social_engine;
use mod_api::{EntityRef, ServerHost};

pub struct SocialTask;

impl SocialTask {
    pub fn name() -> &'static str {
        "играет с друзьями"
    }
    pub fn rank() -> i32 {
        12
    }
    pub fn claims(host: &mut dyn ServerHost, entity: EntityRef) -> bool {
        social_engine::active(host, entity)
    }
    pub fn begin(host: &mut dyn ServerHost, entity: EntityRef) {
        if let Some(mob) = host.mob(entity) {
            let _ = mob.stop(host);
        }
    }
    // TODO(port mcfriend): install this task in the base task registry. Until
    // then, social_engine::tick advances each session once per server tick.
    pub fn end(host: &mut dyn ServerHost, entity: EntityRef, tick: i64) {
        if let Some(mob) = host.mob(entity) {
            let _ = mob.stop(host);
        }
        social_engine::cancel(host, entity, tick);
    }
    pub fn done(host: &mut dyn ServerHost, entity: EntityRef) -> bool {
        !social_engine::active(host, entity)
    }
}
