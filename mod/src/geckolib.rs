//! Per-animatable playback controller over Horizon baked bone animation clips.
use mod_api::{KeyframeAnimation, ModelPart};
pub use crate::pure::geckolib::*;
use crate::network::{self, PayloadId, ToClient};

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
