//! A content-defined cat with its own type, attributes, goal and renderer.
use horizon_core_api::{entity_types::EntityTypeBuilder, mob_ai::{EntityPart, Goal, GoalContext, GoalFlags, GoalRegistrar}};
use mod_api::{BlockEntityDrawContext, CubeFace, EntityRenderState, EntityRenderer, Registrar};

pub fn register(r: &mut dyn Registrar) {
    EntityTypeBuilder::template("hca_consumer:probe_cat", "minecraft:cat")
        .attribute("minecraft:max_health", 30.0).shadow_radius(0.3)
        .register_attributes(r).expect("cat attributes");
    r.entity_part("hca_consumer:probe_cat", CatGoals);
}

struct CatGoals;
#[mod_api::horizon_part]
impl EntityPart for CatGoals {
    fn register_goals(&self, goals: &mut GoalRegistrar<'_>) { goals.add_goal(0, WalkToProbe); }
}
struct WalkToProbe;
impl Goal for WalkToProbe {
    fn name(&self) -> &'static str { "hca_probe_walk" }
    fn flags(&self) -> GoalFlags { GoalFlags::MOVE }
    fn can_use(&mut self, _: &mut GoalContext<'_>) -> bool { true }
    fn start(&mut self, cx: &mut GoalContext<'_>) { cx.move_to([172.5, 150.0, 165.5], 1.0); }
}

pub struct CatRenderer;
impl EntityRenderer for CatRenderer {
    fn submit(&self, _: &EntityRenderState, draw: &mut dyn BlockEntityDrawContext) -> Result<(), String> {
        let face = Some(CubeFace::new("block/stone"));
        draw.cube([-4.0, 0.0, -4.0], [4.0, 8.0, 4.0], [face; 6], 0xffffff);
        Ok(())
    }
}
