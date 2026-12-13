//! General entity declaration options; the SDK owns admission and persistence.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EntityTypeBuilder {
    pub width: f64,
    pub height: f64,
    pub summonable: bool,
}

impl Default for EntityTypeBuilder {
    fn default() -> Self { Self { width: 0.6, height: 1.8, summonable: true } }
}
impl EntityTypeBuilder {
    pub fn sized(mut self, width: f64, height: f64) -> Self {
        self.width = width;
        self.height = height;
        self
    }
    pub fn summonable(mut self, value: bool) -> Self {
        self.summonable = value;
        self
    }
}
