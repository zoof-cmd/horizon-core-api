//! Client-only SDK adapters. Submission does not guarantee audible or visible output.
use std::sync::Arc;

pub use crate::pure::client_fx::{linear_volume, sprite_for_age};
pub use mod_api::{ModParticle, Music, MusicLayer, ParticleOptions, ParticleProvider,
    ParticleProviders, SoundAttenuation, SoundPlay, SoundRef, SoundSource, SoundState};

/// Java-shaped constructors over the SDK's sound request.
pub struct SimpleSoundInstance;
impl SimpleSoundInstance {
    pub fn for_ui(id: &str, pitch: f32) -> SoundPlay {
        SoundPlay::ui(id).with_pitch(pitch)
    }
    /// A positioned record-category request; volume and pitch remain explicit.
    pub fn for_record(id: &str, position: [f64; 3], volume: f32, pitch: f32) -> SoundPlay {
        SoundPlay::at(id, SoundSource::Records, position).with_volume(volume).with_pitch(pitch)
    }
    /// A positioned ambient-category request, not a continuous managed loop.
    pub fn for_local_ambience(id: &str, position: [f64; 3], volume: f32, pitch: f32) -> SoundPlay {
        SoundPlay::at(id, SoundSource::Ambient, position).with_volume(volume).with_pitch(pitch)
    }
}

pub type SoundInstance = SoundPlay;

pub struct SoundManager;
impl SoundManager {
    /// Queues a local sound. A returned handle may later report stopped if
    /// the event is missing or playback is refused.
    pub fn play(host: &dyn mod_api::ClientHost, sound: &SoundPlay, delay: u32) -> Option<SoundRef> {
        host.play_local_sound(sound, delay)
    }
}

/// Call in the consumer's own `register_particle_providers` hook.
pub struct ParticleFactoryRegistry;
impl ParticleFactoryRegistry {
    pub fn register(providers: &mut dyn ParticleProviders, name: String, provider: Arc<dyn ParticleProvider>) {
        providers.register(name, provider);
    }
}

/// Submit one particle to the local world; `true` does not guarantee visibility.
pub fn add_particle(host: &mut dyn mod_api::ClientHost, options: &ParticleOptions, position: [f64; 3], velocity: [f64; 3]) -> bool {
    host.add_particle(options, position, velocity)
}

/// Replace the local action bar message; valid only in a client world.
pub fn set_overlay_message(host: &mut dyn mod_api::ClientHost, text: mod_api::Text) -> Result<(), mod_api::TextFormError> {
    host.show_action_bar(text)
}
