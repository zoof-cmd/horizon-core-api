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

/// Per-id edits: subsequent edits replace the previous one.
pub struct HudEdits<T>(Vec<(String, Option<T>)>);
impl<T> Default for HudEdits<T> { fn default() -> Self { Self(Vec::new()) } }
impl<T> HudEdits<T> {
    pub fn set(&mut self, id: &str, value: Option<T>) {
        if let Some(entry) = self.0.iter_mut().find(|entry| entry.0 == id) { entry.1 = value; }
        else { self.0.push((id.to_owned(), value)); }
    }
    pub fn get(&self, id: &str) -> Option<&Option<T>> {
        self.0.iter().find(|entry| entry.0 == id).map(|entry| &entry.1)
    }
}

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

/// Forward a decoration-only request without conflating no override and an empty override.
pub fn item_decorations<T>(
    stack: &T, at: [f32; 2], text: Option<&str>,
    draw: impl FnOnce(&T, [f32; 2], Option<&str>),
) {
    draw(stack, at, text);
}
