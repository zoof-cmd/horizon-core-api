use horizon_core_api::bedrock::{self, animation::{Animation, Channel, Expr, LoopMode}, molang::MolangContext};
use horizon_core_api::geckolib::AnimationController;
use mod_api::{AnimationChannel, AnimationHolder, AnimationTarget, BlockEntityDrawContext, EntityRenderState, EntityRenderer, Identifier, Interpolation, Keyframe, KeyframeAnimation, ModelPart};
use std::collections::HashMap;
use std::io::Write;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

const GEO: &str = include_str!("../assets/hca_consumer/geo/hca_pig.geo.json");
const ANIMATION: &str = include_str!("../assets/hca_consumer/animations/hca_pig.animation.json");
const SPRITE: &str = "entity/pig/pig_temperate";
const TRACE: &str = "/tmp/hca-geckolib-state";
const SWITCH_TICKS: f32 = 160.0;

struct PigAssets {
    model: ModelPart,
    spin_legs: Animation,
    spin: KeyframeAnimation,
    nod: KeyframeAnimation,
}

// The SDK controller plays baked native clips. This fixture converts only the
// numeric head rotation channel; the existing Molang leg animation stays Bedrock.
fn bake_head(name: &str, animation: &Animation, model: &ModelPart) -> Result<KeyframeAnimation, String> {
    let head = animation.bones.iter().find(|(bone, _)| bone == "head").ok_or("missing head")?;
    let Some(Channel::Keyframes(keys)) = &head.1.rotation else { return Err("expected head keyframes".into()); };
    let value = |v: &[Expr; 3]| -> Result<[f32; 3], String> {
        let mut out = [0.0; 3];
        for (dst, expr) in out.iter_mut().zip(v) {
            let Expr::Number(n) = expr else { return Err("head rotation must be numeric".into()); };
            *dst = n.to_radians();
        }
        Ok(out)
    };
    let frames = keys.iter().map(|key| Ok(Keyframe { time: key.time, pre: value(&key.pre)?, post: value(&key.post)?, interpolation: Interpolation::Linear })).collect::<Result<Vec<_>, String>>()?;
    let holder = AnimationHolder {
        id: Identifier::parse(&format!("hca_consumer:{name}")).map_err(|e| format!("{e:?}"))?,
        length: animation.animation_length,
        looping: matches!(animation.loop_mode, LoopMode::Loop),
        bones: vec![("head".into(), vec![AnimationChannel { target: AnimationTarget::Rotation, keyframes: frames }])],
        types: Vec::new(),
    };
    holder.bake(model).map_err(|e| format!("{e:?}"))
}

fn assets() -> Result<&'static PigAssets, String> {
    static ASSETS: OnceLock<Result<PigAssets, String>> = OnceLock::new();
    ASSETS.get_or_init(|| {
        let geometry = bedrock::geo::parse_geo(GEO).map_err(|e| e.to_string())?;
        let geometry = geometry.first().ok_or("pig geometry is empty")?;
        let model = bedrock::bake_model(geometry).map_err(|e| format!("pig bake: {e:?}"))?;
        let animations = bedrock::animation::parse(ANIMATION).map_err(|e| e.to_string())?;
        let spin = animations.animations.iter().find(|(name, _)| name == "spin").map(|(_, a)| a).ok_or("missing spin")?;
        let nod = animations.animations.iter().find(|(name, _)| name == "nod").map(|(_, a)| a).ok_or("missing nod")?;
        let spin_baked = bake_head("spin", spin, &model)?;
        let nod_baked = bake_head("nod", nod, &model)?;
        let mut spin_legs = spin.clone();
        spin_legs.bones.retain(|(name, _)| name != "head");
        Ok(PigAssets { model, spin_legs, spin: spin_baked, nod: nod_baked })
    }).as_ref().map_err(Clone::clone)
}

struct PigMolang(f32);
impl MolangContext for PigMolang {
    fn query(&self, name: &str) -> f64 { if name == "query.anim_time" { f64::from(self.0) } else { 0.0 } }
    fn variable(&self, _name: &str) -> f64 { 0.0 }
    fn set_variable(&mut self, _name: &str, _value: f64) {}
    fn random(&mut self) -> f64 { 0.0 }
}

struct Playback { controller: AnimationController<&'static str>, age: f32, seen: Instant }
fn animate(entity: &EntityRenderState, model: &mut ModelPart, assets: &PigAssets) {
    static PLAYBACK: OnceLock<Mutex<HashMap<u32, Playback>>> = OnceLock::new();
    let mut players = PLAYBACK.get_or_init(|| Mutex::new(HashMap::new())).lock().unwrap_or_else(|e| e.into_inner());
    let now = Instant::now();
    players.retain(|_, p| now.duration_since(p.seen) < Duration::from_secs(30));
    let player = players.entry(entity.id).or_insert_with(|| Playback { controller: AnimationController::default(), age: entity.age, seen: now });
    if entity.age + 1.0 < player.age { player.controller = AnimationController::default(); }
    player.age = entity.age;
    player.seen = now;
    let clip = if entity.age < SWITCH_TICKS { "spin" } else { "nod" };
    let changed = player.controller.selected() != Some(&clip);
    player.controller.play(clip, entity.age as i32);
    player.controller.apply(model, entity.age, |key| match *key { "spin" => Some(&assets.spin), "nod" => Some(&assets.nod), _ => None });
    if changed {
        // No file is created unless a test explicitly opts in first.
        if let Ok(mut trace) = std::fs::OpenOptions::new().append(true).open(TRACE) {
            let _ = writeln!(trace, "id={} clip={clip}", entity.id);
        }
    }
}

pub struct PigRenderer;
impl EntityRenderer for PigRenderer {
    fn submit(&self, entity: &EntityRenderState, draw: &mut dyn BlockEntityDrawContext) -> Result<(), String> {
        let assets = assets()?;
        let mut model = assets.model.clone();
        let elapsed = entity.age / 20.0;
        if let Some(t) = bedrock::animation::play_time(assets.spin_legs.loop_mode.clone(), assets.spin_legs.animation_length, elapsed) {
            bedrock::apply_animation(&mut model, &assets.spin_legs, t, &mut PigMolang(elapsed));
        }
        animate(entity, &mut model, assets);
        let (yaw, scale) = entity.living.map_or((entity.yaw, 1.0), |living| (living.body_rot, living.scale * living.age_scale));
        draw.rotate_about([0.0, 1.0, 0.0], 180.0 - yaw, [0.0; 3]);
        draw.scale([-scale, -scale, scale]);
        draw.translate([0.0, -1.501, 0.0]);
        if !draw.model_part(&model, SPRITE, 0xFFFFFF) { return Err(format!("pig sprite not found: {SPRITE}")); }
        Ok(())
    }
}
