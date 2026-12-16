//! Entity modifiers installed by Java `CitizenData.applyResearchEffects`.
use std::collections::BTreeMap;
use mod_api::{AttributeModifier, AttributeOperation, EntityRef, Identifier, ModifierLifetime, ServerHost};

fn needs_update(modifiers: &[AttributeModifier], wanted: &AttributeModifier) -> bool {
    !modifiers.iter().any(|value| value == wanted)
}

pub(crate) fn apply(host: &mut dyn ServerHost, entity: EntityRef, effects: &BTreeMap<String, f64>) -> Option<()> {
    let living = host.living(entity)?;
    let walking = *effects.get("minecolonies:effects/walkingmultiplier").unwrap_or(&0.0);
    let health = *effects.get("minecolonies:effects/healthaddition").unwrap_or(&0.0);
    if !walking.is_finite() || !health.is_finite() { return None; }
    let speed = AttributeModifier::new(Identifier::parse("minecolonies:research_walking").ok()?,
        walking, AttributeOperation::AddMultipliedTotal);
    let hp = AttributeModifier::new(Identifier::parse("minecolonies:research_health").ok()?,
        health, AttributeOperation::AddValue);
    let speed_modifiers = living.attribute_modifiers(host, "minecraft:movement_speed")?;
    if needs_update(&speed_modifiers, &speed)
        && !living.replace_attribute_modifier(host, "minecraft:movement_speed", speed, ModifierLifetime::Transient) {
        return None;
    }
    let health_modifiers = living.attribute_modifiers(host, "minecraft:max_health")?;
    if needs_update(&health_modifiers, &hp) {
        let before = living.health(host)?;
        let old_max = living.max_health(host)?;
        if !living.replace_attribute_modifier(host, "minecraft:max_health", hp, ModifierLifetime::Transient) {
            return None;
        }
        let new_max = living.max_health(host)?;
        // Java uses float division and preserves the current health percentage.
        let _ = living.set_health(host, new_max * (before / old_max));
    }
    Some(())
}

// TODO(Library) host/entities.rs::entity_max_air_supply: no setter for the
// MORE_AIR research effect. Navigation options for RAILS/VINES also lack a
// corresponding mutation API (host/mobs.rs::mob_move_to).

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replacement_is_needed_only_when_amount_or_operation_changes() {
        let id = Identifier::parse("minecolonies:research_walking").unwrap();
        let old = AttributeModifier::new(id.clone(), 0.25, AttributeOperation::AddMultipliedTotal);
        assert!(!needs_update(&[old.clone()], &old));
        assert!(needs_update(&[old.clone()], &AttributeModifier::new(id.clone(), 0.5, AttributeOperation::AddMultipliedTotal)));
        assert!(needs_update(&[old], &AttributeModifier::new(id, 0.25, AttributeOperation::AddValue)));
    }
}
