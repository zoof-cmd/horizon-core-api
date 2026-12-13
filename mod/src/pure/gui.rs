//! Coordinate conversion shared by GUI drawing adapters.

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
