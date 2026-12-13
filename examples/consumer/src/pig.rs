use horizon_core_api::bedrock::{self, animation::Animation, molang::MolangContext};
use mod_api::{BlockEntityDrawContext, EntityRenderState, EntityRenderer, ModelPart};
use std::sync::OnceLock;

const GEO: &str = include_str!("../assets/hca_consumer/geo/hca_pig.geo.json");
const ANIMATION: &str = include_str!("../assets/hca_consumer/animations/hca_pig.animation.json");
// Vanilla sprites are named without the namespace; 26.x splits the pig texture by variant.
const SPRITE: &str = "entity/pig/pig_temperate";

struct PigAssets {
    model: ModelPart,
    animation: Animation,
}

fn assets() -> Result<&'static PigAssets, String> {
    static ASSETS: OnceLock<Result<PigAssets, String>> = OnceLock::new();
    ASSETS.get_or_init(|| {
        let geometry = bedrock::geo::parse_geo(GEO).map_err(|e| e.to_string())?;
        let geometry = geometry.first().ok_or("pig geometry is empty")?;
        let model = bedrock::bake_model(geometry).map_err(|e| format!("pig bake: {e:?}"))?;
        let animations = bedrock::animation::parse(ANIMATION).map_err(|e| e.to_string())?;
        let animation = animations.animations.into_iter()
            .find(|(name, _)| name == "spin")
            .map(|(_, animation)| animation)
            .ok_or("pig spin animation is missing")?;
        Ok(PigAssets { model, animation })
    }).as_ref().map_err(Clone::clone)
}

struct PigMolang(f32);
impl MolangContext for PigMolang {
    fn query(&self, name: &str) -> f64 {
        if name == "query.anim_time" { f64::from(self.0) } else { 0.0 }
    }
    fn variable(&self, _name: &str) -> f64 { 0.0 }
    fn set_variable(&mut self, _name: &str, _value: f64) {}
    fn random(&mut self) -> f64 { 0.0 }
}

pub struct PigRenderer;
impl EntityRenderer for PigRenderer {
    fn submit(&self, entity: &EntityRenderState, draw: &mut dyn BlockEntityDrawContext) -> Result<(), String> {
        let assets = assets()?;
        let mut model = assets.model.clone();

        let elapsed = entity.age / 20.0;
        if let Some(t) = bedrock::animation::play_time(assets.animation.loop_mode.clone(), assets.animation.animation_length, elapsed) {
            bedrock::apply_animation(&mut model, &assets.animation, t, &mut PigMolang(elapsed));
        }
        let (yaw, scale) = entity.living.map_or((entity.yaw, 1.0), |living| (living.body_rot, living.scale * living.age_scale));
        draw.rotate_about([0.0, 1.0, 0.0], 180.0 - yaw, [0.0; 3]);
        // LivingEntityRenderer: turn to the body, mirror X and Y, lift the 24-texel root to the feet.
        draw.scale([-scale, -scale, scale]);
        draw.translate([0.0, -1.501, 0.0]);
        let drew = draw.model_part(&model, SPRITE, 0xFFFFFF);
        if !drew {
            return Err(format!("pig sprite not found: {SPRITE}"));
        }
        Ok(())
    }
}
