//! Java request-manager envelope and factory tokens.
//!
//! Unknown data stores and factory payloads remain opaque. In particular, UUID
//! tokens must never be truncated into the pure request model's `u64` ids.
use mod_api::{Compound, Tag};

const TOKEN_FIELDS: &[&str] = &[
    "RequestIdentitiesStoreId", "RequestResolverIdentitiesStoreId",
    "ProviderAssignmentsStoreId", "RequestResolverAssignmentsStoreId",
    "RequestableTypeAssignmentsStoreId", "PlayerRequestResolverId", "RetryingRequestResolverId",
];

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct RequestNbt {
    original: Compound,
}

impl RequestNbt {
    /// Keep the complete factory payloads; an unsupported store must never be
    /// silently replaced by an empty request system.
    pub fn read(value: &Compound) -> Option<Self> {
        if !matches!(value.get(&"Version".into()), None | Some(Tag::Int(_)))
            || !matches!(value.get(&"DataStores".into()), None | Some(Tag::Compound(_)))
            || TOKEN_FIELDS.iter().any(|key| !matches!(value.get(&(*key).into()), None | Some(Tag::Compound(_)))) {
            return None;
        }
        Some(Self { original: value.clone() })
    }

    pub fn write(&self) -> Compound { self.original.clone() }

    /// `AbstractTokenFactory`: old named or numeric factory wrapper, with the
    /// two signed long words stored in the nested `Data` compound.
    pub fn token(&self, key: &str) -> Option<u128> {
        if !TOKEN_FIELDS.contains(&key) { return None; }
        let Tag::Compound(wrapper) = self.original.get(&key.into())? else { return None };
        match (wrapper.get(&"NType".into()), wrapper.get(&"Type".into())) {
            (Some(Tag::Short(0)), _) => {}
            (None, Some(Tag::String(name))) if name.to_string_lossy().ends_with(".StandardToken") => {}
            _ => return None,
        }
        let Some(Tag::Compound(data)) = wrapper.get(&"Data".into()) else { return None };
        let (Some(Tag::Long(msb)), Some(Tag::Long(lsb))) =
            (data.get(&"Id_MSB".into()), data.get(&"Id_LSB".into())) else { return None };
        Some(((*msb as u64 as u128) << 64) | (*lsb as u64 as u128))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_envelope_roundtrips_opaque_data_and_full_uuid() {
        let saved: Compound = [
            ("Version".into(), Tag::Int(3)),
            ("DataStores".into(), Tag::Compound([("future".into(), Tag::LongArray(vec![1, -2]))].into())),
            ("PlayerRequestResolverId".into(), Tag::Compound([
                ("NType".into(), Tag::Short(0)),
                ("Data".into(), Tag::Compound([
                    ("Id_MSB".into(), Tag::Long(-1)), ("Id_LSB".into(), Tag::Long(i64::MIN)),
                    ("unknown".into(), Tag::Int(7)),
                ].into())),
            ].into())),
            ("future".into(), Tag::ByteArray(vec![0, 255])),
        ].into();
        let manager = RequestNbt::read(&saved).unwrap();
        assert_eq!(manager.token("PlayerRequestResolverId"), Some((u128::from(u64::MAX) << 64) | u128::from(1_u64 << 63)));
        assert_eq!(manager.write(), saved);
    }

    #[test]
    fn refuses_wrong_wrapper_type_without_discarding_data() {
        let saved: Compound = [("DataStores".into(), Tag::Int(1))].into();
        assert!(RequestNbt::read(&saved).is_none());
    }
}
