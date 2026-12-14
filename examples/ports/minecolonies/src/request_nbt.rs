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

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RequestRecord {
    pub id: u128,
    pub state: i32,
    pub parent: Option<u128>,
    pub children: Vec<u128>,
    pub original: Compound,
}

impl RequestRecord {
    /// Read the common `StandardRequestFactories.serializeToNBT` fields;
    /// requestable, requester, deliveries, and factory metadata remain opaque.
    pub fn read(wrapper: &Compound) -> Option<Self> {
        let data = match wrapper.get(&"Data".into()) { Some(Tag::Compound(c)) => c, _ => return None };
        let id = token_value(compound_field(data, "Token").ok()?)?;
        let state = match data.get(&"State".into()) {
            Some(Tag::Int(value)) if (0..=12).contains(value) => *value, _ => return None,
        };
        let parent = match data.get(&"Parent".into()) {
            Some(Tag::Compound(c)) => Some(token_value(c)?), None => None, _ => return None,
        };
        let children = match data.get(&"Children".into()) {
            Some(Tag::List(items)) => items.iter().map(|item| match item {
                Tag::Compound(c) => token_value(c), _ => None,
            }).collect::<Option<Vec<_>>>()?,
            _ => return None,
        };
        if !matches!(data.get(&"Requester".into()), Some(Tag::Compound(_)))
            || !matches!(data.get(&"Requested".into()), Some(Tag::Compound(_)))
            || !matches!(data.get(&"Deliveries".into()), Some(Tag::List(_))) { return None; }
        Some(Self { id, state, parent, children, original: wrapper.clone() })
    }
}

fn factory_data<'a>(wrapper: &'a Compound, id: i16, suffix: &str) -> Option<&'a Compound> {
    match (wrapper.get(&"NType".into()), wrapper.get(&"Type".into())) {
        (Some(Tag::Short(value)), _) if *value == id => {}
        (None, Some(Tag::String(name))) if name.to_string_lossy().ends_with(suffix) => {}
        _ => return None,
    }
    match wrapper.get(&"Data".into()) { Some(Tag::Compound(data)) => Some(data), _ => None }
}

fn token_value(wrapper: &Compound) -> Option<u128> {
    let data = factory_data(wrapper, 0, ".StandardToken")?;
    let (Some(Tag::Long(msb)), Some(Tag::Long(lsb))) =
        (data.get(&"Id_MSB".into()), data.get(&"Id_LSB".into())) else { return None };
    Some(((*msb as u64 as u128) << 64) | (*lsb as u64 as u128))
}

pub(crate) fn read_token(wrapper: &Compound) -> Option<u128> { token_value(wrapper) }

fn compound_field<'a>(data: &'a Compound, key: &str) -> Result<&'a Compound, &'static str> {
    match data.get(&key.into()) { Some(Tag::Compound(c)) => Ok(c), _ => Err("invalid compound") }
}

fn entries(data: &Compound) -> Result<&[Tag], &'static str> {
    match data.get(&"List".into()) { Some(Tag::List(values)) => Ok(values), _ => Err("invalid list") }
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
        token_value(wrapper)
    }

    fn store(&self, store_id: u128) -> Result<Option<&Compound>, &'static str> {
        let stores = compound_field(&self.original, "DataStores")?;
        let stores = factory_data(stores, 40, ".StandardDataStoreManager").ok_or("invalid store manager")?;
        let mut found = None;
        for entry in entries(stores)? {
            let Tag::Compound(entry) = entry else { return Err("invalid store entry") };
            let token = token_value(compound_field(entry, "Token")?).ok_or("invalid store token")?;
            if token == store_id {
                if found.is_some() { return Err("duplicate store token"); }
                found = Some(compound_field(entry, "Value")?);
            }
        }
        Ok(found)
    }

    /// Resolve `getRequestForToken` through the persisted identity store,
    /// leaving the request factory's opaque payload unchanged.
    pub fn request(&self, id: u128) -> Result<Option<&Compound>, &'static str> {
        let store_id = self.token("RequestIdentitiesStoreId").ok_or("invalid identities token")?;
        let Some(store) = self.store(store_id)? else { return Ok(None) };
        let store = factory_data(store, 32, ".StandardRequestIdentitiesDataStore")
            .ok_or("invalid identities store")?;
        let mut result = None;
        for entry in entries(store)? {
            let Tag::Compound(entry) = entry else { return Err("invalid request entry") };
            let token = token_value(compound_field(entry, "Token")?).ok_or("invalid request token")?;
            if token == id {
                if result.is_some() { return Err("duplicate request token"); }
                result = Some(compound_field(entry, "Request")?);
            }
        }
        Ok(result)
    }

    /// Read open and completed tokens for a building or one of its citizens.
    /// `citizen == -1` denotes requests made by the building itself.
    pub fn building_requests(&self, store_id: u128, citizen: i32) -> Result<(Vec<u128>, Vec<u128>), &'static str> {
        let store = self.store(store_id)?.ok_or("building store missing")?;
        let store = factory_data(store, 37, ".StandardRequestSystemBuildingDataStore")
            .ok_or("invalid building store")?;
        fn list_for(data: &Compound, key: &str, citizen: i32) -> Result<Vec<u128>, &'static str> {
            let Some(Tag::List(entries)) = data.get(&key.into()) else { return Err("invalid citizen requests") };
            let mut result = None;
            for entry in entries {
                let Tag::Compound(entry) = entry else { return Err("invalid citizen entry") };
                let wrapped = compound_field(entry, "Token")?;
                let integer = factory_data(wrapped, 30, ".Integer").ok_or("invalid citizen id")?;
                let Some(Tag::Int(id)) = integer.get(&"Value".into()) else { return Err("invalid citizen id") };
                let tokens = match entry.get(&"List".into()) { Some(Tag::List(values)) => values, _ => return Err("invalid tokens") };
                if *id == citizen {
                    if result.is_some() { return Err("duplicate citizen id"); }
                    result = Some(tokens.iter().map(|value| match value {
                        Tag::Compound(c) => token_value(c).ok_or("invalid request token"),
                        _ => Err("invalid request token"),
                    }).collect::<Result<Vec<_>, _>>()?);
                }
            }
            Ok(result.unwrap_or_default())
        }
        Ok((list_for(store, "OpenRequestByCitizen", citizen)?,
            list_for(store, "CompletedRequestByCitizen", citizen)?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn token(id: u128) -> Tag {
        Tag::Compound([
            ("NType".into(), Tag::Short(0)),
            ("Data".into(), Tag::Compound([
                ("Id_MSB".into(), Tag::Long((id >> 64) as u64 as i64)),
                ("Id_LSB".into(), Tag::Long(id as u64 as i64)),
            ].into())),
        ].into())
    }
    fn factory(id: i16, data: Compound) -> Tag {
        Tag::Compound([("NType".into(), Tag::Short(id)), ("Data".into(), Tag::Compound(data))].into())
    }

    #[test]
    fn looks_up_request_by_full_uuid_without_mutating_unknown_data() {
        let store_id = (1_u128 << 100) | 7;
        let request_id = (3_u128 << 96) | 7;
        let request: Compound = [
            ("NType".into(), Tag::Short(19)),
            ("Data".into(), Tag::Compound([("unknown".into(), Tag::LongArray(vec![2, 3]))].into())),
        ].into();
        let store: Compound = [
            ("Token".into(), token(store_id)),
            ("List".into(), Tag::List(vec![Tag::Compound([
                ("Token".into(), token(request_id)), ("Request".into(), Tag::Compound(request.clone())),
            ].into())])),
        ].into();
        let manager: Compound = [
            ("RequestIdentitiesStoreId".into(), token(store_id)),
            ("DataStores".into(), factory(40, [("List".into(), Tag::List(vec![Tag::Compound([
                ("Token".into(), token(store_id)), ("Value".into(), factory(32, store)),
            ].into())]))].into())),
        ].into();
        let loaded = RequestNbt::read(&manager).unwrap();
        assert_eq!(loaded.request(request_id).unwrap(), Some(&request));
        assert_eq!(loaded.request(7).unwrap(), None);
        assert_eq!(loaded.write(), manager);
    }

    #[test]
    fn request_record_keeps_factory_payload_and_uuid_relationships() {
        let id = (1_u128 << 100) | 7;
        let parent = (2_u128 << 96) | 7;
        let child = (3_u128 << 96) | 7;
        let wrapper = match factory(19, [
            ("Token".into(), token(id)),
            ("State".into(), Tag::Int(4)),
            ("Parent".into(), token(parent)),
            ("Children".into(), Tag::List(vec![token(child)])),
            ("Requester".into(), Tag::Compound(Compound::default())),
            ("Requested".into(), Tag::Compound([("opaque".into(), Tag::Long(9))].into())),
            ("Deliveries".into(), Tag::List(vec![])),
        ].into()) { Tag::Compound(value) => value, _ => unreachable!() };
        let record = RequestRecord::read(&wrapper).unwrap();
        assert_eq!((record.id, record.state, record.parent), (id, 4, Some(parent)));
        assert_eq!(record.children, vec![child]);
        assert_eq!(record.original, wrapper);
    }

    #[test]
    fn reads_building_and_citizen_request_lists_without_losing_uuid_bits() {
        let store_id = (1_u128 << 100) | 7;
        let open_id = (2_u128 << 96) | 11;
        let done_id = (3_u128 << 96) | 11;
        let by_citizen = |citizen: i32, id: u128| Tag::Compound([
            ("Token".into(), factory(30, [("Value".into(), Tag::Int(citizen))].into())),
            ("List".into(), Tag::List(vec![token(id)])),
        ].into());
        let store: Compound = [
            ("OpenRequestByCitizen".into(), Tag::List(vec![by_citizen(-1, open_id)])),
            ("CompletedRequestByCitizen".into(), Tag::List(vec![by_citizen(-1, done_id)])),
        ].into();
        let manager: Compound = [("DataStores".into(), factory(40, [
            ("List".into(), Tag::List(vec![Tag::Compound([
                ("Token".into(), token(store_id)), ("Value".into(), factory(37, store)),
            ].into())])),
        ].into()))].into();
        let loaded = RequestNbt::read(&manager).unwrap();
        assert_eq!(loaded.building_requests(store_id, -1).unwrap(), (vec![open_id], vec![done_id]));
        assert_eq!(loaded.building_requests(store_id, 7).unwrap(), (vec![], vec![]));
        assert_eq!(loaded.write(), manager);
    }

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
