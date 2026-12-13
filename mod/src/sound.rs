//! Server sound broadcast via the SDK level host.
pub use crate::pure::sound::SoundEvent;

/// Broadcast to players in range. `true` means queued, not heard.
pub fn play(
    host: &mut dyn mod_api::ServerHost,
    level: mod_api::LevelRef,
    sound: &SoundEvent,
    at: [f64; 3],
    source: mod_api::SoundSource,
    volume: f32,
    pitch: f32,
) -> bool {
    host.level_play_sound(level, sound.id(), at, source, volume, pitch)
}
