//! A content-defined cat with its own type, attributes, goal and renderer.
use horizon_core_api::{entity_types::EntityTypeBuilder, mob_ai::{EntityPart, Goal, GoalContext, GoalFlags, GoalRegistrar}};
use mod_api::{BlockEntityDrawContext, CubeFace, EntityRenderState, EntityRenderer, Registrar};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
static SLEEP_SEEN: AtomicBool = AtomicBool::new(false);
static REPORTED: AtomicBool = AtomicBool::new(false);
static GOAL_STAGES: AtomicU64 = AtomicU64::new(0);
static GOAL_REPORTED: AtomicU64 = AtomicU64::new(0);
static RENDER_STAGES: AtomicU64 = AtomicU64::new(0);
static RENDER_REPORTED: AtomicU64 = AtomicU64::new(0);

pub fn register(r: &mut dyn Registrar) {
    EntityTypeBuilder::template("hca_consumer:probe_cat", "minecraft:cat")
        .attribute("minecraft:max_health", 30.0).shadow_radius(0.3)
        .register_attributes(r).expect("cat attributes");
    r.entity_part("hca_consumer:probe_cat", CatGoals);
    GOAL_STAGES.fetch_or(1, Relaxed);
}
pub fn report_goal(host: &mut dyn mod_api::ServerHost) {
    let stages = GOAL_STAGES.load(Relaxed);
    if stages != GOAL_REPORTED.swap(stages, Relaxed) {
        let _ = host.messages().broadcast(mod_api::Text::literal(format!(
            "hca_goal: part={} attached={} can_use={} started={} path_ok={} path_failed={}",
            stages & 1 != 0, stages & 2 != 0, stages & 4 != 0,
            stages & 8 != 0, stages & 16 != 0, stages & 32 != 0,
        )));
    }
}
pub fn listen() {
    horizon_core_api::entity_events::ENTITY_LOAD.register(|host, _, id, kind| {
        if kind == "hca_consumer:probe_cat" {
            if let Some(entity) = host.entity(id) {
                let result = horizon_core_api::sleep_visual::set_sleeping_visual(host, entity, true);
                let summary = match result {
                    Ok(results) => format!("{:?}", results.into_iter().map(|(p, r)| (p.uuid(), r)).collect::<Vec<_>>()),
                    Err(error) => format!("error={error:?}"),
                };
                let _ = host.messages().broadcast(mod_api::Text::literal(format!("hca_sleep_diag: load entity={id} watches={summary}")));
            } else {
                let _ = host.messages().broadcast(mod_api::Text::literal(format!("hca_sleep_diag: load entity={id} unresolved")));
            }
        }
    });
}
pub fn client_tick(host: &mut dyn mod_api::ClientHost) {
    let stages = RENDER_STAGES.load(Relaxed);
    if stages != RENDER_REPORTED.swap(stages, Relaxed) {
        let _ = host.chat_line(mod_api::Text::literal(format!(
            "hca_sleep_diag: renderer seen={} standing={} sleeping={} other_or_missing={}",
            stages & 1 != 0, stages & 2 != 0, stages & 4 != 0, stages & 8 != 0,
        )));
    }
    if SLEEP_SEEN.load(Relaxed) && !REPORTED.swap(true, Relaxed) {
        let _ = host.chat_line(mod_api::Text::literal("hca_sleep: client pose=sleeping"));
    }
}

struct CatGoals;
#[mod_api::horizon_part]
impl EntityPart for CatGoals {
    fn register_goals(&self, goals: &mut GoalRegistrar<'_>) {
        GOAL_STAGES.fetch_or(2, Relaxed);
        goals.add_goal(0, WalkToProbe { retry_in: 0, moving: false });
    }
}
struct WalkToProbe { retry_in: u8, moving: bool }
impl WalkToProbe {
    fn try_path(&mut self, cx: &mut GoalContext<'_>) {
        self.moving = cx.move_to([175.5, 150.0, 165.5], 1.0);
        GOAL_STAGES.fetch_or(if self.moving { 16 } else { 32 }, Relaxed);
        self.retry_in = 10;
    }
}
impl Goal for WalkToProbe {
    fn name(&self) -> &'static str { "hca_probe_walk" }
    fn flags(&self) -> GoalFlags { GoalFlags::MOVE }
    fn can_use(&mut self, _: &mut GoalContext<'_>) -> bool {
        GOAL_STAGES.fetch_or(4, Relaxed);
        true
    }
    fn start(&mut self, cx: &mut GoalContext<'_>) {
        GOAL_STAGES.fetch_or(8, Relaxed);
        self.try_path(cx);
    }
    fn requires_update_every_tick(&self) -> bool { true }
    fn tick(&mut self, cx: &mut GoalContext<'_>) {
        if !self.moving {
            self.retry_in = self.retry_in.saturating_sub(1);
            if self.retry_in == 0 { self.try_path(cx); }
        }
    }
}

pub struct CatRenderer;
impl EntityRenderer for CatRenderer {
    fn submit(&self, entity: &EntityRenderState, draw: &mut dyn BlockEntityDrawContext) -> Result<(), String> {
        let pose = entity.living.as_ref().map(|living| living.pose);
        RENDER_STAGES.fetch_or(1 | match pose {
            Some(mod_api::Pose::Standing) => 2,
            Some(mod_api::Pose::Sleeping) => 4,
            _ => 8,
        }, Relaxed);
        if entity.living.as_ref().is_some_and(|living| living.pose == mod_api::Pose::Sleeping) {
            SLEEP_SEEN.store(true, Relaxed);
        }
        let face = Some(CubeFace::new("block/stone"));
        draw.cube([-4.0, 0.0, -4.0], [4.0, 8.0, 4.0], [face; 6], 0xffffff);
        Ok(())
    }
}
