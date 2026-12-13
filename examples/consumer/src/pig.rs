use horizon_core_api::bedrock::{self, molang::MolangContext};
use horizon_core_api::geckolib::{
    AnimatableInstanceCache, AnimatableManager, AnimationController, GeoEntity, GeoEntityRenderer, RawAnimation,
};
use mod_api::{BlockEntityDrawContext, EntityRenderState, EntityRenderer};
use std::io::Write;
use std::sync::OnceLock;

const GEO: &str = include_str!("../assets/hca_consumer/geo/hca_pig.geo.json");
const ANIMATION: &str = include_str!("../assets/hca_consumer/animations/hca_pig.animation.json");
const SPRITE: &str = "entity/pig/pig_temperate";
const TRACE: &str = "/tmp/hca-geckolib-state";
const SWITCH_TICKS: f32 = 160.0;

fn assets() -> Result<&'static GeoEntityRenderer, String> {
    static ASSETS: OnceLock<Result<GeoEntityRenderer, String>> = OnceLock::new();
    ASSETS.get_or_init(|| {
        let geometry = bedrock::geo::parse_geo(GEO).map_err(|e| e.to_string())?;
        let geometry = geometry.first().ok_or("pig geometry is empty")?;
        let mut file = bedrock::animation::parse(ANIMATION).map_err(|e| e.to_string())?;
        if !file.animations.iter().any(|(name, _)| name == "nod") { return Err("missing nod".into()); }
        // Keep the legs moving on entity time even after switching the head to nod.
        let (_, spin) = file.animations.iter_mut().find(|(name, _)| name == "spin").ok_or("missing spin")?;
        let mut legs = spin.clone();
        legs.bones.retain(|(name, _)| name != "head");
        spin.bones.retain(|(name, _)| name == "head");
        let renderer = GeoEntityRenderer::new(geometry, file, SPRITE).map_err(|e| format!("pig bake: {e:?}"))?;
        Ok(renderer.with_base_animation(legs))
    }).as_ref().map_err(Clone::clone)
}

struct PigMolang(f32);
impl MolangContext for PigMolang {
    fn query(&self, name: &str) -> f64 { if name == "query.anim_time" { f64::from(self.0) } else { 0.0 } }
    fn variable(&self, _name: &str) -> f64 { 0.0 }
    fn set_variable(&mut self, _name: &str, _value: f64) {}
    fn random(&mut self) -> f64 { 0.0 }
}

pub struct PigRenderer;
impl GeoEntity for PigRenderer {
    fn get_animatable_instance_cache(&self) -> &AnimatableInstanceCache {
        static CACHE: OnceLock<AnimatableInstanceCache> = OnceLock::new();
        CACHE.get_or_init(Default::default)
    }
    fn register_controllers(&self, manager: &mut AnimatableManager) {
        let mut previous = None;
        manager.add(AnimationController::new("head", 0, move |state| {
            let clip = if state.age < SWITCH_TICKS { "spin" } else { "nod" };
            if previous.replace(clip) != Some(clip) {
                // Only append to the opt-in marker created by geckolib-test.sh.
                if let Ok(mut trace) = std::fs::OpenOptions::new().append(true).open(TRACE) {
                    let _ = writeln!(trace, "id={} clip={clip}", state.entity_id);
                }
            }
            state.set_and_continue(RawAnimation::begin().then_loop(clip))
        }));
    }
}
impl EntityRenderer for PigRenderer {
    fn submit(&self, entity: &EntityRenderState, draw: &mut dyn BlockEntityDrawContext) -> Result<(), String> {
        assets()?.submit(self, entity, draw, &mut PigMolang(entity.age / 20.))
    }
}
