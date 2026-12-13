//! The four vanilla sign templates used by SDK content declarations.
/// Vanilla wooden behavior to copy; this is not a registered block set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WoodBlockKind {
    Door,
    Trapdoor,
    Button,
    PressurePlate,
}

impl WoodBlockKind {
    pub fn template(self) -> &'static str {
        match self {
            Self::Door => "minecraft:oak_door",
            Self::Trapdoor => "minecraft:oak_trapdoor",
            Self::Button => "minecraft:oak_button",
            Self::PressurePlate => "minecraft:oak_pressure_plate",
        }
    }
}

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
