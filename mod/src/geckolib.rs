//! Per-entity animation and Bedrock rendering. The native SDK clip path remains available via `apply`.
use mod_api::{BlockEntityDrawContext, EntityRenderState, KeyframeAnimation, ModelPart};
use crate::bedrock::{self, animation::{Animation, AnimationFile}, geo::Geometry, molang::MolangContext};
pub use crate::pure::geckolib::*;
use crate::network::{self, PayloadId, ToClient};

/// Bake at resource load and share across instances. Each submission starts in bind pose.
pub struct GeoEntityRenderer {
    model: ModelPart,
    animations: AnimationFile,
    sprite: String,
    base: Option<Animation>,
}
impl GeoEntityRenderer {
    pub fn new(geometry: &Geometry, animations: AnimationFile, sprite: impl Into<String>)
        -> Result<Self, bedrock::bake::BakeError> {
        Ok(Self { model: bedrock::bake_model(geometry)?, animations, sprite: sprite.into(), base: None })
    }
    /// Optional age-driven layer, independent of controller switches.
    pub fn with_base_animation(mut self, animation: Animation) -> Self {
        self.base = Some(animation);
        self
    }
    pub fn submit(&self, animatable: &impl GeoEntity, entity: &EntityRenderState,
        draw: &mut dyn BlockEntityDrawContext, ctx: &mut dyn MolangContext) -> Result<(), String> {
        let mut model = self.model.clone();
        if let Some(base) = &self.base {
            if let Some(t) = bedrock::animation::play_time(base.loop_mode.clone(), base.animation_length, entity.age / 20.) {
                bedrock::apply_animation(&mut model, base, t, ctx);
            }
        }
        let moving = entity.living.is_some_and(|l| l.walk_animation_speed.abs() > 0.01);
        let mut state = AnimationState::new(entity.id, entity.age, moving);
        state.partial_tick = entity.partial;
        animatable.manager(entity.id, Some(entity.age)).lock().unwrap_or_else(|e| e.into_inner())
            .update(state, &self.animations, ctx, |pose| bedrock::apply_pose(&mut model, pose));

        let transform = LivingTransform::new(entity.yaw, entity.living.map(|l| (l.body_rot, l.scale, l.age_scale)));
        draw.rotate_about([0., 1., 0.], transform.yaw_degrees, [0.; 3]);
        draw.scale(transform.scale);
        draw.translate(transform.translation);
        if !draw.model_part(&model, &self.sprite, 0xFFFFFF) {
            return Err(format!("model sprite not found: {}", self.sprite));
        }
        Ok(())
    }
}

pub struct TriggerChannel(ToClient<String>);
impl TriggerChannel {
    pub fn register_entity(r: &mut dyn mod_api::Registrar, id: PayloadId,
        entity: &'static (impl GeoEntity + Sync)) -> Self {
        Self::register(r, id, move |id, controller, name| { entity.trigger_anim(id, controller, name); })
    }
    /// Register on both sides. Route the decoded trigger to the entity's client cache.
    pub fn register(r: &mut dyn mod_api::Registrar, id: PayloadId,
        receive: impl Fn(u32, &str, &str) + Send + Sync + 'static) -> Self {
        network::register(r, "1", |payloads| {
            Self(payloads.play_to_client_typed::<String>(id, move |wire, _| {
                let msg = TriggerMessage::decode(&wire).ok_or("invalid animation trigger")?;
                receive(msg.entity_id, msg.controller, msg.name);
                Ok(())
            }))
        })
    }
    pub fn send(&self, host: &mut dyn mod_api::ServerHost, player: mod_api::PlayerRef,
        entity_id: u32, controller: &str, name: &str) -> Result<(), String> {
        let wire = TriggerMessage { entity_id, controller, name }.encode().ok_or("invalid animation trigger")?;
        self.0.send(host, player, &wire).map(drop).map_err(|e| format!("{e:?}"))
    }
}

impl<K: Eq> AnimationController<K> {
    /// Apply after resetting the model pose; `age` is the interpolated entity age in ticks.
    pub fn apply<'a>(&self, root: &mut ModelPart, age: f32, resolve: impl FnOnce(&K) -> Option<&'a KeyframeAnimation>) {
        if let (Some(clip), Some(tick)) = (self.selected().and_then(resolve), self.start_tick()) {
            let mut clock = mod_api::AnimationState::new();
            clock.start(tick);
            clip.apply(root, &clock, age);
        }
    }
}
