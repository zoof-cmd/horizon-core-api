//! The four vanilla sign templates used by SDK content declarations.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignPlan {
    pub standing_id: String,
    pub wall_id: String,
    pub wood_type: String,
    pub hanging: bool,
}
impl SignPlan {
    pub fn new(standing_id: impl Into<String>, wall_id: impl Into<String>, wood_type: impl Into<String>, hanging: bool) -> Self {
        Self { standing_id: standing_id.into(), wall_id: wall_id.into(), wood_type: wood_type.into(), hanging }
    }
    pub fn templates(&self) -> (&'static str, &'static str) {
        if self.hanging {
            ("minecraft:oak_hanging_sign", "minecraft:oak_wall_hanging_sign")
        } else {
            ("minecraft:oak_sign", "minecraft:oak_wall_sign")
        }
    }
}
