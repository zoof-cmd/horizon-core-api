//! Java happiness modifier NBT, with unknown fields retained.
use minecolonies_colony::citizen::{HappinessHandler, Modifier, ModifierKind, Supplier};
use mod_api::{Compound, Tag};

fn number(data: &Compound, key: &str) -> Option<f64> {
    Some(match data.get(&key.into()) {
        None => 0.0,
        Some(Tag::Byte(v)) => f64::from(*v),
        Some(Tag::Short(v)) => f64::from(*v),
        Some(Tag::Int(v)) => f64::from(*v),
        Some(Tag::Long(v)) => *v as f64,
        Some(Tag::Float(v)) => f64::from(f32::from_bits(*v)),
        Some(Tag::Double(v)) => f64::from_bits(*v),
        _ => return None,
    })
}

fn integer(data: &Compound, key: &str) -> Option<i32> {
    Some(match data.get(&key.into()) {
        None => 0,
        Some(Tag::Byte(v)) => i32::from(*v),
        Some(Tag::Short(v)) => i32::from(*v),
        Some(Tag::Int(v)) => *v,
        _ => return None,
    })
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ModifierNbt {
    original: Compound,
    pub modifier: Modifier,
}

impl ModifierNbt {
    /// Existing Java modifiers keep their constructor's type and time thresholds.
    pub(crate) fn read(data: &Compound, persist: bool, existing: Option<&Modifier>) -> Option<Self> {
        let Tag::String(id) = data.get(&"id".into())? else { return None };
        let id = id.to_string().ok()?;
        let empty = Compound::new();
        let supplier_data = match data.get(&"supplier".into()) {
            None => &empty,
            Some(Tag::Compound(data)) => data,
            _ => return None,
        };
        let value = number(supplier_data, "Value")?;
        let supplier = match supplier_data.get(&"id".into()) {
            None => Supplier::Static(value),
            Some(Tag::String(key)) => Supplier::Dynamic { key: key.to_string().ok()?, last: value },
            _ => return None,
        };
        let old_kind = existing.map(|value| &value.kind);
        let kind_id = match old_kind {
            Some(ModifierKind::Static) => "minecolonies:static".to_owned(),
            Some(ModifierKind::TimeBased { .. }) => "minecolonies:time".to_owned(),
            Some(ModifierKind::Expiration { .. }) => "minecolonies:expiration".to_owned(),
            None => match data.get(&"modifier".into()) {
                Some(Tag::String(kind)) => kind.to_string().ok()?, _ => return None,
            },
        };
        let kind = match kind_id.as_str() {
            "minecolonies:static" => ModifierKind::Static,
            "minecolonies:expiration" => ModifierKind::Expiration {
                days: integer(data, "day")?, period: integer(data, "period")?,
            },
            "minecolonies:time" => {
                let (old_thresholds, always_count) = match old_kind {
                    Some(ModifierKind::TimeBased { thresholds, always_count, .. }) => (thresholds.clone(), *always_count),
                    _ => (Vec::new(), false),
                };
                let thresholds = if persist { old_thresholds } else {
                    match data.get(&"List".into()) {
                        None => Vec::new(),
                        Some(Tag::List(values)) => values.iter().map(|entry| {
                            let Tag::Compound(entry) = entry else { return None };
                            Some((integer(entry, "day")?, number(entry, "Value")?))
                        }).collect::<Option<Vec<_>>>()?,
                        _ => return None,
                    }
                };
                ModifierKind::TimeBased { days: integer(data, "day")?, thresholds, always_count }
            }
            _ => return None,
        };
        Some(Self { original: data.clone(), modifier: Modifier { id, weight: number(data, "weight")?, supplier, kind } })
    }

    pub(crate) fn write(&self, persist: bool) -> Option<Compound> {
        let mut out = self.original.clone();
        out.insert("id".into(), Tag::String(self.modifier.id.as_str().into()));
        out.insert("weight".into(), Tag::Double(self.modifier.weight.to_bits()));
        let mut supplier = match out.remove(&"supplier".into()) {
            None => Compound::new(), Some(Tag::Compound(value)) => value, _ => return None,
        };
        let value = match &self.modifier.supplier {
            Supplier::Static(value) => { supplier.remove(&"id".into()); *value }
            Supplier::Dynamic { key, last } => {
                supplier.insert("id".into(), Tag::String(key.as_str().into()));
                *last
            }
        };
        supplier.insert("Value".into(), Tag::Double(value.to_bits()));
        out.insert("supplier".into(), Tag::Compound(supplier));
        let name = match &self.modifier.kind {
            ModifierKind::Static => "minecolonies:static",
            ModifierKind::Expiration { days, period } => {
                out.insert("day".into(), Tag::Int(*days));
                out.insert("period".into(), Tag::Int(*period));
                "minecolonies:expiration"
            }
            ModifierKind::TimeBased { days, thresholds, .. } => {
                out.insert("day".into(), Tag::Int(*days));
                if persist {
                    out.remove(&"List".into());
                } else {
                    out.insert("List".into(), Tag::List(thresholds.iter().map(|(day, value)|
                        Tag::Compound([("day".into(), Tag::Int(*day)),
                            ("Value".into(), Tag::Double(value.to_bits()))].into())).collect()));
                }
                "minecolonies:time"
            }
        };
        out.insert("modifier".into(), Tag::String(name.into()));
        Some(out)
    }
}

fn modifier_equal(a: &Modifier, b: &Modifier) -> bool {
    let supplier = match (&a.supplier, &b.supplier) {
        (Supplier::Static(a), Supplier::Static(b)) => a.to_bits() == b.to_bits(),
        (Supplier::Dynamic { key: ak, last: av }, Supplier::Dynamic { key: bk, last: bv }) =>
            ak == bk && av.to_bits() == bv.to_bits(),
        _ => false,
    };
    let kind = match (&a.kind, &b.kind) {
        (ModifierKind::Static, ModifierKind::Static) => true,
        (ModifierKind::Expiration { days: a, period: ap }, ModifierKind::Expiration { days: b, period: bp }) =>
            a == b && ap == bp,
        (ModifierKind::TimeBased { days: a, thresholds: at, always_count: aa },
         ModifierKind::TimeBased { days: b, thresholds: bt, always_count: ba }) =>
            a == b && aa == ba && at.len() == bt.len()
                && at.iter().zip(bt).all(|((ad, av), (bd, bv))| ad == bd && av.to_bits() == bv.to_bits()),
        _ => false,
    };
    a.id == b.id && a.weight.to_bits() == b.weight.to_bits() && supplier && kind
}

pub(super) fn handler_equal(a: &HappinessHandler, b: &HappinessHandler) -> bool {
    a.modifiers.len() == b.modifiers.len()
        && a.modifiers.iter().zip(&b.modifiers).all(|(a, b)| modifier_equal(a, b))
}

/// Advance only factors for which the caller can supply a reliable live value.
/// TODO(Port) group 5: health, food, sleep and idle-at-job need entity/AI state.
pub(crate) fn advance_available(
    handler: &mut HappinessHandler,
    ctx: &dyn minecolonies_colony::citizen::HappinessContext,
) {
    use minecolonies_colony::citizen::happiness::functions;
    for modifier in &mut handler.modifiers {
        let available = match &modifier.supplier {
            Supplier::Static(_) => true,
            Supplier::Dynamic { key, .. } => {
                !matches!(key.as_str(), functions::HEALTH | functions::FOOD |
                    functions::SLEPTTONIGHT | functions::IDLEATJOB)
                    && ctx.function(key).is_some()
            }
        };
        if !available { continue; }
        match modifier.kind {
            ModifierKind::Static => { modifier.factor(Some(ctx)); }
            _ => modifier.day_end(ctx),
        }
    }
    handler.invalidate();
}

/// `CitizenHappinessHandler.read/write` over the citizen compound.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct HappinessNbt {
    original: Compound,
    baseline: HappinessHandler,
    pub handler: HappinessHandler,
    persist: bool,
}

impl HappinessNbt {
    pub(crate) fn read(citizen: &Compound, persist: bool) -> Option<Self> {
        use minecolonies_colony::citizen::happiness::VALID_MODIFIERS;
        let mut handler = HappinessHandler::default();
        // Java's network view constructs an empty handler, unlike a server citizen.
        if !persist { handler.modifiers.clear(); }
        let entries = match citizen.get(&"newhappinesshandler".into()) {
            None => &[][..],
            Some(Tag::List(values)) => values.as_slice(),
            _ => return None,
        };
        for entry in entries {
            let Tag::Compound(entry) = entry else { return None };
            let Some(Tag::String(id)) = entry.get(&"id".into()) else { continue };
            let Ok(id) = id.to_string() else { continue };
            let previous = handler.get(&id).cloned();
            if previous.is_none() && !VALID_MODIFIERS.contains(&id.as_str()) { continue; }
            let loaded = ModifierNbt::read(entry, persist, previous.as_ref())?;
            handler.add(loaded.modifier);
        }
        Some(Self { original: citizen.clone(), baseline: handler.clone(), handler, persist })
    }

    pub(crate) fn write(&self) -> Option<Compound> {
        use minecolonies_colony::citizen::happiness::VALID_MODIFIERS;
        let defaults = HappinessHandler::default();
        let mut ids = std::collections::BTreeSet::new();
        for modifier in &self.handler.modifiers {
            if !VALID_MODIFIERS.contains(&modifier.id.as_str()) || !ids.insert(modifier.id.clone()) { return None; }
            if self.persist {
                if let Some(default) = defaults.get(&modifier.id) {
                    if std::mem::discriminant(&default.kind) != std::mem::discriminant(&modifier.kind) { return None; }
                }
            }
            if self.persist {
                if let ModifierKind::TimeBased { thresholds, always_count, .. } = &modifier.kind {
                    match self.baseline.get(&modifier.id).map(|old| &old.kind) {
                        Some(ModifierKind::TimeBased { thresholds: old, always_count: old_always, .. })
                            if *always_count == *old_always && thresholds.len() == old.len()
                                && thresholds.iter().zip(old).all(|((a, av), (b, bv))| a == b && av.to_bits() == bv.to_bits()) => {}
                        None if thresholds.is_empty() && !*always_count => {}
                        _ => return None,
                    }
                }
            }
        }
        if self.persist && defaults.modifiers.iter().any(|modifier| self.handler.get(&modifier.id).is_none()) { return None; }
        let mut out = self.original.clone();
        let old = match out.remove(&"newhappinesshandler".into()) {
            None => Vec::new(), Some(Tag::List(values)) => values, _ => return None,
        };
        let mut saved = Vec::new();
        let mut written = std::collections::BTreeSet::new();
        for value in old {
            let Tag::Compound(data) = value else { return None };
            let id = match data.get(&"id".into()) {
                Some(Tag::String(value)) => value.to_string().ok(), _ => None,
            };
            let Some(id) = id else { saved.push(Tag::Compound(data)); continue };
            let Some(modifier) = self.handler.get(&id) else {
                // Unknown modifiers are opaque; removed known modifiers are omitted.
                if self.baseline.get(&id).is_none() { saved.push(Tag::Compound(data)); }
                continue;
            };
            if !written.insert(id.clone()) { return None; }
            let unchanged = self.baseline.get(&id).is_some_and(|before| modifier_equal(before, modifier));
            let data = if unchanged { data } else {
                ModifierNbt { original: data, modifier: modifier.clone() }.write(self.persist)?
            };
            saved.push(Tag::Compound(data));
        }
        for modifier in &self.handler.modifiers {
            if written.insert(modifier.id.clone()) {
                saved.push(Tag::Compound(ModifierNbt {
                    original: Compound::new(), modifier: modifier.clone(),
                }.write(self.persist)?));
            }
        }
        out.insert("newhappinesshandler".into(), Tag::List(saved));
        Some(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn daily_update_preserves_unavailable_entity_factors() {
        use minecolonies_colony::citizen::happiness::{functions, HOMELESSNESS, HEALTH, SLEPTTONIGHT};
        struct Context;
        impl minecolonies_colony::citizen::HappinessContext for Context {
            fn function(&self, key: &str) -> Option<f64> {
                match key {
                    functions::HOUSING => Some(0.0),
                    functions::HEALTH | functions::SLEPTTONIGHT => Some(0.5),
                    _ => None,
                }
            }
        }
        let mut handler = HappinessHandler::default();
        let health = handler.get(HEALTH).unwrap().clone();
        let sleep = handler.get(SLEPTTONIGHT).unwrap().clone();
        advance_available(&mut handler, &Context);
        assert_eq!(handler.get(HOMELESSNESS).unwrap().days(), 1);
        assert_eq!(handler.get(HEALTH), Some(&health));
        assert_eq!(handler.get(SLEPTTONIGHT), Some(&sleep));
    }

    fn fixture(kind: &str) -> Compound {
        [
            ("id".into(), Tag::String("quest".into())),
            ("weight".into(), Tag::Double(2.0_f64.to_bits())),
            ("modifier".into(), Tag::String(kind.into())),
            ("supplier".into(), Tag::Compound([
                ("Value".into(), Tag::Double(0.75_f64.to_bits())),
                ("future".into(), Tag::Long(7)),
            ].into())),
            ("future".into(), Tag::IntArray(vec![1, -1])),
        ].into()
    }

    #[test]
    fn static_modifier_nbt_roundtrip() {
        let input = fixture("minecolonies:static");
        let mut loaded = ModifierNbt::read(&input, true, None).unwrap();
        assert_eq!(loaded.write(true), Some(input));
        loaded.modifier.supplier = Supplier::Static(0.5);
        let saved = loaded.write(true).unwrap();
        assert_eq!(ModifierNbt::read(&saved, true, None).unwrap().modifier, loaded.modifier);
        assert_eq!(saved.get(&"future".into()), Some(&Tag::IntArray(vec![1, -1])));
    }

    #[test]
    fn dynamic_supplier_retains_cached_value_and_extension() {
        let mut input = fixture("minecolonies:static");
        let Some(Tag::Compound(supplier)) = input.get_mut(&"supplier".into()) else { panic!() };
        supplier.insert("id".into(), Tag::String("minecolonies:food".into()));
        let mut loaded = ModifierNbt::read(&input, true, None).unwrap();
        assert_eq!(loaded.write(true), Some(input));
        loaded.modifier.supplier = Supplier::Dynamic { key: "minecolonies:health".into(), last: 0.2 };
        let saved = loaded.write(true).unwrap();
        let Some(Tag::Compound(supplier)) = saved.get(&"supplier".into()) else { panic!() };
        assert_eq!(supplier.get(&"future".into()), Some(&Tag::Long(7)));
        assert_eq!(ModifierNbt::read(&saved, true, None).unwrap().modifier, loaded.modifier);
    }

    #[test]
    fn time_modifier_nbt_roundtrip_preserves_constructor_thresholds() {
        let mut input = fixture("minecolonies:time");
        input.insert("day".into(), Tag::Int(4));
        let existing = Modifier::time_based("quest", 1.0, "minecolonies:food", &[(2, 0.5)]);
        let mut loaded = ModifierNbt::read(&input, true, Some(&existing)).unwrap();
        assert_eq!(loaded.write(true), Some(input));
        let ModifierKind::TimeBased { days, .. } = &mut loaded.modifier.kind else { panic!() };
        *days = 5;
        let saved = loaded.write(true).unwrap();
        assert_eq!(ModifierNbt::read(&saved, true, Some(&existing)).unwrap().modifier, loaded.modifier);
        let network = loaded.write(false).unwrap();
        assert!(matches!(network.get(&"List".into()), Some(Tag::List(values)) if values.len() == 1));
    }

    #[test]
    fn expiration_modifier_nbt_roundtrip() {
        let mut input = fixture("minecolonies:expiration");
        input.insert("day".into(), Tag::Int(3));
        input.insert("period".into(), Tag::Int(8));
        let mut loaded = ModifierNbt::read(&input, true, None).unwrap();
        assert_eq!(loaded.write(true), Some(input));
        let ModifierKind::Expiration { days, .. } = &mut loaded.modifier.kind else { panic!() };
        *days = 2;
        let saved = loaded.write(true).unwrap();
        assert_eq!(ModifierNbt::read(&saved, true, None).unwrap().modifier, loaded.modifier);
    }

    #[test]
    fn java_modifier_ids_roundtrip_through_handler() {
        use minecolonies_colony::citizen::happiness::VALID_MODIFIERS;
        let java_ids = [
            "homelessness", "unemployment", "health", "idleatjob", "school",
            "mysticalsite", "security", "social", "slepttonight", "food",
            "greatfood", "damage", "death", "raidwithoutdeath", "quest",
        ];
        assert_eq!(VALID_MODIFIERS, java_ids);
        for id in java_ids {
            let mut entry = fixture("minecolonies:static");
            entry.insert("id".into(), Tag::String(id.into()));
            let citizen: Compound = [("newhappinesshandler".into(),
                Tag::List(vec![Tag::Compound(entry)]))].into();
            let mut loaded = HappinessNbt::read(&citizen, true).unwrap();
            let modifier = loaded.handler.modifiers.iter_mut().find(|m| m.id == id).unwrap();
            modifier.weight = 3.25;
            let restored = HappinessNbt::read(&loaded.write().unwrap(), true).unwrap();
            assert_eq!(restored.handler.get(id).unwrap().weight, 3.25, "{id}");
        }
    }

    #[test]
    fn handler_roundtrip_updates_days_adds_modifier_and_keeps_unknown_nbt() {
        let mut time = fixture("minecolonies:time");
        time.insert("id".into(), Tag::String("homelessness".into()));
        time.insert("day".into(), Tag::Int(4));
        let unknown: Compound = [
            ("id".into(), Tag::String("other:future".into())),
            ("payload".into(), Tag::LongArray(vec![1, -2])),
        ].into();
        let citizen: Compound = [
            ("newhappinesshandler".into(), Tag::List(vec![Tag::Compound(time), Tag::Compound(unknown.clone())])),
            ("outside".into(), Tag::Int(9)),
        ].into();
        let mut saved = HappinessNbt::read(&citizen, true).unwrap();
        let homeless = saved.handler.modifiers.iter_mut().find(|m| m.id == "homelessness").unwrap();
        let ModifierKind::TimeBased { days, .. } = &mut homeless.kind else { panic!() };
        *days = 5;
        saved.handler.add(Modifier::expiring("quest", 1.5, 0.8, 4));
        let written = saved.write().unwrap();
        let restored = HappinessNbt::read(&written, true).unwrap();
        assert_eq!(restored.handler.get("homelessness").unwrap().days(), 5);
        assert_eq!(restored.handler.get("quest"), saved.handler.get("quest"));
        let Some(Tag::List(entries)) = written.get(&"newhappinesshandler".into()) else { panic!() };
        assert!(entries.contains(&Tag::Compound(unknown)));
        assert_eq!(written.get(&"outside".into()), Some(&Tag::Int(9)));
    }

    #[test]
    fn handler_rejects_threshold_changes_that_persisted_nbt_cannot_represent() {
        let mut handler = HappinessNbt::read(&Compound::new(), true).unwrap();
        let time = handler.handler.modifiers.iter_mut().find(|m| m.id == "homelessness").unwrap();
        let ModifierKind::TimeBased { thresholds, .. } = &mut time.kind else { panic!() };
        thresholds.push((20, 0.1));
        assert!(handler.write().is_none());
    }

    #[test]
    fn network_handler_starts_empty_and_preserves_time_thresholds() {
        let mut time = fixture("minecolonies:time");
        time.insert("id".into(), Tag::String("homelessness".into()));
        time.insert("day".into(), Tag::Int(4));
        time.insert("List".into(), Tag::List(vec![Tag::Compound([
            ("day".into(), Tag::Int(2)), ("Value".into(), Tag::Double(0.5_f64.to_bits())),
        ].into())]));
        let citizen: Compound = [("newhappinesshandler".into(),
            Tag::List(vec![Tag::Compound(time)]))].into();
        let mut loaded = HappinessNbt::read(&citizen, false).unwrap();
        assert_eq!(loaded.handler.modifiers.len(), 1);
        assert_eq!(loaded.write(), Some(citizen));
        let ModifierKind::TimeBased { thresholds, .. } = &mut loaded.handler.modifiers[0].kind else { panic!() };
        thresholds.push((6, 0.2));
        let restored = HappinessNbt::read(&loaded.write().unwrap(), false).unwrap();
        assert_eq!(restored.handler.modifiers[0], loaded.handler.modifiers[0]);
    }

    #[test]
    fn network_handler_allows_java_valid_id_with_nondefault_type() {
        let mut entry = fixture("minecolonies:static");
        entry.insert("id".into(), Tag::String("homelessness".into()));
        let citizen: Compound = [("newhappinesshandler".into(),
            Tag::List(vec![Tag::Compound(entry)]))].into();
        let mut loaded = HappinessNbt::read(&citizen, false).unwrap();
        loaded.handler.modifiers[0].weight = 3.0;
        let restored = HappinessNbt::read(&loaded.write().unwrap(), false).unwrap();
        assert_eq!(restored.handler.modifiers[0], loaded.handler.modifiers[0]);
    }
}
