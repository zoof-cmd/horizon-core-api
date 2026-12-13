//! Arithmetic helpers only; neither function starts or updates an effect.

/// Frame selection across a finite lifetime. Invalid lifetimes or empty sets
/// have no frame. Out-of-range ages are clamped.
pub fn sprite_for_age(age: i32, lifetime: i32, count: u32) -> Option<u32> {
    if lifetime <= 0 || count == 0 {
        return None;
    }
    let age = age.clamp(0, lifetime) as u64;
    Some((age * u64::from(count - 1) / lifetime as u64) as u32)
}

/// Linearly interpolate nonnegative finite volumes; zero duration means end.
pub fn linear_volume(start: f32, end: f32, elapsed: u32, duration: u32) -> Option<f32> {
    if !start.is_finite() || !end.is_finite() || start < 0.0 || end < 0.0 {
        return None;
    }
    if duration == 0 || elapsed >= duration {
        return Some(end);
    }
    let t = elapsed as f64 / duration as f64;
    Some((f64::from(start) * (1.0 - t) + f64::from(end) * t) as f32)
}
