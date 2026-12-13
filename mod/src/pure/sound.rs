//! Resource-backed, variable-range sound event identifiers.

/// An identifier, not an engine registry entry. Clients resolve it from `sounds.json`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SoundEvent {
    id: String,
}

impl SoundEvent {
    /// Java `SoundEvent.createVariableRangeEvent`: range scales with volume.
    pub fn create_variable_range_event(id: impl Into<String>) -> Self {
        Self { id: id.into() }
    }

    pub fn id(&self) -> &str { &self.id }
}
