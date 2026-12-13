//! Game-independent conversions for server UI.
pub fn health_progress(health: f32, maximum: f32) -> Option<f32> {
    if !health.is_finite() || !maximum.is_finite() || maximum <= 0.0 { return None; }
    Some((health / maximum).clamp(0.0, 1.0))
}

/// The SDK exposes integer value/max rather than floating-point bar progress.
pub fn progress_units(progress: f32) -> Option<i32> {
    if !progress.is_finite() { return None; }
    Some((progress.clamp(0.0, 1.0) * 1_000_000.0).round() as i32)
}

pub fn team_color(name: &str) -> Option<&str> {
    match name {
        "black" | "dark_blue" | "dark_green" | "dark_aqua" | "dark_red" | "dark_purple"
        | "gold" | "gray" | "dark_gray" | "blue" | "green" | "aqua" | "red"
        | "light_purple" | "yellow" | "white" | "reset" => Some(name),
        _ => None,
    }
}
