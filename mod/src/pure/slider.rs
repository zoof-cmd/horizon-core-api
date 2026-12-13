//! Game-free state and input handling for a GUI slider.

#[derive(Clone, Debug)]
pub struct Slider {
    rect: [f32; 4],
    value: f64,
    focused: bool,
    dragging: bool,
}

impl Slider {
    pub fn new(rect: [f32; 4], value: f64) -> Self {
        let mut slider = Self { rect, value: 0.0, focused: false, dragging: false };
        slider.set_value(value);
        slider
    }
    pub fn value(&self) -> f64 { self.value }
    pub fn rect(&self) -> [f32; 4] { self.rect }
    pub fn focused(&self) -> bool { self.focused }
    pub fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
        if !focused { self.dragging = false; }
    }
    /// A non-finite value leaves the previous value unchanged.
    pub fn set_value(&mut self, value: f64) {
        if value.is_finite() { self.value = value.clamp(0.0, 1.0); }
    }
    fn update_x(&mut self, x: f32) -> bool {
        let [left, _, width, _] = self.rect;
        if !x.is_finite() || !left.is_finite() || !width.is_finite() { return false; }
        let track = width - 8.0;
        if track > 0.0 {
            self.set_value(f64::from((x - left - 4.0) / track));
        }
        true
    }
    pub fn press(&mut self, at: [f32; 2]) -> bool {
        let [x, y, w, h] = self.rect;
        if ![x, y, w, h, at[0], at[1]].iter().all(|v| v.is_finite())
            || w <= 0.0 || h <= 0.0 || at[0] < x || at[0] >= x + w || at[1] < y || at[1] >= y + h {
            return false;
        }
        self.focused = true;
        self.dragging = true;
        self.update_x(at[0]);
        true
    }
    pub fn drag(&mut self, x: f32) -> bool {
        self.dragging && self.update_x(x)
    }
    pub fn release(&mut self) -> bool {
        std::mem::replace(&mut self.dragging, false)
    }
    fn key_step(&mut self, direction: f64) -> bool {
        if !self.focused { return false; }
        let track = self.rect[2] - 8.0;
        if track.is_finite() && track > 0.0 {
            self.set_value(self.value + direction / f64::from(track));
        }
        true
    }
    pub fn key_left(&mut self) -> bool { self.key_step(-1.0) }
    pub fn key_right(&mut self) -> bool { self.key_step(1.0) }
}
