//! Registration of the SDK's general (non-living) entity type.
pub use crate::pure::entity_type::{EntityTypeBuilder, LivingEntityTypeBuilder};
pub use mod_api::{GeneralEntityCategory, GeneralEntityRegistrationError, GeneralSavePolicy};

pub struct EntityType;
pub use mod_api::Pose;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EntityDimensions {
    pub width: f64,
    pub height: f64,
    pub eye_height: Option<f64>,
}
impl EntityDimensions {
    pub fn current(host: &dyn mod_api::Host, entity: mod_api::EntityRef) -> Option<Self> {
        let [width, height] = entity.dimensions(host)?;
        Some(Self { width, height, eye_height: entity.eye_height(host) })
    }
    pub fn for_pose(host: &dyn mod_api::Host, living: mod_api::LivingRef, pose: Pose) -> Option<Self> {
        let [width, height, eye] = living.dimensions_for_pose(host, pose)?;
        Some(Self { width, height, eye_height: Some(eye) })
    }
}

/// Authoritative tick for a declared general type. The engine runs common bookkeeping first.
pub type EntityTick = fn(&mut dyn mod_api::ServerHost, mod_api::EntityRef);
struct TickPart(EntityTick);
#[mod_api::horizon_part]
impl mod_api::EntityPart for TickPart {
    fn general_entity_tick(&self, host: &mut dyn mod_api::ServerHost, event: &mut mod_api::GeneralEntityTickEvent<'_>) {
        (self.0)(host, event.entity);
    }
}
pub fn register_tick(r: &mut dyn mod_api::Registrar, kind: &str, tick: EntityTick) {
    r.entity_part(kind, TickPart(tick));
}

/// Submit damage to the engine; this does not override the target's damage handling.
pub fn hurt_server(host: &mut dyn mod_api::ServerHost, entity: mod_api::EntityRef, damage_type: &str,
    amount: f32, direct: Option<mod_api::EntityRef>, causing: Option<mod_api::EntityRef>) -> Option<bool> {
    entity.hurt(host, damage_type, amount, direct, causing)
}
impl EntityType {
    /// General SDK types currently have the `Misc` category only.
    pub fn builder() -> EntityTypeBuilder { EntityTypeBuilder::default() }
}
impl EntityTypeBuilder {
    /// Register through the declaring mod's registrar.
    pub fn build(
        &self, registrar: &mut dyn mod_api::Registrar, id: &str,
    ) -> Result<(), GeneralEntityRegistrationError> {
        registrar.declare_general_entity(
            id, GeneralEntityCategory::Misc, self.width, self.height,
            GeneralSavePolicy::Save, self.summonable, 5, 3, 1, &[],
        )
    }
}

impl LivingEntityTypeBuilder {
    /// Declare overrides for the matching content-defined type. The content
    /// file must already be packaged; this call does not create a type.
    pub fn register_attributes(&self, registrar: &mut dyn mod_api::Registrar) -> Result<(), mod_api::EntityAttributeError> {
        registrar.declare_entity_attributes(&self.id, &self.template, self.attributes.clone())
    }
}
