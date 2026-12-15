use horizon_core_api::forge::EntityAttributeModificationEvent;
use horizon_core_api::{entity_types::EntityType, fabric::FabricDefaultAttributeRegistry};
use mod_api::Registrar;

pub fn register(registrar: &mut dyn Registrar) {
    for (id, speed) in [
        ("mcfriend:friend", 0.25),
        ("mcfriend:walker", 0.27738461538461534),
        ("mcfriend:borya", 0.27738461538461534),
    ] {
        // TODO(Fork): crates/horizon-mod-api/src/parts/entity_types.rs::declare_general_entity:
        // register a living CREATURE type instead of a non-living Misc placeholder.
        // EntityTypeBuilder hardcodes tracking 5; Borya's original tracking range is 10.
        EntityType::builder()
            .sized(0.6, 1.8)
            .build(registrar, id)
            .expect("mcfriend general entity declaration");

        let mut attributes = vec![
            ("minecraft:max_health".into(), 20.0),
            ("minecraft:movement_speed".into(), speed),
        ];
        if id != "mcfriend:friend" {
            attributes.push(("minecraft:step_height".into(), 0.6));
        }
        // The zombie template supplies a living base row; it is not a Mob factory.
        // TODO(Library): retain vanilla Mob/PathAwareEntity defaults without zombie-specific defaults.
        FabricDefaultAttributeRegistry::register(registrar, id, "minecraft:zombie", attributes)
            .expect("mcfriend attribute declaration");
        if id != "mcfriend:friend" {
            EntityAttributeModificationEvent::add(
                registrar,
                id,
                vec![
                    ("minecraft:mining_efficiency".into(), None),
                    ("minecraft:block_break_speed".into(), None),
                ],
            )
            .expect("mcfriend default mining attributes");
        }
    }
}
