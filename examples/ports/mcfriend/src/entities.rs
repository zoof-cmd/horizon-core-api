use horizon_core_api::entity_types::EntityType;
use mod_api::Registrar;

pub fn register(registrar: &mut dyn Registrar) {
    for id in ["mcfriend:friend", "mcfriend:walker", "mcfriend:borya"] {
        // TODO(Fork): crates/horizon-mod-api/src/parts/entity_types.rs::declare_general_entity:
        // register a living CREATURE type instead of a non-living Misc placeholder.
        // EntityTypeBuilder hardcodes tracking 5; Borya's original tracking range is 10.
        EntityType::builder()
            .sized(0.6, 1.8)
            .build(registrar, id)
            .expect("mcfriend general entity declaration");

        // Misc types have no living attributes; Borya's cat receives its
        // supported attributes in borya::on_join instead.
    }
}
