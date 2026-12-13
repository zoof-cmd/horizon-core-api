//! Coordinate conversion shared by GUI drawing adapters.
use std::sync::Mutex;

/// Names claimed by this library for one registry.
pub struct IdClaims(Mutex<Vec<String>>);
impl IdClaims {
    pub const fn new() -> Self { Self(Mutex::new(Vec::new())) }
    pub fn claim(&self, id: &str) -> bool {
        let mut names = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if names.iter().any(|name| name == id) { return false; }
        names.push(id.to_owned());
        true
    }
}
impl Default for IdClaims { fn default() -> Self { Self::new() } }

/// Convert two fill corners to a normalized `[x, y, width, height]`.
pub fn fill_rect(x0: i32, y0: i32, x1: i32, y1: i32) -> [f32; 4] {
    let (left, right) = (x0.min(x1), x0.max(x1));
    let (top, bottom) = (y0.min(y1), y0.max(y1));
    [left as f32, top as f32, (i64::from(right) - i64::from(left)) as f32, (i64::from(bottom) - i64::from(top)) as f32]
}

/// Convert scissor corners without sorting: inverted bounds clip everything.
pub fn scissor_rect(x0: i32, y0: i32, x1: i32, y1: i32) -> [f32; 4] {
    [x0 as f32, y0 as f32, (i64::from(x1) - i64::from(x0)) as f32, (i64::from(y1) - i64::from(y0)) as f32]
}
