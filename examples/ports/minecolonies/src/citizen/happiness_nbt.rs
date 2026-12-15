//! Java happiness modifier NBT, with unknown fields retained.
use minecolonies_colony::citizen::{Modifier, ModifierKind, Supplier};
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

#[cfg(test)]
mod tests {
    use super::*;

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
}
