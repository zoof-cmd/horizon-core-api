//! Java request-manager envelope and factory tokens.
//!
//! Unknown data stores and factory payloads remain opaque. In particular, UUID
//! tokens must never be truncated into the pure request model's `u64` ids.
use mod_api::{Compound, Tag};
use minecolonies_colony::requests::{ItemInfo, OpaqueNbt, Request, RequestManager, RequestState, RequestWorld, Requestable, Requester, Resolver, ResolverKind};
use minecolonies_colony::storage::ItemKey;

fn retain_nbt(tag: &Tag) -> OpaqueNbt {
    match tag {
        Tag::End => OpaqueNbt::End,
        Tag::Byte(v) => OpaqueNbt::Byte(*v),
        Tag::Short(v) => OpaqueNbt::Short(*v),
        Tag::Int(v) => OpaqueNbt::Int(*v),
        Tag::Long(v) => OpaqueNbt::Long(*v),
        Tag::Float(v) => OpaqueNbt::Float(*v),
        Tag::Double(v) => OpaqueNbt::Double(*v),
        Tag::ByteArray(v) => OpaqueNbt::ByteArray(v.clone()),
        Tag::String(v) => OpaqueNbt::String(v.0.clone()),
        Tag::List(v) => OpaqueNbt::List(v.iter().map(retain_nbt).collect()),
        Tag::Compound(v) => OpaqueNbt::Compound(v.iter().map(|(k, v)| (k.0.clone(), retain_nbt(v))).collect()),
        Tag::IntArray(v) => OpaqueNbt::IntArray(v.clone()),
        Tag::LongArray(v) => OpaqueNbt::LongArray(v.clone()),
    }
}

fn restore_nbt(tag: &OpaqueNbt) -> Tag {
    match tag {
        OpaqueNbt::End => Tag::End,
        OpaqueNbt::Byte(v) => Tag::Byte(*v),
        OpaqueNbt::Short(v) => Tag::Short(*v),
        OpaqueNbt::Int(v) => Tag::Int(*v),
        OpaqueNbt::Long(v) => Tag::Long(*v),
        OpaqueNbt::Float(v) => Tag::Float(*v),
        OpaqueNbt::Double(v) => Tag::Double(*v),
        OpaqueNbt::ByteArray(v) => Tag::ByteArray(v.clone()),
        OpaqueNbt::String(v) => {
            let Tag::String(mut value) = Tag::String("".into()) else { unreachable!() };
            value.0 = v.clone();
            Tag::String(value)
        }
        OpaqueNbt::List(v) => Tag::List(v.iter().map(restore_nbt).collect()),
        OpaqueNbt::Compound(v) => Tag::Compound(v.iter().map(|(key, value)| {
            let Tag::String(mut name) = Tag::String("".into()) else { unreachable!() };
            name.0 = key.clone();
            (name, restore_nbt(value))
        }).collect()),
        OpaqueNbt::IntArray(v) => Tag::IntArray(v.clone()),
        OpaqueNbt::LongArray(v) => Tag::LongArray(v.clone()),
    }
}

fn location(wrapper: &Compound) -> Option<[i32; 3]> {
    let data = compound_field(wrapper, "Data").ok()?;
    let Tag::Long(packed) = data.get(&"Pos".into())? else { return None };
    let packed = *packed as u64;
    Some([((packed as i64) >> 38) as i32, ((packed << 52) as i64 >> 52) as i32,
          ((packed << 26) as i64 >> 38) as i32])
}

fn write_location(wrapper: &mut Compound, pos: [i32; 3]) -> Option<()> {
    if !(-33_554_432..=33_554_431).contains(&pos[0])
        || !(-2048..=2047).contains(&pos[1])
        || !(-33_554_432..=33_554_431).contains(&pos[2]) { return None; }
    let Tag::Compound(data) = wrapper.get_mut(&"Data".into())? else { return None };
    let value = (((pos[0] as i64 as u64) & 0x3ff_ffff) << 38)
        | (((pos[2] as i64 as u64) & 0x3ff_ffff) << 12)
        | ((pos[1] as i64 as u64) & 0xfff);
    data.insert("Pos".into(), Tag::Long(value as i64));
    Some(())
}

fn read_delivery_stack(stack: &Compound) -> Option<(ItemKey, u32)> {
    if stack.contains_key(&"tag".into()) || stack.contains_key(&"components".into()) { return None; }
    let Tag::String(id) = stack.get(&"id".into())? else { return None };
    let Tag::Byte(count) = stack.get(&"Count".into())? else { return None };
    Some((ItemKey::new(&id.to_string().ok()?), u32::try_from(*count).ok()?))
}

fn write_delivery_stack(stack: &mut Compound, item: &ItemKey, count: u32) -> Option<()> {
    if item.nbt.is_some() || stack.contains_key(&"tag".into()) || stack.contains_key(&"components".into()) { return None; }
    stack.insert("id".into(), Tag::String(item.id.as_str().into()));
    stack.insert("Count".into(), Tag::Byte(i8::try_from(count).ok()?));
    Some(())
}

fn read_deliveries(data: &Compound) -> Option<Vec<(ItemKey, u32)>> {
    let Tag::List(values) = data.get(&"Deliveries".into())? else { return None };
    values.iter().map(|value| match value {
        Tag::Compound(stack) => read_delivery_stack(stack), _ => None,
    }).collect()
}

fn request_state(value: i32) -> Option<RequestState> {
    Some(match value {
        0 => RequestState::Created, 1 => RequestState::Reported, 2 => RequestState::Assigning,
        3 => RequestState::Assigned, 4 => RequestState::InProgress, 5 => RequestState::Resolved,
        6 => RequestState::FollowupInProgress, 7 => RequestState::Completed,
        8 => RequestState::Overruled, 9 => RequestState::Cancelled, 10 => RequestState::Received,
        11 => RequestState::Finalizing, 12 => RequestState::Failed, _ => return None,
    })
}

/// Import Java's identity and resolver stores without truncating UUIDs.
pub(crate) fn load_request_manager(nbt: &Compound, _world: &dyn RequestWorld) -> Result<RequestManager, &'static str> {
    let source = RequestNbt::read(nbt).ok_or("invalid request manager")?;
    let mut result = RequestManager::default();
    result.java_nbt = Some(retain_nbt(&Tag::Compound(nbt.clone())));
    let resolver_store_id = source.token("RequestResolverIdentitiesStoreId").ok_or("invalid resolver identities token")?;
    let resolver_store = source.store(resolver_store_id)?.ok_or("resolver store missing")?;
    let resolver_store = factory_data(resolver_store, 33, ".StandardRequestResolversIdentitiesDataStore").ok_or("invalid resolver store")?;
    for item in entries(resolver_store)? {
        let Tag::Compound(item) = item else { return Err("invalid resolver entry") };
        let uuid = token_value(compound_field(item, "Token")?).ok_or("invalid resolver token")?;
        let wrapper = compound_field(item, "Resolver")?;
        let kind = match resolver_factory_id(wrapper) {
            Some(15) => ResolverKind::Delivery, Some(16) => ResolverKind::Pickup,
            Some(17) => ResolverKind::Warehouse, Some(18) => ResolverKind::WarehouseConcrete,
            Some(19) => ResolverKind::CraftingRequest { public: false },
            Some(20) => ResolverKind::CraftingRequest { public: true },
            Some(21) => ResolverKind::CraftingProduction { public: false },
            Some(22) => ResolverKind::CraftingProduction { public: true },
            Some(23) => ResolverKind::Building, Some(24) => ResolverKind::Player,
            Some(25) => ResolverKind::Retrying, Some(58) => ResolverKind::Station,
            _ => return Err("unsupported resolver"),
        };
        let data = compound_field(wrapper, "Data")?;
        if token_value(compound_field(data, "Token")?) != Some(uuid) { return Err("resolver token mismatch"); }
        let pos = location(compound_field(data, "Location")?).ok_or("invalid resolver location")?;
        let id = result.import_uuid(uuid).ok_or("token overflow")?;
        result.import_resolver(Resolver { id, kind, location: pos, job: None })?;
    }
    let identity = source.token("RequestIdentitiesStoreId").ok_or("invalid identities token")?;
    let store = source.store(identity)?.ok_or("identity store missing")?;
    let store = factory_data(store, 32, ".StandardRequestIdentitiesDataStore").ok_or("invalid identity store")?;
    for item in entries(store)? {
        let Tag::Compound(item) = item else { return Err("invalid request entry") };
        let uuid = token_value(compound_field(item, "Token")?).ok_or("invalid request token")?;
        let typed = TypedRequestRecord::read(compound_field(item, "Request")?).ok_or("invalid request")?;
        if typed.record.id != uuid { return Err("request token mismatch"); }
        let data = compound_field(&typed.record.original, "Data")?;
        let deliveries = read_deliveries(data).ok_or("unsupported request deliveries")?;
        let requester = factory_data(compound_field(data, "Requester")?, 14, ".BuildingBasedRequester").ok_or("unsupported requester")?;
        let requester = Requester::Building(location(compound_field(requester, "Location")?).ok_or("invalid requester location")?);
        let id = result.import_uuid(uuid).ok_or("token overflow")?;
        let parent = typed.record.parent.map(|v| result.import_uuid(v).ok_or("token overflow")).transpose()?;
        let children = typed.record.children.iter().map(|&v| result.import_uuid(v).ok_or("token overflow")).collect::<Result<Vec<_>, _>>()?;
        let state = request_state(typed.record.state).ok_or("invalid state")?;
        let request = Request { id, requester, request: typed.requested.unwrap_or(Requestable::Opaque), state, parent, children, deliveries };
        if result.requests.insert(id, request).is_some() { return Err("duplicate request"); }
        if let Some(resolver) = source.assigned_resolver(uuid)? {
            let rid = result.import_uuid(resolver).ok_or("token overflow")?;
            if !result.resolvers.iter().any(|entry| entry.id == rid) { return Err("assigned resolver missing"); }
            result.assignments.entry(rid).or_default().push(id);
        }
    }
    if let Some(retrying) = result.retrying_resolver() {
        let uuid = result.imported_tokens.uuid(retrying).ok_or("missing retrying UUID")?;
        let wrapper = source.resolver(uuid)?.ok_or("retrying resolver missing")?;
        let data = factory_data(wrapper, 25, ".StandardRetryingRequestResolver").ok_or("invalid retrying resolver")?;
        let parse = |key: &str| -> Result<std::collections::BTreeMap<u128, i32>, &'static str> {
            let values = match data.get(&key.into()) {
                None => return Ok(std::collections::BTreeMap::new()),
                Some(Tag::List(values)) => values,
                _ => return Err("invalid retrying data"),
            };
            let mut result = std::collections::BTreeMap::new();
            for value in values {
                let Tag::Compound(entry) = value else { return Err("invalid retrying entry") };
                let id = token_value(compound_field(entry, "Token")?).ok_or("invalid retrying token")?;
                let Some(Tag::Int(number)) = entry.get(&"Value".into()) else { return Err("invalid retrying value") };
                if result.insert(id, *number).is_some() { return Err("duplicate retrying token"); }
            }
            Ok(result)
        };
        let tries = parse("Requests")?;
        let delays = parse("Delays")?;
        if tries.keys().ne(delays.keys()) { return Err("mismatched retrying maps"); }
        for (uuid, count) in tries {
            let id = result.imported_tokens.token(uuid).ok_or("retrying request missing")?;
            if !result.requests.contains_key(&id) || result.resolver_for(id) != Some(retrying) {
                return Err("invalid retrying assignment");
            }
            let count = u32::try_from(count).map_err(|_| "invalid retrying count")?;
            result.retrying.insert(id, (count, delays[&uuid]));
        }
    }
    if let Some(player) = result.player_resolver() {
        let uuid = result.imported_tokens.uuid(player).ok_or("missing player UUID")?;
        let wrapper = source.resolver(uuid)?.ok_or("player resolver missing")?;
        let data = factory_data(wrapper, 24, ".StandardPlayerRequestResolver").ok_or("invalid player resolver")?;
        let Some(Tag::List(requests)) = data.get(&"Requests".into()) else { return Err("invalid player requests") };
        for request in requests {
            let Tag::Compound(request) = request else { return Err("invalid player request token") };
            let uuid = token_value(request).ok_or("invalid player request token")?;
            let id = result.requests.keys().find(|&&id| result.imported_tokens.uuid(id) == Some(uuid))
                .copied().ok_or("player request missing")?;
            if result.player_requests.contains(&id) { return Err("duplicate player request"); }
            result.player_requests.push(id);
        }
    }
    Ok(result)
}

/// Apply removals only when the building index can be updated atomically.
fn save_cancelled_requests(
    source: &mut RequestNbt, baseline: &RequestManager, manager: &RequestManager,
) -> Result<(), &'static str> {
    let remaining = manager.requests.keys().map(|&id|
        manager.imported_tokens.uuid(id).ok_or("missing request UUID")
    ).collect::<Result<std::collections::BTreeSet<_>, _>>()?;
    let original = baseline.requests.keys().map(|&id|
        baseline.imported_tokens.uuid(id).ok_or("missing request UUID")
    ).collect::<Result<std::collections::BTreeSet<_>, _>>()?;
    if !remaining.is_subset(&original) { return Err("request creation requires Java indexes"); }
    let removed: std::collections::BTreeSet<_> = original.difference(&remaining).copied().collect();
    if removed.is_empty() { return Ok(()); }
    let stores = compound_field(&source.original, "DataStores")?;
    let stores = factory_data(stores, 40, ".StandardDataStoreManager").ok_or("invalid store manager")?;
    let mut building_stores = Vec::new();
    for entry in entries(stores)? {
        let Tag::Compound(entry) = entry else { return Err("invalid store entry") };
        let value = compound_field(entry, "Value")?;
        if factory_data(value, 37, ".StandardRequestSystemBuildingDataStore").is_some() {
            building_stores.push(token_value(compound_field(entry, "Token")?).ok_or("invalid store token")?);
        }
    }
    let mut groups = Vec::new();
    let mut found = std::collections::BTreeSet::new();
    for store in building_stores {
        for citizen in source.building_citizens(store)? {
            let (mut open, completed) = source.building_requests(store, citizen)?;
            open.extend(completed);
            if !open.iter().any(|id| removed.contains(id)) { continue; }
            // Citizen jobs may have async references outside the request manager.
            if citizen >= 0 { return Err("citizen cancellation requires colony job cleanup"); }
            if open.iter().any(|id| !removed.contains(id) || !found.insert(*id)) {
                return Err("partial or duplicate building request cancellation");
            }
            let mut requester = None;
            for id in open {
                let wrapper = source.request(id)?.ok_or("request missing")?;
                let data = compound_field(wrapper, "Data")?;
                let owner = factory_data(compound_field(data, "Requester")?, 14, ".BuildingBasedRequester")
                    .ok_or("unsupported requester")?;
                let id = token_value(compound_field(owner, "Id")?).ok_or("invalid requester token")?;
                if requester.is_some_and(|previous| previous != id) { return Err("request requester mismatch"); }
                requester = Some(id);
            }
            groups.push((store, citizen, requester.ok_or("requester missing")?));
        }
    }
    if found != removed { return Err("cancelled request missing from building index"); }
    for (store, citizen, requester) in groups {
        source.cancel_supported(store, citizen, requester)?;
    }
    Ok(())
}

/// Merge modeled fields into the original Java manager without discarding extensions.
pub(crate) fn save_request_manager(manager: &RequestManager) -> Result<Compound, &'static str> {
    let Tag::Compound(original) = restore_nbt(manager.java_nbt.as_ref().ok_or("missing Java envelope")?) else { return Err("invalid Java envelope") };
    let empty_colony = Compound::new();
    let mut source = RequestNbt::read(&original).ok_or("invalid request manager")?;
    for (&id, pending) in &manager.pending_java_requests {
        let uuid = manager.imported_tokens.uuid(id).ok_or("missing request UUID")?;
        let request = manager.requests.get(&id).ok_or("pending request missing")?;
        let Tag::Compound(wrapper) = restore_nbt(&pending.request) else { return Err("invalid pending request") };
        let typed = TypedRequestRecord::read(&wrapper).ok_or("invalid pending request")?;
        if typed.record.id != uuid || typed.requested.as_ref() != Some(&request.request) {
            return Err("pending request mismatch");
        }
        let data = compound_field(&wrapper, "Data")?;
        let requester = factory_data(compound_field(data, "Requester")?, 14, ".BuildingBasedRequester")
            .ok_or("unsupported requester")?;
        if request.requester != Requester::Building(location_of_requester(requester).ok_or("invalid requester location")?) {
            return Err("pending requester mismatch");
        }
        let Tag::Compound(request_type) = restore_nbt(&pending.requestable_type) else {
            return Err("invalid requestable type");
        };
        let expected_type = match &request.request {
            Requestable::Stack { minimum: false, .. } => "com.minecolonies.api.colony.requestsystem.requestable.Stack",
            Requestable::Burnable { .. } => "com.minecolonies.api.colony.requestsystem.requestable.Burnable",
            _ => return Err("unsupported new requestable type"),
        };
        let data = factory_data(&request_type, 31, ".TypeToken").ok_or("invalid requestable type")?;
        if !matches!(data.get(&"Value".into()), Some(Tag::String(value)) if value.to_string_lossy() == expected_type) {
            return Err("requestable type mismatch");
        }
        source.register_request(wrapper)?;
        source.index_building_request(pending.building_store, pending.citizen, uuid, &request_type)?;
    }
    let original_baseline = load_request_manager(&source.write(), &ColonyRequestWorld::new(&empty_colony))?;
    for &id in manager.pending_java_requests.keys() {
        let uuid = manager.imported_tokens.uuid(id).ok_or("missing request UUID")?;
        if original_baseline.imported_tokens.uuid(id) != Some(uuid) {
            return Err("pending request token mapping mismatch");
        }
    }
    save_cancelled_requests(&mut source, &original_baseline, manager)?;
    let baseline = load_request_manager(&source.write(), &ColonyRequestWorld::new(&empty_colony))?;
    if manager.queues != baseline.queues
        || manager.crafting_queues != baseline.crafting_queues {
        return Err("resolver changes require Java indexes");
    }
    for resolver in &manager.resolvers {
        if !baseline.resolvers.contains(resolver) { return Err("resolver creation or modification is unsupported"); }
    }
    let removed_resolvers: Vec<_> = baseline.resolvers.iter()
        .filter(|resolver| !manager.resolvers.contains(resolver)).collect();
    let mut expected_types = baseline.type_assignments.clone();
    for ids in expected_types.values_mut() {
        ids.retain(|id| !removed_resolvers.iter().any(|resolver| resolver.id == *id));
    }
    expected_types.retain(|_, ids| !ids.is_empty());
    let mut actual_types = manager.type_assignments.clone();
    actual_types.retain(|_, ids| !ids.is_empty());
    if expected_types != actual_types { return Err("unsupported resolver type assignments"); }
    if removed_resolvers.iter().any(|resolver| matches!(resolver.kind, ResolverKind::Player | ResolverKind::Retrying)) {
        return Err("cannot remove system resolver");
    }
    for request in manager.requests.values() {
        let uuid = manager.imported_tokens.uuid(request.id).ok_or("missing request UUID")?;
        source.assigned_resolver(uuid)?;
        let wrapper = source.request(uuid)?.ok_or("request missing")?;
        let data = compound_field(wrapper, "Data")?;
        let requester = factory_data(compound_field(data, "Requester")?, 14, ".BuildingBasedRequester").ok_or("unsupported requester")?;
        let pos = location(compound_field(requester, "Location")?).ok_or("invalid requester location")?;
        if request.requester != Requester::Building(pos) { return Err("requester changes are unsupported"); }
    }
    let identity = source.token("RequestIdentitiesStoreId").ok_or("invalid identities token")?;
    let store = source.store_mut(identity)?;
    let store = factory_data_mut(store, 32, ".StandardRequestIdentitiesDataStore").ok_or("invalid identities store")?;
    let Some(Tag::List(items)) = store.get_mut(&"List".into()) else { return Err("invalid request list") };
    if items.len() != manager.requests.len() { return Err("request creation or removal requires Java indexes"); }
    for item in items {
        let Tag::Compound(item) = item else { return Err("invalid request entry") };
        let uuid = token_value(compound_field(item, "Token")?).ok_or("invalid request token")?;
        let request = manager.requests.values().find(|r| manager.imported_tokens.uuid(r.id) == Some(uuid)).ok_or("request missing")?;
        let mut typed = TypedRequestRecord::read(compound_field(item, "Request")?).ok_or("invalid request")?;
        typed.record.state = request.state as i32;
        typed.record.parent = request.parent.map(|id| manager.imported_tokens.uuid(id).ok_or("missing parent UUID")).transpose()?;
        typed.record.children = request.children.iter().map(|&id| manager.imported_tokens.uuid(id).ok_or("missing child UUID")).collect::<Result<Vec<_>, _>>()?;
        if matches!(request.request, Requestable::Opaque) {
            if typed.requested.is_some() { return Err("request type changes are unsupported"); }
        } else {
            typed.requested = Some(request.request.clone());
        }
        let mut saved = typed.write().ok_or("unsupported request update")?;
        let Some(Tag::Compound(data)) = saved.get_mut(&"Data".into()) else { return Err("invalid request") };
        let original = read_deliveries(data).ok_or("unsupported request deliveries")?;
        if original != request.deliveries {
            let Some(Tag::List(old)) = data.get(&"Deliveries".into()) else { return Err("invalid deliveries") };
            let mut remaining = old.clone();
            let mut stacks = Vec::with_capacity(request.deliveries.len());
            for (key, count) in &request.deliveries {
                let index = remaining.iter().position(|entry| match entry {
                    Tag::Compound(stack) => read_delivery_stack(stack).is_some_and(|(item, _)| item == *key),
                    _ => false,
                });
                let mut stack = match index.map(|i| remaining.remove(i)) {
                    Some(Tag::Compound(stack)) => stack,
                    _ => Compound::new(),
                };
                write_delivery_stack(&mut stack, key, *count).ok_or("unsupported delivery stack")?;
                stacks.push(Tag::Compound(stack));
            }
            data.insert("Deliveries".into(), Tag::List(stacks));
        }
        item.insert("Request".into(), Tag::Compound(saved));
    }
    if manager.assignments != baseline.assignments {
        let mut seen = std::collections::BTreeSet::new();
        for (&resolver, requests) in &manager.assignments {
            if !manager.resolvers.iter().any(|value| value.id == resolver) {
                return Err("assigned resolver missing");
            }
            for request in requests {
                if !manager.requests.contains_key(request) || !seen.insert(*request) {
                    return Err("invalid or duplicate request assignment");
                }
            }
        }
        let id = source.token("RequestResolverAssignmentsStoreId").ok_or("invalid assignments token")?;
        let store = source.store_mut(id)?;
        let store = factory_data_mut(store, 35, ".StandardRequestResolverRequestAssignmentDataStore")
            .ok_or("invalid assignments store")?;
        let Some(Tag::List(entries)) = store.get_mut(&"List".into()) else { return Err("invalid assignments") };
        let mut old_resolvers = std::collections::BTreeSet::new();
        for entry in entries.iter() {
            let Tag::Compound(entry) = entry else { return Err("invalid assignment entry") };
            let resolver = token_value(compound_field(entry, "Token")?).ok_or("invalid resolver token")?;
            if !old_resolvers.insert(resolver) { return Err("duplicate resolver assignment"); }
            let Some(Tag::List(requests)) = entry.get(&"List".into()) else { return Err("invalid assignments") };
            for request in requests {
                let Tag::Compound(request) = request else { return Err("invalid assigned token") };
                let uuid = token_value(request).ok_or("invalid assigned token")?;
                if !manager.requests.keys().any(|&id| manager.imported_tokens.uuid(id) == Some(uuid)) {
                    return Err("orphan request assignment");
                }
            }
        }
        let mut old = std::mem::take(entries);
        for (&resolver, requests) in &manager.assignments {
            let uuid = manager.imported_tokens.uuid(resolver).ok_or("missing resolver UUID")?;
            let index = old.iter().position(|entry| match entry {
                Tag::Compound(entry) => compound_field(entry, "Token").ok().and_then(token_value) == Some(uuid),
                _ => false,
            });
            let mut entry = match index.map(|index| old.remove(index)) {
                Some(Tag::Compound(value)) => value,
                _ => [("Token".into(), serialized_token(uuid))].into(),
            };
            let mut previous = match entry.remove(&"List".into()) {
                Some(Tag::List(values)) => values, None => Vec::new(), _ => return Err("invalid assignments"),
            };
            let mut tokens = Vec::with_capacity(requests.len());
            for &request in requests {
                let id = manager.imported_tokens.uuid(request).ok_or("missing request UUID")?;
                let index = previous.iter().position(|value| match value {
                    Tag::Compound(value) => token_value(value) == Some(id), _ => false,
                });
                tokens.push(index.map(|index| previous.remove(index)).unwrap_or_else(|| serialized_token(id)));
            }
            entry.insert("List".into(), Tag::List(tokens));
            entries.push(Tag::Compound(entry));
        }
        // Keep entry extensions even when the last request is unassigned.
        for entry in old {
            let Tag::Compound(mut value) = entry else { return Err("invalid assignment entry") };
            token_value(compound_field(&value, "Token")?).ok_or("invalid resolver token")?;
            if !matches!(value.get(&"List".into()), Some(Tag::List(_))) { return Err("invalid assignments"); }
            value.insert("List".into(), Tag::List(Vec::new()));
            entries.push(Tag::Compound(value));
        }
    }
    if manager.retrying != baseline.retrying {
        let retrying = manager.retrying_resolver().ok_or("retrying resolver missing")?;
        let uuid = manager.imported_tokens.uuid(retrying).ok_or("missing retrying UUID")?;
        for (&id, &(count, _)) in &manager.retrying {
            if !manager.requests.contains_key(&id) || manager.resolver_for(id) != Some(retrying)
                || i32::try_from(count).is_err() {
                return Err("invalid retrying request");
            }
        }
        let store_id = source.token("RequestResolverIdentitiesStoreId").ok_or("invalid resolver identities token")?;
        let store = source.store_mut(store_id)?;
        let store = factory_data_mut(store, 33, ".StandardRequestResolversIdentitiesDataStore")
            .ok_or("invalid resolver identities")?;
        let Some(Tag::List(entries)) = store.get_mut(&"List".into()) else { return Err("invalid resolver identities") };
        let entry = entries.iter_mut().find_map(|entry| match entry {
            Tag::Compound(entry) if compound_field(entry, "Token").ok().and_then(token_value) == Some(uuid) => Some(entry),
            _ => None,
        }).ok_or("retrying resolver missing")?;
        let Some(Tag::Compound(wrapper)) = entry.get_mut(&"Resolver".into()) else { return Err("invalid resolver") };
        let data = factory_data_mut(wrapper, 25, ".StandardRetryingRequestResolver").ok_or("invalid retrying resolver")?;
        for key in ["Requests", "Delays"] {
            let mut previous = match data.remove(&key.into()) {
                Some(Tag::List(values)) => values, None => Vec::new(), _ => return Err("invalid retrying data"),
            };
            let mut updated = Vec::with_capacity(manager.retrying.len());
            for (&id, &(count, delay)) in &manager.retrying {
                let uuid = manager.imported_tokens.uuid(id).ok_or("missing request UUID")?;
                let index = previous.iter().position(|entry| match entry {
                    Tag::Compound(entry) => compound_field(entry, "Token").ok().and_then(token_value) == Some(uuid),
                    _ => false,
                });
                let mut entry = match index.map(|index| previous.remove(index)) {
                    Some(Tag::Compound(entry)) => entry,
                    _ => [("Token".into(), serialized_token(uuid))].into(),
                };
                entry.insert("Value".into(), Tag::Int(if key == "Requests" { count as i32 } else { delay }));
                updated.push(Tag::Compound(entry));
            }
            data.insert(key.into(), Tag::List(updated));
        }
    }
    if manager.player_requests != baseline.player_requests {
        let player = manager.player_resolver().ok_or("player resolver missing")?;
        let uuid = manager.imported_tokens.uuid(player).ok_or("missing player UUID")?;
        let mut seen = std::collections::BTreeSet::new();
        for &id in &manager.player_requests {
            if !manager.requests.contains_key(&id) || manager.resolver_for(id) != Some(player) || !seen.insert(id) {
                return Err("invalid player request");
            }
        }
        let id = source.token("RequestResolverIdentitiesStoreId").ok_or("invalid resolver identities token")?;
        let store = source.store_mut(id)?;
        let store = factory_data_mut(store, 33, ".StandardRequestResolversIdentitiesDataStore")
            .ok_or("invalid resolver identities")?;
        let Some(Tag::List(entries)) = store.get_mut(&"List".into()) else { return Err("invalid resolver identities") };
        let entry = entries.iter_mut().find_map(|entry| match entry {
            Tag::Compound(entry) if compound_field(entry, "Token").ok().and_then(token_value) == Some(uuid) => Some(entry),
            _ => None,
        }).ok_or("player resolver missing")?;
        let Some(Tag::Compound(wrapper)) = entry.get_mut(&"Resolver".into()) else { return Err("invalid resolver") };
        let data = factory_data_mut(wrapper, 24, ".StandardPlayerRequestResolver").ok_or("invalid player resolver")?;
        let Some(Tag::List(values)) = data.get_mut(&"Requests".into()) else { return Err("invalid player requests") };
        let mut original = std::mem::take(values);
        for &id in &manager.player_requests {
            let uuid = manager.imported_tokens.uuid(id).ok_or("missing request UUID")?;
            let index = original.iter().position(|value| match value {
                Tag::Compound(value) => token_value(value) == Some(uuid), _ => false,
            });
            values.push(index.map(|index| original.remove(index)).unwrap_or_else(|| serialized_token(uuid)));
        }
    }
    if !removed_resolvers.is_empty() {
        let removed = removed_resolvers.iter().map(|resolver|
            baseline.imported_tokens.uuid(resolver.id).ok_or("missing resolver UUID")
        ).collect::<Result<std::collections::BTreeSet<_>, _>>()?;
        let id = source.token("ProviderAssignmentsStoreId").ok_or("invalid provider token")?;
        let store = source.store(id)?.ok_or("provider store missing")?;
        let store = factory_data(store, 34, ".StandardProviderRequestResolverAssignmentDataStore")
            .ok_or("invalid provider store")?;
        let mut owners = Vec::new();
        let mut found = std::collections::BTreeSet::new();
        for entry in entries(store)? {
            let Tag::Compound(entry) = entry else { return Err("invalid provider entry") };
            let owner = token_value(compound_field(entry, "Token")?).ok_or("invalid provider token")?;
            let Some(Tag::List(values)) = entry.get(&"List".into()) else { return Err("invalid provider resolvers") };
            let ids = values.iter().map(|value| match value {
                Tag::Compound(value) => token_value(value).ok_or("invalid resolver token"),
                _ => Err("invalid resolver token"),
            }).collect::<Result<Vec<_>, _>>()?;
            if !ids.iter().any(|id| removed.contains(id)) { continue; }
            if ids.iter().any(|id| !removed.contains(id) || !found.insert(*id)) {
                return Err("partial or duplicate provider removal");
            }
            owners.push(owner);
        }
        if found != removed { return Err("removed resolver missing from provider index"); }
        for owner in owners { source.remove_provider(owner)?; }
    }
    Ok(source.write())
}

/// Read-only view of persisted colony data available to the request model.
pub(crate) struct ColonyRequestWorld<'a> {
    colony: &'a Compound,
}

impl<'a> ColonyRequestWorld<'a> {
    pub(crate) fn new(colony: &'a Compound) -> Self { Self { colony } }

    /// Resolve both Java identities; the requester's UUID is not the building
    /// datastore UUID. Refuse ambiguous positions or mismatched requester data.
    pub(crate) fn request_owner(&self, pos: [i32; 3]) -> Result<(u128, Compound), &'static str> {
        let manager = compound_field(self.colony, "buildingManager")?;
        let Some(Tag::List(buildings)) = manager.get(&"buildings".into()) else {
            return Err("invalid buildings");
        };
        let mut found = None;
        for entry in buildings {
            let Tag::Compound(building) = entry else { return Err("invalid building") };
            let location = compound_field(building, "location")?;
            let mut coordinates = [0; 3];
            for (index, key) in ["x", "y", "z"].iter().enumerate() {
                let Some(Tag::Int(value)) = location.get(&(*key).into()) else {
                    return Err("invalid building location");
                };
                coordinates[index] = *value;
            }
            if coordinates != pos { continue; }
            if found.is_some() { return Err("duplicate building location"); }
            let datastore = token_value(compound_field(building, "DataStoreToken")?)
                .ok_or("invalid building datastore token")?;
            let requester = compound_field(building, "Requestor")?;
            let data = factory_data(requester, 14, ".BuildingBasedRequester")
                .ok_or("invalid building requester")?;
            token_value(compound_field(data, "Id")?).ok_or("invalid requester token")?;
            if location_of_requester(data) != Some(pos) { return Err("requester location mismatch"); }
            found = Some((datastore, requester.clone()));
        }
        found.ok_or("building missing")
    }

    fn building(&self, pos: [i32; 3]) -> Option<&Compound> {
        let manager = compound_field(self.colony, "buildingManager").ok()?;
        let Tag::List(buildings) = manager.get(&"buildings".into())? else { return None };
        buildings.iter().find_map(|entry| {
            let Tag::Compound(building) = entry else { return None };
            let location = compound_field(building, "location").ok()?;
            let same = ["x", "y", "z"].iter().zip(pos).all(|(key, value)|
                location.get(&(*key).into()) == Some(&Tag::Int(value)));
            same.then_some(building)
        })
    }
}

fn location_of_requester(requester: &Compound) -> Option<[i32; 3]> {
    location(compound_field(requester, "Location").ok()?)
}

/// Prepare a synchronous building request without mutating the cached model
/// on failure. The caller must commit through ColonyManager::update_requests.
pub(crate) fn prepare_building_request(
    manager: &mut RequestManager, colony: &Compound, pos: [i32; 3], citizen: i32,
    requested: Requestable, random: &mut mod_api::LegacyRandom,
) -> Result<minecolonies_colony::requests::Token, &'static str> {
    if citizen <= 0 { return Err("invalid citizen id"); }
    let (store, requester) = ColonyRequestWorld::new(colony).request_owner(pos)?;
    let (factory_id, class, payload): (i16, &str, Compound) = match &requested {
        Requestable::Burnable { count } if *count > 0 => (
            13, "com.minecolonies.api.colony.requestsystem.requestable.Burnable",
            [("Count".into(), Tag::Int(i32::try_from(*count).map_err(|_| "invalid count")?))].into(),
        ),
        Requestable::Stack { item, match_nbt, count, min_count, building_ok, minimum: false }
            if item.nbt.is_none() && !item.id.is_empty() && *count > 0 && *min_count > 0 && min_count <= count => (
                5, "com.minecolonies.api.colony.requestsystem.requestable.Stack",
                [
                    ("Stack".into(), Tag::Compound([
                        ("id".into(), Tag::String(item.id.as_str().into())), ("Count".into(), Tag::Byte(1)),
                    ].into())),
                    ("MatchMeta".into(), Tag::Byte(0)), ("MatchNBT".into(), Tag::Byte(i8::from(*match_nbt))),
                    ("BuildingRes".into(), Tag::Byte(i8::from(*building_ok))),
                    ("Count".into(), Tag::Int(i32::try_from(*count).map_err(|_| "invalid count")?)),
                    ("MinCount".into(), Tag::Int(i32::try_from(*min_count).map_err(|_| "invalid count")?)),
                ].into(),
            ),
        _ => return Err("unsupported requestable"),
    };
    let uuid = (0..8).map(|_| new_token(random))
        .find(|id| !contains_token(colony, *id) && manager.imported_tokens.token(*id).is_none())
        .ok_or("could not allocate request UUID")?;
    let wrapper: Compound = [
        ("NType".into(), Tag::Short(factory_id)),
        ("Data".into(), Tag::Compound([
            ("Token".into(), serialized_token(uuid)), ("State".into(), Tag::Int(0)),
            ("Requester".into(), Tag::Compound(requester)), ("Requested".into(), Tag::Compound(payload)),
            ("Children".into(), Tag::List(vec![])), ("Deliveries".into(), Tag::List(vec![])),
        ].into())),
    ].into();
    let ty = Tag::Compound([
        ("NType".into(), Tag::Short(31)),
        ("Data".into(), Tag::Compound([("Value".into(), Tag::String(class.into()))].into())),
    ].into());
    let mut staged = manager.clone();
    let id = staged.create(Requester::Building(pos), requested);
    if !staged.imported_tokens.associate(id, uuid) { return Err("duplicate request UUID"); }
    staged.pending_java_requests.insert(id, minecolonies_colony::requests::PendingJavaRequest {
        building_store: store, citizen, request: retain_nbt(&Tag::Compound(wrapper)), requestable_type: retain_nbt(&ty),
    });
    *manager = staged;
    Ok(id)
}

impl ItemInfo for ColonyRequestWorld<'_> {
    // TODO(Port) group 5: query live item tags, fuel, food and tool registries.
    fn in_tag(&self, _: &ItemKey, _: &str) -> bool { false }
    fn is_fuel(&self, _: &ItemKey) -> bool { false }
    fn nutrition(&self, _: &ItemKey) -> Option<i32> { None }
    fn is_cookable(&self, _: &ItemKey) -> bool { false }
    fn tool_level(&self, _: &ItemKey, _: &str) -> Option<i32> { None }
}

fn inventory_bonus(effect: Option<f64>) -> u32 {
    effect.map_or(0, |effect| (effect as i32).max(0) as u32)
}

impl RequestWorld for ColonyRequestWorld<'_> {
    fn items(&self) -> &dyn ItemInfo { self }
    fn inventory_bonus(&self) -> u32 {
        // TODO(Port) group 5: RequestWorld cannot report missing/corrupt research
        // data; its caller must avoid assignment until the snapshot is available.
        inventory_bonus(crate::research_runtime::effect_strength(self.colony, "minecolonies:effects/citizeninvslotsaddition"))
    }
    // TODO(Port) group 5: inspect loaded building and warehouse inventories.
    fn building_stacks(&self, _: [i32; 3]) -> Vec<(ItemKey, u32)> { Vec::new() }
    fn warehouse_stacks(&self, _: [i32; 3]) -> Vec<(ItemKey, u32, [i32; 3])> { Vec::new() }
    fn is_warehouse(&self, pos: [i32; 3]) -> bool {
        self.building(pos).and_then(|building| match building.get(&"type".into()) {
            Some(Tag::String(value)) => Some(value.to_string_lossy() == "minecolonies:warehouse"),
            _ => None,
        }).unwrap_or(false)
    }
    // TODO(Port) group 5: inspect live courier assignments and loaded chunks.
    fn has_couriers(&self, _: [i32; 3]) -> bool { false }
    fn is_loaded(&self, _: [i32; 3]) -> bool { false }
    fn building_level(&self, pos: [i32; 3]) -> i32 {
        self.building(pos).and_then(|building| match building.get(&"level".into()) {
            Some(Tag::Int(value)) => Some(*value), _ => None,
        }).unwrap_or(0)
    }
}

const TOKEN_FIELDS: &[&str] = &[
    "RequestIdentitiesStoreId", "RequestResolverIdentitiesStoreId",
    "ProviderAssignmentsStoreId", "RequestResolverAssignmentsStoreId",
    "RequestableTypeAssignmentsStoreId", "PlayerRequestResolverId", "RetryingRequestResolverId",
];

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct RequestNbt {
    original: Compound,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum JobStoreKind { Crafter, Delivery }

impl JobStoreKind {
    fn metadata(self) -> (i16, &'static str, &'static str) {
        match self {
            Self::Crafter => (39, ".StandardRequestSystemCrafterJobDataStore", "AssignedList"),
            Self::Delivery => (38, ".StandardRequestSystemDeliveryManJobDataStore", "OngoingList"),
        }
    }
}

/// Apply Java job-removal failure transitions to a staged request manager.
/// Persist the manager and remove its job store together with the citizen update.
pub(crate) fn fail_job_requests(
    source: &RequestNbt, manager: &mut RequestManager, world: &dyn RequestWorld,
    store_id: u128, kind: JobStoreKind,
) -> Result<(), &'static str> {
    let store = source.store(store_id)?.ok_or("job store missing")?;
    let (factory, suffix, secondary) = kind.metadata();
    let data = factory_data(store, factory, suffix).ok_or("invalid job store")?;
    if token_value(compound_field(data, "Token")?) != Some(store_id) {
        return Err("job store token mismatch");
    }
    let mut ids = Vec::new();
    let keys: &[&str] = match kind {
        JobStoreKind::Crafter => &["List", secondary],
        JobStoreKind::Delivery => &["List"],
    };
    for key in keys {
        let Some(Tag::List(values)) = data.get(&(*key).into()) else { return Err("invalid job request list") };
        for value in values {
            let Tag::Compound(value) = value else { return Err("invalid job request token") };
            let uuid = token_value(value).ok_or("invalid job request token")?;
            if !ids.contains(&uuid) { ids.push(uuid); }
        }
    }
    let mut next = manager.clone();
    for uuid in ids {
        let id = next.requests.keys().find(|&&id| next.imported_tokens.uuid(id) == Some(uuid)).copied();
        match id {
            Some(id) => next.update_state(world, id, RequestState::Failed),
            None if kind == JobStoreKind::Delivery => {}
            None => return Err("assigned crafter request missing"),
        }
    }
    *manager = next;
    Ok(())
}

/// Clear a job's queues only after all referenced requests have been removed.
pub(crate) fn clear_finished_job_requests(
    colony: &mut Compound, store_id: u128, kind: JobStoreKind,
) -> Result<(), &'static str> {
    let Some(Tag::Compound(saved)) = colony.get(&"requestManager".into()) else { return Err("request manager missing") };
    let mut source = RequestNbt::read(saved).ok_or("invalid request manager")?;
    let store = source.store(store_id)?.ok_or("job store missing")?;
    let (factory, suffix, secondary) = kind.metadata();
    let data = factory_data(store, factory, suffix).ok_or("invalid job store")?;
    if token_value(compound_field(data, "Token")?) != Some(store_id) { return Err("job store token mismatch"); }
    for key in ["List", secondary] {
        let Some(Tag::List(values)) = data.get(&key.into()) else { return Err("invalid job request list") };
        for value in values {
            let Tag::Compound(value) = value else { return Err("invalid job request token") };
            let id = token_value(value).ok_or("invalid job request token")?;
            if source.request(id)?.is_some() { return Err("job request still active"); }
        }
    }
    let store = source.store_mut(store_id)?;
    let data = factory_data_mut(store, factory, suffix).ok_or("invalid job store")?;
    for key in ["List", secondary] { data.insert(key.into(), Tag::List(vec![])); }
    colony.insert("requestManager".into(), Tag::Compound(source.write()));
    Ok(())
}

pub(crate) fn job_has_requests(
    colony: &Compound, store_id: u128, kind: JobStoreKind,
) -> Result<bool, &'static str> {
    let Some(Tag::Compound(saved)) = colony.get(&"requestManager".into()) else { return Err("request manager missing") };
    let source = RequestNbt::read(saved).ok_or("invalid request manager")?;
    let store = source.store(store_id)?.ok_or("job store missing")?;
    let (factory, suffix, secondary) = kind.metadata();
    let data = factory_data(store, factory, suffix).ok_or("invalid job store")?;
    if token_value(compound_field(data, "Token")?) != Some(store_id) { return Err("job store token mismatch"); }
    let mut active = false;
    for key in ["List", secondary] {
        let Some(Tag::List(values)) = data.get(&key.into()) else { return Err("invalid job request list") };
        active |= !values.is_empty();
    }
    Ok(active)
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

    /// Update common fields while retaining original token wrappers and unknown data.
    pub fn write(&self) -> Option<Compound> {
        if !(0..=12).contains(&self.state) { return None; }
        let mut wrapper = self.original.clone();
        let Tag::Compound(data) = wrapper.get_mut(&"Data".into())? else { return None };
        let existing_token = |field: Option<&Tag>, id: u128| match field {
            Some(Tag::Compound(value)) if token_value(value) == Some(id) => Tag::Compound(value.clone()),
            _ => serialized_token(id),
        };
        let token = existing_token(data.get(&"Token".into()), self.id);
        data.insert("Token".into(), token);
        data.insert("State".into(), Tag::Int(self.state));
        match self.parent {
            Some(parent) => {
                let token = existing_token(data.get(&"Parent".into()), parent);
                data.insert("Parent".into(), token);
            }
            None => { data.remove(&"Parent".into()); }
        }
        let Tag::List(old_children) = data.get(&"Children".into())? else { return None };
        let children = self.children.iter().map(|id| {
            let original = old_children.iter().find(|tag| match tag {
                Tag::Compound(value) => token_value(value) == Some(*id),
                _ => false,
            });
            existing_token(original, *id)
        }).collect();
        data.insert("Children".into(), Tag::List(children));
        Some(wrapper)
    }
}

/// A typed request payload together with the original Java envelope.
/// Unknown factories and payloads that the model cannot represent stay opaque.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TypedRequestRecord {
    pub record: RequestRecord,
    pub requested: Option<Requestable>,
}

impl TypedRequestRecord {
    pub fn read(wrapper: &Compound) -> Option<Self> {
        let record = RequestRecord::read(wrapper)?;
        let data = compound_field(wrapper, "Data").ok()?;
        let requested = compound_field(data, "Requested").ok()?;
        let factory = match (wrapper.get(&"NType".into()), wrapper.get(&"Type".into())) {
            (Some(Tag::Short(id)), _) => Some(*id),
            (None, Some(Tag::String(name))) if name.to_string_lossy().ends_with("ToolRequest") => Some(10),
            (None, Some(Tag::String(name))) if name.to_string_lossy().ends_with("BurnableRequest") => Some(13),
            (None, Some(Tag::String(name))) if name.to_string_lossy().ends_with("ItemTagRequest") => Some(7),
            (None, Some(Tag::String(name))) if name.to_string_lossy().ends_with("DeliveryRequest") => Some(8),
            (None, Some(Tag::String(name))) if name.to_string_lossy().ends_with("PickupRequest") => Some(9),
            (None, Some(Tag::String(name))) if name.to_string_lossy().ends_with("ItemStackRequest") => Some(5),
            (None, Some(Tag::String(name))) if name.to_string_lossy().ends_with("FoodRequest") => Some(11),
            _ => None,
        };
        let integer = |key: &str| match requested.get(&key.into()) {
            Some(Tag::Int(n)) => Some(*n), _ => None,
        };
        let typed = match factory {
            Some(8) => (|| {
                let start = location(compound_field(requested, "Start").ok()?)?;
                let target = location(compound_field(requested, "Target").ok()?)?;
                let (item, count) = read_delivery_stack(compound_field(requested, "Stack").ok()?)?;
                let priority = factory_data(compound_field(requested, "Priority").ok()?, 30, ".Integer")?;
                let Tag::Int(priority) = priority.get(&"Value".into())? else { return None };
                Some(Requestable::Delivery { start, target, item, count, priority: *priority })
            })(),
            Some(10) => (|| {
                let Tag::String(class) = requested.get(&"Type".into())? else { return None };
                Some(Requestable::Tool {
                    class: class.to_string_lossy(),
                    min_level: integer("MinLevel")?,
                    max_level: integer("MaxLevel")?,
                })
            })(),
            Some(13) => integer("Count").and_then(|count| u32::try_from(count).ok())
                .map(|count| Requestable::Burnable { count }),
            Some(7) => (|| {
                let Tag::String(tag) = requested.get(&"Tag".into())? else { return None };
                let count = integer("Count").or_else(|| integer("size"))?;
                let minimum = if integer("Count").is_some() { integer("MinCount")? } else { count };
                Some(Requestable::Tag { tag: tag.to_string_lossy(), count: u32::try_from(count).ok()?, min_count: u32::try_from(minimum).ok()? })
            })(),
            Some(9) => (|| {
                let priority = factory_data(compound_field(requested, "Priority").ok()?, 30, ".Integer")?;
                let Tag::Int(priority) = priority.get(&"Value".into())? else { return None };
                Some(Requestable::Pickup { priority: *priority })
            })(),
            Some(5) => (|| {
                let stack = compound_field(requested, "Stack").ok()?;
                let Tag::String(id) = stack.get(&"id".into())? else { return None };
                // Nontrivial item metadata and damage matching need a richer ItemKey.
                if stack.contains_key(&"tag".into()) || stack.contains_key(&"components".into())
                    || matches!(requested.get(&"MatchMeta".into()), Some(Tag::Byte(v)) if *v != 0) { return None; }
                let flag = |key: &str, default: bool| match requested.get(&key.into()) {
                    Some(Tag::Byte(value)) => Some(*value != 0), None => Some(default), _ => None,
                };
                let count = integer("Count").or_else(|| integer("size"))?;
                let min_count = if integer("Count").is_some() { integer("MinCount")? } else { count };
                Some(Requestable::Stack {
                    item: ItemKey::new(&id.to_string_lossy()),
                    match_nbt: flag("MatchNBT", false)?, building_ok: flag("BuildingRes", true)?,
                    count: u32::try_from(count).ok()?, min_count: u32::try_from(min_count).ok()?, minimum: false,
                })
            })(),
            Some(11) => (|| {
                let exclusion = match requested.get(&"Exclusion".into()) {
                    None => Vec::new(),
                    Some(Tag::List(items)) => items.iter().map(|entry| {
                        let Tag::Compound(stack) = entry else { return None };
                        if stack.contains_key(&"tag".into()) || stack.contains_key(&"components".into()) { return None; }
                        let Tag::String(id) = stack.get(&"id".into())? else { return None };
                        Some(ItemKey::new(&id.to_string_lossy()))
                    }).collect::<Option<Vec<_>>>()?,
                    _ => return None,
                };
                Some(Requestable::Food { count: u32::try_from(integer("Count")?).ok()?, exclude: exclusion, min_nutrition: integer("MinNutrition")? })
            })(),
            _ => None,
        };
        Some(Self { record, requested: typed })
    }

    pub fn write(&self) -> Option<Compound> {
        let mut wrapper = self.record.write()?;
        if let Some(request) = &self.requested {
            let original_type = Self::read(&wrapper)?.requested?;
            if std::mem::discriminant(&original_type) != std::mem::discriminant(request) { return None; }
            if &original_type == request { return Some(wrapper); }
            let Tag::Compound(data) = wrapper.get_mut(&"Data".into())? else { return None };
            let Tag::Compound(requested) = data.get_mut(&"Requested".into())? else { return None };
            match request {
                Requestable::Delivery { start, target, item, count, priority } => {
                    let Tag::Compound(from) = requested.get_mut(&"Start".into())? else { return None };
                    write_location(from, *start)?;
                    let Tag::Compound(to) = requested.get_mut(&"Target".into())? else { return None };
                    write_location(to, *target)?;
                    let Tag::Compound(stack) = requested.get_mut(&"Stack".into())? else { return None };
                    write_delivery_stack(stack, item, *count)?;
                    let Tag::Compound(wrapper) = requested.get_mut(&"Priority".into())? else { return None };
                    factory_data_mut(wrapper, 30, ".Integer")?.insert("Value".into(), Tag::Int(*priority));
                }
                Requestable::Tool { class, min_level, max_level } => {
                    requested.insert("Type".into(), Tag::String(class.as_str().into()));
                    requested.insert("MinLevel".into(), Tag::Int(*min_level));
                    requested.insert("MaxLevel".into(), Tag::Int(*max_level));
                }
                Requestable::Burnable { count } => {
                    requested.insert("Count".into(), Tag::Int(i32::try_from(*count).ok()?));
                }
                Requestable::Tag { tag, count, min_count } => {
                    requested.insert("Tag".into(), Tag::String(tag.as_str().into()));
                    if requested.contains_key(&"Count".into()) || count != min_count {
                        requested.insert("Count".into(), Tag::Int(i32::try_from(*count).ok()?));
                        requested.insert("MinCount".into(), Tag::Int(i32::try_from(*min_count).ok()?));
                    } else {
                        requested.insert("size".into(), Tag::Int(i32::try_from(*count).ok()?));
                    }
                }
                Requestable::Pickup { priority } => {
                    let Tag::Compound(wrapper) = requested.get_mut(&"Priority".into())? else { return None };
                    let value = factory_data_mut(wrapper, 30, ".Integer")?;
                    value.insert("Value".into(), Tag::Int(*priority));
                }
                Requestable::Stack { item, match_nbt, count, min_count, building_ok, minimum } => {
                    if *minimum || item.nbt.is_some() { return None; }
                    let Tag::Compound(stack) = requested.get_mut(&"Stack".into())? else { return None };
                    stack.insert("id".into(), Tag::String(item.id.as_str().into()));
                    requested.insert("MatchNBT".into(), Tag::Byte(i8::from(*match_nbt)));
                    requested.insert("BuildingRes".into(), Tag::Byte(i8::from(*building_ok)));
                    requested.insert("Count".into(), Tag::Int(i32::try_from(*count).ok()?));
                    requested.insert("MinCount".into(), Tag::Int(i32::try_from(*min_count).ok()?));
                }
                Requestable::Food { count, exclude, min_nutrition } => {
                    let Requestable::Food { exclude: original, .. } = original_type else { return None };
                    // Do not discard opaque item-stack fields when editing the exclusion list.
                    if *exclude != original { return None; }
                    requested.insert("Count".into(), Tag::Int(i32::try_from(*count).ok()?));
                    requested.insert("MinNutrition".into(), Tag::Int(*min_nutrition));
                }
                _ => return None,
            }
        }
        Some(wrapper)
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

/// Java resolver factories, including the legacy named factory envelope.
/// TODO(Port): registration here identifies a factory only; worker, courier,
/// station and other AI-dependent callbacks still require their runtime.
const RESOLVER_FACTORIES: &[(i16, &str)] = &[
    (15, ".DeliveryRequestResolver"),
    (16, ".PickupRequestResolver"),
    (17, ".WarehouseRequestResolver"),
    (18, ".WarehouseConcreteRequestResolver"),
    (19, ".PrivateWorkerCraftingRequestResolver"),
    (20, ".PublicWorkerCraftingRequestResolver"),
    (21, ".PrivateWorkerCraftingProductionResolver"),
    (22, ".PublicWorkerCraftingProductionResolver"),
    (23, ".BuildingRequestResolver"),
    (24, ".StandardPlayerRequestResolver"),
    (25, ".StandardRetryingRequestResolver"),
    (58, ".StationRequestResolver"),
];

fn resolver_factory_id(wrapper: &Compound) -> Option<i16> {
    RESOLVER_FACTORIES.iter()
        .find_map(|&(id, suffix)| factory_data(wrapper, id, suffix).map(|_| id))
}

fn token_value(wrapper: &Compound) -> Option<u128> {
    let data = factory_data(wrapper, 0, ".StandardToken")?;
    let (Some(Tag::Long(msb)), Some(Tag::Long(lsb))) =
        (data.get(&"Id_MSB".into()), data.get(&"Id_LSB".into())) else { return None };
    Some(((*msb as u64 as u128) << 64) | (*lsb as u64 as u128))
}

pub(crate) fn read_token(wrapper: &Compound) -> Option<u128> { token_value(wrapper) }

fn serialized_token(id: u128) -> Tag {
    Tag::Compound([
        ("NType".into(), Tag::Short(0)),
        ("Data".into(), Tag::Compound([
            ("Id_MSB".into(), Tag::Long((id >> 64) as u64 as i64)),
            ("Id_LSB".into(), Tag::Long(id as u64 as i64)),
        ].into())),
    ].into())
}

/// Allocate the Java job store in the colony's request manager atomically.
pub(crate) fn allocate_job_store(colony: &mut Compound, kind: JobStoreKind, random: &mut mod_api::LegacyRandom) -> Option<Tag> {
    let Some(Tag::Compound(saved)) = colony.get(&"requestManager".into()) else { return None };
    let mut manager = RequestNbt::read(saved)?;
    for _ in 0..8 {
        let id = new_token(random);
        if contains_token(colony, id) || manager.store(id).ok()?.is_some() { continue; }
        if !manager.ensure_job_store(id, kind).ok()? { continue; }
        colony.insert("requestManager".into(), Tag::Compound(manager.write()));
        return Some(serialized_token(id));
    }
    None
}

fn contains_token(data: &Compound, id: u128) -> bool {
    let mut pending: Vec<&Tag> = data.values().collect();
    while let Some(tag) = pending.pop() {
        match tag {
            Tag::Compound(value) => {
                if token_value(value) == Some(id) { return true; }
                pending.extend(value.values());
            }
            Tag::List(values) => pending.extend(values),
            _ => {}
        }
    }
    false
}

/// Remove only a job store known to have no queued or assigned requests.
pub(crate) fn cleanup_job_store(colony: &mut Compound, token: &Compound, kind: JobStoreKind) -> Option<()> {
    let id = token_value(token)?;
    let Some(Tag::Compound(saved)) = colony.get(&"requestManager".into()) else { return None };
    let mut manager = RequestNbt::read(saved)?;
    if !manager.remove_idle_job_store(id, kind).ok()? { return None; }
    colony.insert("requestManager".into(), Tag::Compound(manager.write()));
    Some(())
}

pub(crate) fn valid_job_store(colony: &Compound, token: &Compound, kind: JobStoreKind) -> Option<()> {
    let id = token_value(token)?;
    let Some(Tag::Compound(saved)) = colony.get(&"requestManager".into()) else { return None };
    let manager = RequestNbt::read(saved)?;
    let store = manager.store(id).ok()??;
    let (type_id, suffix, secondary) = kind.metadata();
    let data = factory_data(store, type_id, suffix)?;
    if token_value(compound_field(data, "Token").ok()?) != Some(id)
        || !matches!(data.get(&"List".into()), Some(Tag::List(_)))
        || !matches!(data.get(&secondary.into()), Some(Tag::List(_))) {
        return None;
    }
    Some(())
}

/// Build a UUID v4 from the engine's server-level random stream. Unlike
/// Java's UUID.randomUUID, this stream is not cryptographically secure.
pub(crate) fn new_token(random: &mut mod_api::LegacyRandom) -> u128 {
    use mod_api::RandomSource;
    let mut bytes = [0_u8; 16];
    bytes[..8].copy_from_slice(&random.next_long().to_be_bytes());
    bytes[8..].copy_from_slice(&random.next_long().to_be_bytes());
    bytes[6] = (bytes[6] & 0x0f) | 0x40;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    u128::from_be_bytes(bytes)
}

fn compound_field<'a>(data: &'a Compound, key: &str) -> Result<&'a Compound, &'static str> {
    match data.get(&key.into()) { Some(Tag::Compound(c)) => Ok(c), _ => Err("invalid compound") }
}

fn entries(data: &Compound) -> Result<&[Tag], &'static str> {
    match data.get(&"List".into()) { Some(Tag::List(values)) => Ok(values), _ => Err("invalid list") }
}

fn factory_data_mut<'a>(wrapper: &'a mut Compound, id: i16, suffix: &str) -> Option<&'a mut Compound> {
    factory_data(wrapper, id, suffix)?;
    match wrapper.get_mut(&"Data".into()) { Some(Tag::Compound(data)) => Some(data), _ => None }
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

    /// Java's `StandardDataStoreManager.get(id, type)` creates a store only
    /// when absent. The caller supplies the full UUID generated by its token
    /// source; reusing an existing token of a different type is rejected.
    pub fn ensure_job_store(&mut self, id: u128, kind: JobStoreKind) -> Result<bool, &'static str> {
        let (type_id, suffix, secondary) = kind.metadata();
        if let Some(store) = self.store(id)? {
            let data = factory_data(store, type_id, suffix).ok_or("job store type mismatch")?;
            if token_value(compound_field(data, "Token")?) != Some(id)
                || !matches!(data.get(&"List".into()), Some(Tag::List(_)))
                || !matches!(data.get(&secondary.into()), Some(Tag::List(_))) {
                return Err("invalid job store");
            }
            return Ok(false);
        }
        let mut next = self.clone();
        let Some(Tag::Compound(stores)) = next.original.get_mut(&"DataStores".into()) else { return Err("invalid store manager") };
        let stores = factory_data_mut(stores, 40, ".StandardDataStoreManager").ok_or("invalid store manager")?;
        let Some(Tag::List(entries)) = stores.get_mut(&"List".into()) else { return Err("invalid store list") };
        let data: Compound = [
            ("Token".into(), serialized_token(id)),
            ("List".into(), Tag::List(vec![])),
            (secondary.into(), Tag::List(vec![])),
        ].into();
        let value = Tag::Compound([
            ("NType".into(), Tag::Short(type_id)), ("Data".into(), Tag::Compound(data)),
        ].into());
        entries.push(Tag::Compound([
            ("Token".into(), serialized_token(id)), ("Value".into(), value),
        ].into()));
        *self = next;
        Ok(true)
    }

    /// Active job requests need Java's cancellation callbacks before the
    /// store can be removed; leave the manager unchanged in that case.
    /// Deliverymen may discard queue tokens that no longer identify a request.
    pub fn remove_idle_job_store(&mut self, id: u128, kind: JobStoreKind) -> Result<bool, &'static str> {
        let (type_id, suffix, secondary) = kind.metadata();
        let Some(store) = self.store(id)? else { return Ok(false) };
        let data = factory_data(store, type_id, suffix).ok_or("job store type mismatch")?;
        if token_value(compound_field(data, "Token")?) != Some(id) {
            return Err("job store token mismatch");
        }
        for key in ["List", secondary] {
            match data.get(&key.into()) {
                Some(Tag::List(items)) if items.is_empty() => {}
                Some(Tag::List(items)) if kind == JobStoreKind::Delivery && key == "List" => {
                    let identity = self.token("RequestIdentitiesStoreId").ok_or("invalid identities token")?;
                    let store = self.store(identity)?.ok_or("identities store missing")?;
                    factory_data(store, 32, ".StandardRequestIdentitiesDataStore").ok_or("invalid identities store")?;
                    for item in items {
                        let Tag::Compound(token) = item else { return Err("invalid job request token") };
                        let request = token_value(token).ok_or("invalid job request token")?;
                        if self.request(request)?.is_some() { return Err("job store has active requests"); }
                    }
                }
                Some(Tag::List(_)) => return Err("job store has active requests"),
                _ => return Err("invalid job store"),
            }
        }
        let mut next = self.clone();
        let Some(Tag::Compound(stores)) = next.original.get_mut(&"DataStores".into()) else { return Err("invalid store manager") };
        let stores = factory_data_mut(stores, 40, ".StandardDataStoreManager").ok_or("invalid store manager")?;
        let Some(Tag::List(entries)) = stores.get_mut(&"List".into()) else { return Err("invalid store list") };
        let mut kept = Vec::with_capacity(entries.len());
        for entry in entries.iter() {
            let Tag::Compound(value) = entry else { return Err("invalid store entry") };
            let token = token_value(compound_field(value, "Token")?).ok_or("invalid store token")?;
            if token != id { kept.push(entry.clone()); }
        }
        *entries = kept;
        *self = next;
        Ok(true)
    }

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

    fn store_mut(&mut self, store_id: u128) -> Result<&mut Compound, &'static str> {
        let Some(Tag::Compound(stores)) = self.original.get_mut(&"DataStores".into()) else { return Err("invalid store manager") };
        let stores = factory_data_mut(stores, 40, ".StandardDataStoreManager").ok_or("invalid store manager")?;
        let Some(Tag::List(entries)) = stores.get_mut(&"List".into()) else { return Err("invalid list") };
        let mut index = None;
        for (i, entry) in entries.iter().enumerate() {
            let Tag::Compound(entry) = entry else { return Err("invalid store entry") };
            if token_value(compound_field(entry, "Token")?).ok_or("invalid store token")? == store_id {
                if index.is_some() { return Err("duplicate store token"); }
                index = Some(i);
            }
        }
        let Some(Tag::Compound(entry)) = entries.get_mut(index.ok_or("store missing")?) else { return Err("invalid store entry") };
        match entry.get_mut(&"Value".into()) { Some(Tag::Compound(value)) => Ok(value), _ => Err("invalid store") }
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

    /// Register a serialized Java request without rewriting its factory payload.
    /// Registration is transactional if the identity store is corrupt.
    pub fn register_request(&mut self, request: Compound) -> Result<u128, &'static str> {
        let record = RequestRecord::read(&request).ok_or("invalid request")?;
        let id = record.id;
        let identity = self.token("RequestIdentitiesStoreId").ok_or("invalid identities token")?;
        let store = self.store(identity)?.ok_or("identities store missing")?;
        let store = factory_data(store, 32, ".StandardRequestIdentitiesDataStore")
            .ok_or("invalid identities store")?;
        for entry in entries(store)? {
            let Tag::Compound(entry) = entry else { return Err("invalid request entry") };
            let existing_id = token_value(compound_field(entry, "Token")?).ok_or("invalid request token")?;
            let existing = compound_field(entry, "Request")?;
            if existing_id == id || existing == &request {
                return Err("request already registered");
            }
        }
        let mut next = self.clone();
        let store = next.store_mut(identity)?;
        let store = factory_data_mut(store, 32, ".StandardRequestIdentitiesDataStore")
            .ok_or("invalid identities store")?;
        let Some(Tag::List(values)) = store.get_mut(&"List".into()) else { return Err("invalid request list") };
        values.push(Tag::Compound([
            ("Token".into(), serialized_token(id)),
            ("Request".into(), Tag::Compound(request)),
        ].into()));
        *self = next;
        Ok(id)
    }

    /// Add a registered request to the three maps maintained by
    /// AbstractBuilding.addRequestToMaps. The type token is the Java factory
    /// wrapper for the concrete requestable class, not the request class.
    fn index_building_request(
        &mut self, store_id: u128, citizen: i32, id: u128, request_type: &Compound,
    ) -> Result<(), &'static str> {
        if self.request(id)?.is_none() { return Err("request missing"); }
        let ty = factory_data(request_type, 31, ".TypeToken").ok_or("invalid requestable type")?;
        if !matches!(ty.get(&"Value".into()), Some(Tag::String(_))) {
            return Err("invalid requestable type");
        }
        let mut next = self.clone();
        let store = next.store_mut(store_id)?;
        let store = factory_data_mut(store, 37, ".StandardRequestSystemBuildingDataStore")
            .ok_or("invalid building store")?;
        let citizen_token = Tag::Compound([
            ("NType".into(), Tag::Short(30)),
            ("Data".into(), Tag::Compound([("Value".into(), Tag::Int(citizen))].into())),
        ].into());
        for (key, expected) in [
            ("OpenRequestByCitizen", citizen_token.clone()),
            ("OpenRequestByRequestableType", Tag::Compound(request_type.clone())),
        ] {
            let Some(Tag::List(entries)) = store.get_mut(&key.into()) else { return Err("invalid request index") };
            let mut matching = None;
            for (index, entry) in entries.iter().enumerate() {
                let Tag::Compound(entry) = entry else { return Err("invalid index entry") };
                let current = entry.get(&"Token".into()).ok_or("index key missing")?;
                let Some(Tag::List(tokens)) = entry.get(&"List".into()) else { return Err("invalid index tokens") };
                for token in tokens {
                    let Tag::Compound(token) = token else { return Err("invalid request token") };
                    if token_value(token).ok_or("invalid request token")? == id {
                        return Err("request already indexed");
                    }
                }
                let Tag::Compound(current) = current else { return Err("invalid index key") };
                let equal = if key == "OpenRequestByCitizen" {
                    factory_data(current, 30, ".Integer")
                        .ok_or("invalid citizen id")?.get(&"Value".into()) == Some(&Tag::Int(citizen))
                } else {
                    factory_data(current, 31, ".TypeToken")
                        .ok_or("invalid requestable type")?.get(&"Value".into()) == ty.get(&"Value".into())
                };
                if equal {
                    if matching.replace(index).is_some() { return Err("duplicate index key"); }
                }
            }
            if let Some(index) = matching {
                let Tag::Compound(entry) = &mut entries[index] else { unreachable!() };
                let Some(Tag::List(tokens)) = entry.get_mut(&"List".into()) else { unreachable!() };
                tokens.push(serialized_token(id));
            } else {
                entries.push(Tag::Compound([
                    ("Token".into(), expected),
                    ("List".into(), Tag::List(vec![serialized_token(id)])),
                ].into()));
            }
        }
        let Some(Tag::List(entries)) = store.get_mut(&"CitizenByOpenRequest".into()) else {
            return Err("invalid citizen index");
        };
        for entry in entries.iter() {
            let Tag::Compound(entry) = entry else { return Err("invalid citizen index entry") };
            if token_value(compound_field(entry, "Token")?).ok_or("invalid request token")? == id {
                return Err("request already indexed");
            }
        }
        entries.push(Tag::Compound([
            ("Token".into(), serialized_token(id)), ("Value".into(), citizen_token),
        ].into()));
        *self = next;
        Ok(())
    }

    /// `RequestHandler.isAssigned` / `ResolverHandler.getResolverForRequest`.
    /// Java stores resolver -> requests; reject conflicting reverse mappings
    /// instead of selecting one by serialization order.
    pub fn assigned_resolver(&self, request: u128) -> Result<Option<u128>, &'static str> {
        let id = self.token("RequestResolverAssignmentsStoreId").ok_or("invalid assignments token")?;
        let store = self.store(id)?.ok_or("assignments store missing")?;
        let store = factory_data(store, 35, ".StandardRequestResolverRequestAssignmentDataStore")
            .ok_or("invalid assignments store")?;
        let mut found = None;
        for item in entries(store)? {
            let Tag::Compound(item) = item else { return Err("invalid assignment entry") };
            let resolver = token_value(compound_field(item, "Token")?).ok_or("invalid resolver token")?;
            let Some(Tag::List(tokens)) = item.get(&"List".into()) else { return Err("invalid assignments") };
            for token in tokens {
                let Tag::Compound(token) = token else { return Err("invalid assigned token") };
                if token_value(token).ok_or("invalid assigned token")? == request {
                    if found.is_some() { return Err("duplicate request assignment"); }
                    found = Some(resolver);
                }
            }
        }
        Ok(found)
    }

    /// `ResolverHandler.getResolver` without deserializing an unsupported
    /// resolver payload or replacing its factory and extension fields.
    pub fn resolver(&self, id: u128) -> Result<Option<&Compound>, &'static str> {
        let identities = self.token("RequestResolverIdentitiesStoreId").ok_or("invalid resolver identities token")?;
        let store = self.store(identities)?.ok_or("resolver identities missing")?;
        let store = factory_data(store, 33, ".StandardRequestResolversIdentitiesDataStore")
            .ok_or("invalid resolver identities")?;
        let mut found = None;
        for item in entries(store)? {
            let Tag::Compound(item) = item else { return Err("invalid resolver entry") };
            if token_value(compound_field(item, "Token")?).ok_or("invalid resolver token")? == id {
                if found.is_some() { return Err("duplicate resolver token"); }
                found = Some(compound_field(item, "Resolver")?);
            }
        }
        Ok(found)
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

    fn building_citizens(&self, store_id: u128) -> Result<Vec<i32>, &'static str> {
        let store = self.store(store_id)?.ok_or("building store missing")?;
        let store = factory_data(store, 37, ".StandardRequestSystemBuildingDataStore")
            .ok_or("invalid building store")?;
        let mut result = Vec::new();
        for key in ["OpenRequestByCitizen", "CompletedRequestByCitizen"] {
            let Some(Tag::List(entries)) = store.get(&key.into()) else { return Err("invalid citizen requests") };
            for entry in entries {
                let Tag::Compound(entry) = entry else { return Err("invalid citizen entry") };
                let data = factory_data(compound_field(entry, "Token")?, 30, ".Integer").ok_or("invalid citizen id")?;
                let Some(Tag::Int(id)) = data.get(&"Value".into()) else { return Err("invalid citizen id") };
                if !result.contains(id) { result.push(*id); }
            }
        }
        Ok(result)
    }

    /// `RequestHandler.getRequestsMadeByRequester`, using the requester's full UUID.
    pub fn requests_by_requester(&self, requester: u128) -> Result<Vec<u128>, &'static str> {
        let identity = self.token("RequestIdentitiesStoreId").ok_or("invalid identities token")?;
        let store = self.store(identity)?.ok_or("identities store missing")?;
        let store = factory_data(store, 32, ".StandardRequestIdentitiesDataStore").ok_or("invalid identities store")?;
        let mut result = Vec::new();
        let mut seen = std::collections::BTreeSet::new();
        for entry in entries(store)? {
            let Tag::Compound(entry) = entry else { return Err("invalid request entry") };
            let id = token_value(compound_field(entry, "Token")?).ok_or("invalid request token")?;
            if !seen.insert(id) { return Err("duplicate request token"); }
            let request = compound_field(entry, "Request")?;
            let data = compound_field(request, "Data")?;
            let owner = compound_field(data, "Requester")?;
            let owner_data = compound_field(owner, "Data")?;
            let owner_id = token_value(compound_field(owner_data, "Id")?).ok_or("invalid requester token")?;
            if owner_id == requester { result.push(id); }
        }
        Ok(result)
    }

    fn requester_referenced(&self, requester: u128) -> Result<bool, &'static str> {
        Ok(!self.requests_by_requester(requester)?.is_empty())
    }

    fn provider_resolvers(&self, requester: u128) -> Result<Vec<u128>, &'static str> {
        let id = self.token("ProviderAssignmentsStoreId").ok_or("invalid provider token")?;
        let store = self.store(id)?.ok_or("provider store missing")?;
        let store = factory_data(store, 34, ".StandardProviderRequestResolverAssignmentDataStore")
            .ok_or("invalid provider store")?;
        let mut result = None;
        for entry in entries(store)? {
            let Tag::Compound(entry) = entry else { return Err("invalid provider entry") };
            if token_value(compound_field(entry, "Token")?).ok_or("invalid provider token")? == requester {
                if result.is_some() { return Err("duplicate provider token"); }
                let Some(Tag::List(resolvers)) = entry.get(&"List".into()) else { return Err("invalid provider resolvers") };
                result = Some(resolvers.iter().map(|resolver| match resolver {
                    Tag::Compound(value) => token_value(value).ok_or("invalid resolver token"),
                    _ => Err("invalid resolver token"),
                }).collect::<Result<Vec<_>, _>>()?);
            }
        }
        Ok(result.unwrap_or_default())
    }

    /// Accept one completed synchronous delivery only when the entire
    /// citizen group consists of that request. This deliberately refuses
    /// ambiguous groups until individual-index removal is supported.
    pub(crate) fn accept_single_completed(
        &mut self, building_store: u128, citizen: i32, requester: u128, request: u128,
    ) -> Result<(), &'static str> {
        let (open, completed) = self.building_requests(building_store, citizen)?;
        if !open.is_empty() || completed.as_slice() != [request] {
            return Err("completed request group is ambiguous");
        }
        for owner in self.building_citizens(building_store)? {
            let (open, completed) = self.building_requests(building_store, owner)?;
            if open.contains(&request) || (owner != citizen && completed.contains(&request)) {
                return Err("completed request indexed elsewhere");
            }
        }
        let building = self.store(building_store)?.ok_or("building store missing")?;
        let building = factory_data(building, 37, ".StandardRequestSystemBuildingDataStore").ok_or("invalid building store")?;
        let Some(Tag::List(reverse)) = building.get(&"CitizenByOpenRequest".into()) else { return Err("invalid citizen index") };
        for entry in reverse {
            let Tag::Compound(entry) = entry else { return Err("invalid citizen index") };
            if token_value(compound_field(entry, "Token")?) == Some(request) { return Err("completed request indexed as open"); }
        }
        let Some(Tag::List(types)) = building.get(&"OpenRequestByRequestableType".into()) else { return Err("invalid type index") };
        for entry in types {
            let Tag::Compound(entry) = entry else { return Err("invalid type index") };
            let Some(Tag::List(tokens)) = entry.get(&"List".into()) else { return Err("invalid type index") };
            for token in tokens {
                let Tag::Compound(token) = token else { return Err("invalid request token") };
                if token_value(token).ok_or("invalid request token")? == request { return Err("completed request indexed as open"); }
            }
        }
        let wrapper = self.request(request)?.ok_or("completed request missing")?;
        let record = RequestRecord::read(wrapper).ok_or("invalid completed request")?;
        if record.state != RequestState::Completed as i32 {
            return Err("request is not completed");
        }
        if let Some(resolver) = self.assigned_resolver(request)? {
            let wrapper = self.resolver(resolver)?.ok_or("resolver missing")?;
            if let Some(data) = factory_data(wrapper, 24, ".StandardPlayerRequestResolver") {
                let Some(Tag::List(requests)) = data.get(&"Requests".into()) else { return Err("invalid player requests") };
                for token in requests {
                    let Tag::Compound(token) = token else { return Err("invalid player request") };
                    if token_value(token) == Some(request) { return Err("player resolver still references completed request"); }
                }
            }
        }
        let mut next = self.clone();
        if next.cancel_supported(building_store, citizen, requester)? != vec![request] {
            return Err("completed request cleanup mismatch");
        }
        *self = next;
        Ok(())
    }

    /// Cancel root requests with no children when unassigned or assigned to
    /// a resolver whose cancellation callbacks are available here.
    pub fn cancel_supported(
        &mut self, building_store: u128, citizen: i32, requester: u128,
    ) -> Result<Vec<u128>, &'static str> {
        let (open, completed) = self.building_requests(building_store, citizen)?;
        let mut targets = open.clone();
        targets.extend(completed);
        let expected = targets.len();
        targets.sort_unstable();
        targets.dedup();
        if targets.len() != expected { return Err("duplicate building request token"); }
        if targets.is_empty() { return Ok(targets); }
        let identity_id = self.token("RequestIdentitiesStoreId").ok_or("invalid identities token")?;
        let assignments_id = self.token("RequestResolverAssignmentsStoreId").ok_or("invalid assignments token")?;
        let assignments = self.store(assignments_id)?.ok_or("assignments store missing")?;
        let assignments = factory_data(assignments, 35, ".StandardRequestResolverRequestAssignmentDataStore")
            .ok_or("invalid assignments store")?;
        let player_id = self.token("PlayerRequestResolverId");
        let mut assigned_resolvers = std::collections::BTreeSet::new();
        for entry in entries(assignments)? {
            let Tag::Compound(entry) = entry else { return Err("invalid assignment entry") };
            let resolver = token_value(compound_field(entry, "Token")?).ok_or("invalid resolver token")?;
            let Some(Tag::List(tokens)) = entry.get(&"List".into()) else { return Err("invalid assignments") };
            for token in tokens {
                let Tag::Compound(token) = token else { return Err("invalid assigned token") };
                if targets.contains(&token_value(token).ok_or("invalid assigned token")?) {
                    assigned_resolvers.insert(resolver);
                }
            }
        }
        let resolver_id = if !assigned_resolvers.is_empty() {
            Some(self.token("RequestResolverIdentitiesStoreId").ok_or("invalid resolver identities token")?)
        } else { None };
        if let Some(resolver_id) = resolver_id {
            let resolvers = self.store(resolver_id)?.ok_or("resolver identities missing")?;
            let resolvers = factory_data(resolvers, 33, ".StandardRequestResolversIdentitiesDataStore")
                .ok_or("invalid resolver identities")?;
            let mut found = std::collections::BTreeSet::new();
            for entry in entries(resolvers)? {
                let Tag::Compound(entry) = entry else { return Err("invalid resolver entry") };
                let id = token_value(compound_field(entry, "Token")?).ok_or("invalid resolver token")?;
                if !assigned_resolvers.contains(&id) { continue; }
                if !found.insert(id) { return Err("duplicate resolver token"); }
                let resolver = compound_field(entry, "Resolver")?;
                let factory = resolver_factory_id(resolver);
                let player = Some(id) == player_id && factory == Some(24);
                // These Java resolvers have empty before/after cancellation hooks.
                // Station inherits both hooks from BuildingRequestResolver.
                let no_op_hooks = matches!(factory, Some(17..=21 | 23 | 58));
                if !player && !no_op_hooks { return Err("assigned request needs resolver cancellation"); }
            }
            if found != assigned_resolvers { return Err("assigned resolver missing"); }
        }
        for id in &targets {
            if let Some(resolver_id) = self.assigned_resolver(*id)? {
                self.resolver(resolver_id)?.ok_or("assigned resolver missing")?;
            }
            let request = self.request(*id)?.ok_or("request missing")?;
            let record = RequestRecord::read(request).ok_or("invalid request")?;
            if record.id != *id || record.parent.is_some() || !record.children.is_empty() {
                return Err("request relationships need resolver cancellation");
            }
            let data = compound_field(request, "Data")?;
            let owner = factory_data(compound_field(data, "Requester")?, 14, ".BuildingBasedRequester")
                .ok_or("unsupported requester")?;
            if token_value(compound_field(owner, "Id")?) != Some(requester) { return Err("request requester mismatch"); }
        }
        let mut next = self.clone();
        if player_id.is_some_and(|id| assigned_resolvers.contains(&id)) {
            let resolver_store = next.store_mut(resolver_id.ok_or("invalid resolver identities token")?)?;
            let resolver_store = factory_data_mut(resolver_store, 33, ".StandardRequestResolversIdentitiesDataStore")
                .ok_or("invalid resolver identities")?;
            let Some(Tag::List(resolvers)) = resolver_store.get_mut(&"List".into()) else { return Err("invalid resolver list") };
            let mut found = false;
            for entry in resolvers.iter_mut() {
                let Tag::Compound(entry) = entry else { return Err("invalid resolver entry") };
                if token_value(compound_field(entry, "Token")?).ok_or("invalid resolver token")? != player_id.ok_or("missing player resolver")? { continue; }
                if found { return Err("duplicate player resolver"); }
                found = true;
                let Some(Tag::Compound(resolver)) = entry.get_mut(&"Resolver".into()) else { return Err("invalid resolver") };
                let resolver = factory_data_mut(resolver, 24, ".StandardPlayerRequestResolver").ok_or("invalid player resolver")?;
                let Some(Tag::List(requests)) = resolver.get_mut(&"Requests".into()) else { return Err("invalid player requests") };
                let mut kept = Vec::with_capacity(requests.len());
                for token in requests.iter() {
                    let Tag::Compound(value) = token else { return Err("invalid player request") };
                    if !open.contains(&token_value(value).ok_or("invalid player request")?) { kept.push(token.clone()); }
                }
                *requests = kept;
            }
            if !found { return Err("player resolver missing"); }
        }
        if !assigned_resolvers.is_empty() {
            let assignment_store = next.store_mut(assignments_id)?;
            let assignment_store = factory_data_mut(assignment_store, 35, ".StandardRequestResolverRequestAssignmentDataStore")
                .ok_or("invalid assignments store")?;
            let Some(Tag::List(assignments)) = assignment_store.get_mut(&"List".into()) else { return Err("invalid assignments") };
            let mut kept_entries = Vec::with_capacity(assignments.len());
            for entry in assignments.iter().cloned() {
                let Tag::Compound(mut entry) = entry else { return Err("invalid assignment entry") };
                let Some(Tag::List(tokens)) = entry.get_mut(&"List".into()) else { return Err("invalid assignments") };
                let before = tokens.len();
                let mut kept = Vec::with_capacity(before);
                for token in tokens.iter() {
                    let Tag::Compound(value) = token else { return Err("invalid assigned token") };
                    if !targets.contains(&token_value(value).ok_or("invalid assigned token")?) { kept.push(token.clone()); }
                }
                *tokens = kept;
                if !tokens.is_empty() || before == 0 { kept_entries.push(Tag::Compound(entry)); }
            }
            *assignments = kept_entries;
        }
        let store = next.store_mut(identity_id)?;
        let store = factory_data_mut(store, 32, ".StandardRequestIdentitiesDataStore").ok_or("invalid identities store")?;
        let Some(Tag::List(entries)) = store.get_mut(&"List".into()) else { return Err("invalid request list") };
        let mut kept = Vec::with_capacity(entries.len());
        for entry in entries.iter() {
            let Tag::Compound(item) = entry else { return Err("invalid request entry") };
            let id = token_value(compound_field(item, "Token")?).ok_or("invalid request token")?;
            if !targets.contains(&id) { kept.push(entry.clone()); }
        }
        *entries = kept;
        let store = next.store_mut(building_store)?;
        let store = factory_data_mut(store, 37, ".StandardRequestSystemBuildingDataStore").ok_or("invalid building store")?;
        for key in ["OpenRequestByCitizen", "CompletedRequestByCitizen"] {
            let Some(Tag::List(entries)) = store.get_mut(&key.into()) else { return Err("invalid citizen requests") };
            let mut kept = Vec::with_capacity(entries.len());
            for entry in entries.iter() {
                let Tag::Compound(item) = entry else { return Err("invalid citizen entry") };
                let value = factory_data(compound_field(item, "Token")?, 30, ".Integer").ok_or("invalid citizen id")?;
                let Some(Tag::Int(id)) = value.get(&"Value".into()) else { return Err("invalid citizen id") };
                if *id != citizen {
                    let Some(Tag::List(tokens)) = item.get(&"List".into()) else { return Err("invalid citizen requests") };
                    for token in tokens {
                        let Tag::Compound(token) = token else { return Err("invalid request token") };
                        if targets.contains(&token_value(token).ok_or("invalid request token")?) {
                            return Err("request belongs to multiple citizens");
                        }
                    }
                    kept.push(entry.clone());
                }
            }
            *entries = kept;
        }
        let Some(Tag::List(entries)) = store.get_mut(&"CitizenByOpenRequest".into()) else { return Err("invalid citizen index") };
        let mut kept = Vec::with_capacity(entries.len());
        for entry in entries.iter() {
            let Tag::Compound(item) = entry else { return Err("invalid citizen index") };
            let id = token_value(compound_field(item, "Token")?).ok_or("invalid request token")?;
            if !targets.contains(&id) { kept.push(entry.clone()); }
            else {
                let value = factory_data(compound_field(item, "Value")?, 30, ".Integer").ok_or("invalid citizen id")?;
                if value.get(&"Value".into()) != Some(&Tag::Int(citizen)) { return Err("request citizen mismatch"); }
            }
        }
        *entries = kept;
        let Some(Tag::List(entries)) = store.get_mut(&"OpenRequestByRequestableType".into()) else { return Err("invalid type index") };
        let mut kept_entries = Vec::with_capacity(entries.len());
        for entry in entries.iter().cloned() {
            let Tag::Compound(item) = entry else { return Err("invalid type index") };
            let mut item = item;
            let Some(Tag::List(tokens)) = item.get_mut(&"List".into()) else { return Err("invalid type tokens") };
            let before = tokens.len();
            let mut kept = Vec::with_capacity(tokens.len());
            for token in tokens.iter() {
                let Tag::Compound(token_data) = token else { return Err("invalid request token") };
                let id = token_value(token_data).ok_or("invalid request token")?;
                if !targets.contains(&id) { kept.push(token.clone()); }
            }
            *tokens = kept;
            if !tokens.is_empty() || before == 0 { kept_entries.push(Tag::Compound(item)); }
        }
        *entries = kept_entries;
        *self = next;
        Ok(targets)
    }
}

/// Apply the supported cancellation slice to a colony in one in-memory update.
/// Assigned/parented requests are refused until their resolver callbacks can run.
pub(crate) fn cancel_citizen_requests(
    colony: &mut Compound, pos: [i32; 3], citizen: i32,
) -> Result<bool, &'static str> {
    let mut next = colony.clone();
    let Some(Tag::Compound(buildings)) = next.get(&"buildingManager".into()) else { return Err("invalid building manager") };
    let Some(Tag::List(entries)) = buildings.get(&"buildings".into()) else { return Err("invalid building list") };
    let mut matches = entries.iter().filter_map(|entry| {
        let Tag::Compound(building) = entry else { return None };
        let Some(Tag::Compound(location)) = building.get(&"location".into()) else { return None };
        let xyz = ["x", "y", "z"].map(|key| match location.get(&key.into()) {
            Some(Tag::Int(value)) => Some(*value), _ => None,
        });
        (xyz == [Some(pos[0]), Some(pos[1]), Some(pos[2])]).then_some(building)
    });
    let building = matches.next().ok_or("building missing")?;
    if matches.next().is_some() { return Err("duplicate building"); }
    let store_id = match building.get(&"DataStoreToken".into()) {
        None => return Ok(false),
        Some(Tag::Compound(token)) => token_value(token).ok_or("invalid building token")?,
        _ => return Err("invalid building token"),
    };
    let Some(Tag::Compound(saved)) = next.get(&"requestManager".into()) else { return Err("request manager missing") };
    let mut manager = RequestNbt::read(saved).ok_or("invalid request manager")?;
    let (open, completed) = manager.building_requests(store_id, citizen)?;
    if open.is_empty() && completed.is_empty() { return Ok(false); }
    let Some(Tag::Compound(requester)) = building.get(&"Requestor".into()) else { return Err("building requester missing") };
    let requester = factory_data(requester, 14, ".BuildingBasedRequester").ok_or("invalid building requester")?;
    let requester = token_value(compound_field(requester, "Id")?).ok_or("invalid building requester token")?;
    let cancelled = manager.cancel_supported(store_id, citizen, requester)?;
    if cancelled.is_empty() { return Ok(false); }
    let mut citizens = crate::colony_manager::ColonyManager::citizens(&next).map_err(|_| "invalid citizens")?;
    if citizen >= 0 {
        if let Some(citizen) = citizens.iter_mut().find(|c| c.get(&"id".into()) == Some(&Tag::Int(citizen))) {
            match citizen.get_mut(&"job".into()) {
                Some(Tag::Compound(job)) => match job.get_mut(&"asyncRequests".into()) {
                    Some(Tag::List(tokens)) => {
                        let mut kept = Vec::with_capacity(tokens.len());
                        for token in tokens.iter() {
                            let Tag::Compound(value) = token else { return Err("invalid async token") };
                            if !cancelled.contains(&token_value(value).ok_or("invalid async token")?) { kept.push(token.clone()); }
                        }
                        *tokens = kept;
                    }
                    None => {}
                    _ => return Err("invalid async requests"),
                },
                None => {}
                _ => return Err("invalid job"),
            }
        }
    }
    next.insert("requestManager".into(), Tag::Compound(manager.write()));
    crate::colony_manager::ColonyManager::set_citizens(&mut next, citizens);
    *colony = next;
    Ok(true)
}

/// Cancel the building's own and its citizens' supported requests in one
/// transaction. Provider removal is checked separately by the destroy path.
pub(crate) fn cancel_building_requests(colony: &mut Compound, pos: [i32; 3]) -> Result<bool, &'static str> {
    let mut next = colony.clone();
    let Some(Tag::Compound(manager)) = next.get(&"buildingManager".into()) else { return Err("invalid building manager") };
    let Some(Tag::List(entries)) = manager.get(&"buildings".into()) else { return Err("invalid building list") };
    let mut matches = entries.iter().filter_map(|entry| {
        let Tag::Compound(building) = entry else { return None };
        let Some(Tag::Compound(location)) = building.get(&"location".into()) else { return None };
        let xyz = ["x", "y", "z"].map(|key| match location.get(&key.into()) {
            Some(Tag::Int(value)) => Some(*value), _ => None,
        });
        (xyz == [Some(pos[0]), Some(pos[1]), Some(pos[2])]).then_some(building)
    });
    let building = matches.next().ok_or("building missing")?;
    if matches.next().is_some() { return Err("duplicate building"); }
    let token = match building.get(&"DataStoreToken".into()) {
        None => return Ok(false),
        Some(Tag::Compound(token)) => token_value(token).ok_or("invalid building token")?,
        _ => return Err("invalid building token"),
    };
    let Some(Tag::Compound(saved)) = next.get(&"requestManager".into()) else { return Err("request manager missing") };
    let manager = RequestNbt::read(saved).ok_or("invalid request manager")?;
    let citizens = manager.building_citizens(token)?;
    let mut changed = false;
    for citizen in citizens {
        changed |= cancel_citizen_requests(&mut next, pos, citizen)?;
    }
    *colony = next;
    Ok(changed)
}

impl RequestNbt {
/// ProviderHandler.removeProvider for providers without assigned requests.
/// TODO(Port) group 5: reassign active requests using live resolver callbacks.
fn remove_provider(&mut self, requester: u128) -> Result<(), &'static str> {
    let mut manager = self.clone();
    let resolvers = manager.provider_resolvers(requester)?;
    if !resolvers.is_empty() {
        let assignments_id = manager.token("RequestResolverAssignmentsStoreId").ok_or("invalid assignments token")?;
        let identities_id = manager.token("RequestResolverIdentitiesStoreId").ok_or("invalid resolver identities token")?;
        let types_id = manager.token("RequestableTypeAssignmentsStoreId").ok_or("invalid type assignments token")?;
        let assignments = manager.store(assignments_id)?.ok_or("assignments store missing")?;
        let assignments = factory_data(assignments, 35, ".StandardRequestResolverRequestAssignmentDataStore")
            .ok_or("invalid assignments store")?;
        for entry in entries(assignments)? {
            let Tag::Compound(entry) = entry else { return Err("invalid assignment entry") };
            let id = token_value(compound_field(entry, "Token")?).ok_or("invalid resolver token")?;
            let Some(Tag::List(requests)) = entry.get(&"List".into()) else { return Err("invalid assignments") };
            if resolvers.contains(&id) && !requests.is_empty() { return Err("building provider needs resolver reassignment"); }
        }
        let assignments = manager.store_mut(assignments_id)?;
        let assignments = factory_data_mut(assignments, 35, ".StandardRequestResolverRequestAssignmentDataStore")
            .ok_or("invalid assignments store")?;
        let Some(Tag::List(entries)) = assignments.get_mut(&"List".into()) else { return Err("invalid assignments") };
        let mut kept = Vec::with_capacity(entries.len());
        for entry in entries.iter() {
            let Tag::Compound(value) = entry else { return Err("invalid assignment entry") };
            let id = token_value(compound_field(value, "Token")?).ok_or("invalid resolver token")?;
            if !resolvers.contains(&id) { kept.push(entry.clone()); }
        }
        *entries = kept;
        let identities = manager.store_mut(identities_id)?;
        let identities = factory_data_mut(identities, 33, ".StandardRequestResolversIdentitiesDataStore")
            .ok_or("invalid resolver identities")?;
        let Some(Tag::List(entries)) = identities.get_mut(&"List".into()) else { return Err("invalid resolver identities") };
        let mut kept = Vec::with_capacity(entries.len());
        let mut removed = std::collections::BTreeSet::new();
        for entry in entries.iter() {
            let Tag::Compound(value) = entry else { return Err("invalid resolver entry") };
            let id = token_value(compound_field(value, "Token")?).ok_or("invalid resolver token")?;
            if resolvers.contains(&id) {
                if !removed.insert(id) { return Err("duplicate resolver token"); }
            } else { kept.push(entry.clone()); }
        }
        if resolvers.iter().any(|id| !removed.contains(id)) { return Err("provider resolver missing"); }
        *entries = kept;
        let types = manager.store_mut(types_id)?;
        let types = factory_data_mut(types, 36, ".StandardRequestableTypeRequestResolverAssignmentDataStore")
            .ok_or("invalid type assignments")?;
        let Some(Tag::List(entries)) = types.get_mut(&"List".into()) else { return Err("invalid type assignments") };
        for entry in entries.iter_mut() {
            let Tag::Compound(value) = entry else { return Err("invalid type assignment") };
            let Some(Tag::List(tokens)) = value.get_mut(&"List".into()) else { return Err("invalid type resolvers") };
            let mut kept = Vec::with_capacity(tokens.len());
            for token in tokens.iter() {
                let Tag::Compound(value) = token else { return Err("invalid resolver token") };
                if !resolvers.contains(&token_value(value).ok_or("invalid resolver token")?) { kept.push(token.clone()); }
            }
            *tokens = kept;
        }
    }
    let provider_id = manager.token("ProviderAssignmentsStoreId").ok_or("invalid provider token")?;
    let provider = manager.store_mut(provider_id)?;
    let provider = factory_data_mut(provider, 34, ".StandardProviderRequestResolverAssignmentDataStore")
        .ok_or("invalid provider store")?;
    let Some(Tag::List(entries)) = provider.get_mut(&"List".into()) else { return Err("invalid provider list") };
    let mut kept = Vec::with_capacity(entries.len());
    for entry in entries.iter() {
        let Tag::Compound(value) = entry else { return Err("invalid provider entry") };
        if token_value(compound_field(value, "Token")?).ok_or("invalid provider token")? != requester { kept.push(entry.clone()); }
    }
    *entries = kept;
    *self = manager;
    Ok(())
}
}

/// Destroy-path cleanup. Active requests require live resolver reassignment.
pub(crate) fn remove_building_provider(colony: &mut Compound, pos: [i32; 3]) -> Result<bool, &'static str> {
    let mut next = colony.clone();
    let Some(Tag::Compound(buildings)) = next.get(&"buildingManager".into()) else { return Err("invalid building manager") };
    let Some(Tag::List(building_entries)) = buildings.get(&"buildings".into()) else { return Err("invalid building list") };
    let building = building_entries.iter().find_map(|entry| {
        let Tag::Compound(building) = entry else { return None };
        let Some(Tag::Compound(location)) = building.get(&"location".into()) else { return None };
        let xyz = ["x", "y", "z"].map(|key| match location.get(&key.into()) {
            Some(Tag::Int(value)) => Some(*value), _ => None,
        });
        (xyz == [Some(pos[0]), Some(pos[1]), Some(pos[2])]).then_some(building)
    }).ok_or("building missing")?;
    let store_id = match building.get(&"DataStoreToken".into()) {
        None => return Ok(false),
        Some(Tag::Compound(token)) => token_value(token).ok_or("invalid building token")?,
        _ => return Err("invalid building token"),
    };
    let Some(Tag::Compound(requester)) = building.get(&"Requestor".into()) else { return Err("building requester missing") };
    let requester = factory_data(requester, 14, ".BuildingBasedRequester").ok_or("invalid building requester")?;
    let requester = token_value(compound_field(requester, "Id")?).ok_or("invalid building requester token")?;
    let Some(Tag::Compound(saved)) = next.get(&"requestManager".into()) else { return Err("request manager missing") };
    let mut manager = RequestNbt::read(saved).ok_or("invalid request manager")?;
    if manager.requester_referenced(requester)? { return Err("building requester has outstanding requests"); }
    let resolvers = manager.provider_resolvers(requester)?;
    let assignments_id = manager.token("RequestResolverAssignmentsStoreId").ok_or("invalid assignments token")?;
    let assignments = manager.store(assignments_id)?.ok_or("assignments store missing")?;
    let assignments = factory_data(assignments, 35, ".StandardRequestResolverRequestAssignmentDataStore")
        .ok_or("invalid assignments store")?;
    let mut has_active = false;
    for entry in entries(assignments)? {
        let Tag::Compound(entry) = entry else { return Err("invalid assignment entry") };
        let id = token_value(compound_field(entry, "Token")?).ok_or("invalid resolver token")?;
        let Some(Tag::List(requests)) = entry.get(&"List".into()) else { return Err("invalid assignments") };
        has_active |= resolvers.contains(&id) && !requests.is_empty();
    }
    if has_active {
        let Some(Tag::Int(colony_id)) = next.get(&"id".into()) else { return Err("colony id missing") };
        let colony_id = *colony_id;
        let snapshot = next.clone();
        let world = ColonyRequestWorld::new(&snapshot);
        let mut colonies = crate::colony_manager::ColonyManager {
            colonies: vec![next], ..Default::default()
        };
        colonies.update_requests(colony_id, |requests| requests.remove_provider(&world, pos))?;
        next = colonies.colonies.pop().ok_or("colony missing")?;
        let Some(Tag::Compound(saved)) = next.get(&"requestManager".into()) else { return Err("request manager missing") };
        manager = RequestNbt::read(saved).ok_or("invalid request manager")?;
    }
    manager.remove_provider(requester)?;
    let Some(Tag::Compound(stores)) = manager.original.get_mut(&"DataStores".into()) else { return Err("invalid store manager") };
    let stores = factory_data_mut(stores, 40, ".StandardDataStoreManager").ok_or("invalid store manager")?;
    let Some(Tag::List(entries)) = stores.get_mut(&"List".into()) else { return Err("invalid store list") };
    let mut kept = Vec::with_capacity(entries.len());
    let mut removed = 0;
    for entry in entries.iter() {
        let Tag::Compound(value) = entry else { return Err("invalid store entry") };
        if token_value(compound_field(value, "Token")?).ok_or("invalid store token")? == store_id {
            removed += 1;
        } else { kept.push(entry.clone()); }
    }
    if removed != 1 { return Err("building store missing or duplicated"); }
    *entries = kept;
    next.insert("requestManager".into(), Tag::Compound(manager.write()));
    *colony = next;
    Ok(true)
}

#[cfg(test)]
mod tests {
    #[test]
    fn crafting_research_inventory_bonus_truncates_and_rejects_negative_slots() {
        assert_eq!(super::inventory_bonus(None), 0);
        assert_eq!(super::inventory_bonus(Some(9.9)), 9);
        assert_eq!(super::inventory_bonus(Some(-1.0)), 0);
    }
    use super::*;

    #[test]
    fn building_request_owner_uses_requester_not_datastore_identity() {
        let requester: Compound = [
            ("NType".into(), Tag::Short(14)),
            ("Data".into(), Tag::Compound([
                ("Id".into(), serialized_token(2)),
                ("Location".into(), Tag::Compound([
                    ("NType".into(), Tag::Short(1)),
                    ("Data".into(), Tag::Compound([("Pos".into(), Tag::Long(0))].into())),
                ].into())),
            ].into())),
        ].into();
        let building: Compound = [
            ("location".into(), Tag::Compound([
                ("x".into(), Tag::Int(0)), ("y".into(), Tag::Int(0)), ("z".into(), Tag::Int(0)),
            ].into())),
            ("DataStoreToken".into(), serialized_token(1)),
            ("Requestor".into(), Tag::Compound(requester.clone())),
        ].into();
        let colony = |entries| -> Compound {
            [("buildingManager".into(), Tag::Compound([
                ("buildings".into(), Tag::List(entries)),
            ].into()))].into()
        };
        let single = colony(vec![Tag::Compound(building.clone())]);
        let (datastore, owner) = ColonyRequestWorld::new(&single).request_owner([0, 0, 0]).unwrap();
        assert_eq!(datastore, 1);
        assert_eq!(token_value(compound_field(compound_field(&owner, "Data").unwrap(), "Id").unwrap()), Some(2));
        assert_eq!(owner, requester);
        let duplicate = colony(vec![Tag::Compound(building.clone()), Tag::Compound(building)]);
        assert!(ColonyRequestWorld::new(&duplicate).request_owner([0, 0, 0]).is_err());
    }

    #[test]
    fn building_request_indexes_update_together_and_reject_duplicates() {
        let request = typed_request_fixture(13, [("Count".into(), Tag::Int(4))].into());
        let store = |id, value| Tag::Compound([("Token".into(), token(id)), ("Value".into(), value)].into());
        let source: Compound = [
            ("RequestIdentitiesStoreId".into(), token(1)),
            ("DataStores".into(), factory(40, [("List".into(), Tag::List(vec![
                store(1, factory(32, [("List".into(), Tag::List(vec![]))].into())),
                store(4, factory(37, [
                    ("OpenRequestByCitizen".into(), Tag::List(vec![])),
                    ("CompletedRequestByCitizen".into(), Tag::List(vec![])),
                    ("CitizenByOpenRequest".into(), Tag::List(vec![])),
                    ("OpenRequestByRequestableType".into(), Tag::List(vec![])),
                ].into())),
            ]))].into())),
        ].into();
        let mut nbt = RequestNbt::read(&source).unwrap();
        let id = nbt.register_request(request).unwrap();
        let Tag::Compound(ty) = factory(31, [
            ("Value".into(), Tag::String("com.minecolonies.api.colony.requestsystem.requestable.Burnable".into())),
        ].into()) else { panic!() };
        nbt.index_building_request(4, 7, id, &ty).unwrap();
        assert_eq!(nbt.building_requests(4, 7).unwrap(), (vec![id], vec![]));
        let before = nbt.write();
        assert!(nbt.index_building_request(4, 7, id, &ty).is_err());
        assert_eq!(nbt.write(), before);
        let store = nbt.store(4).unwrap().unwrap();
        let data = factory_data(store, 37, ".StandardRequestSystemBuildingDataStore").unwrap();
        for key in ["CitizenByOpenRequest", "OpenRequestByRequestableType"] {
            assert!(matches!(data.get(&key.into()), Some(Tag::List(entries)) if entries.len() == 1));
        }
    }

    #[test]
    fn accepting_single_completed_request_is_atomic_and_preserves_other_data() {
        let request_id = (1_u128 << 100) | 8;
        let mut record = typed_request_fixture(13, [("Count".into(), Tag::Int(4))].into());
        let Some(Tag::Compound(data)) = record.get_mut(&"Data".into()) else { panic!() };
        data.insert("Token".into(), token(request_id));
        data.insert("State".into(), Tag::Int(7));
        data.insert("Requester".into(), factory(14, [("Id".into(), token(55))].into()));
        let entry = |id, value| Tag::Compound([("Token".into(), token(id)), ("Value".into(), value)].into());
        let original: Compound = [
            ("RequestIdentitiesStoreId".into(), token(1)),
            ("RequestResolverAssignmentsStoreId".into(), token(2)),
            ("DataStores".into(), factory(40, [("List".into(), Tag::List(vec![
                entry(1, factory(32, [("List".into(), Tag::List(vec![Tag::Compound([
                    ("Token".into(), token(request_id)), ("Request".into(), Tag::Compound(record)),
                ].into())]))].into())),
                entry(2, factory(35, [("List".into(), Tag::List(vec![]))].into())),
                entry(3, factory(37, [
                    ("OpenRequestByCitizen".into(), Tag::List(vec![])),
                    ("CompletedRequestByCitizen".into(), Tag::List(vec![Tag::Compound([
                        ("Token".into(), factory(30, [("Value".into(), Tag::Int(7))].into())),
                        ("List".into(), Tag::List(vec![token(request_id)])),
                    ].into())])),
                    ("CitizenByOpenRequest".into(), Tag::List(vec![])),
                    ("OpenRequestByRequestableType".into(), Tag::List(vec![])),
                    ("future".into(), Tag::Int(44)),
                ].into())),
            ]))].into())),
        ].into();
        let mut nbt = RequestNbt::read(&original).unwrap();
        assert!(nbt.accept_single_completed(3, 7, 56, request_id).is_err());
        assert_eq!(nbt.write(), original);
        nbt.accept_single_completed(3, 7, 55, request_id).unwrap();
        assert_eq!(nbt.building_requests(3, 7).unwrap(), (vec![], vec![]));
        assert!(nbt.request(request_id).unwrap().is_none());
        let store = nbt.store(3).unwrap().unwrap();
        assert_eq!(compound_field(store, "Data").unwrap().get(&"future".into()), Some(&Tag::Int(44)));
    }

    #[test]
    fn new_request_create_save_load_preserves_request_and_building_indexes() {
        let store = |id, value| Tag::Compound([("Token".into(), token(id)), ("Value".into(), value)].into());
        let original: Compound = [
            ("RequestIdentitiesStoreId".into(), token(1)),
            ("RequestResolverIdentitiesStoreId".into(), token(2)),
            ("RequestResolverAssignmentsStoreId".into(), token(3)),
            ("DataStores".into(), factory(40, [("List".into(), Tag::List(vec![
                store(1, factory(32, [("List".into(), Tag::List(vec![]))].into())),
                store(2, factory(33, [("List".into(), Tag::List(vec![Tag::Compound([
                    ("Token".into(), token(88)), ("Resolver".into(), factory(25, [
                        ("Token".into(), token(88)),
                        ("Location".into(), factory(1, [("Pos".into(), Tag::Long(0))].into())),
                        ("Requests".into(), Tag::List(vec![])), ("Delays".into(), Tag::List(vec![])),
                    ].into())),
                ].into())]))].into())),
                store(3, factory(35, [("List".into(), Tag::List(vec![]))].into())),
                store(4, factory(37, [
                    ("OpenRequestByCitizen".into(), Tag::List(vec![])),
                    ("CompletedRequestByCitizen".into(), Tag::List(vec![])),
                    ("CitizenByOpenRequest".into(), Tag::List(vec![])),
                    ("OpenRequestByRequestableType".into(), Tag::List(vec![])),
                ].into())),
            ]))].into())),
        ].into();
        let colony: Compound = [
            ("id".into(), Tag::Int(1)),
            ("citizens".into(), Tag::List(vec![Tag::Compound([("id".into(), Tag::Int(7))].into())])),
            ("requestManager".into(), Tag::Compound(original)),
            ("buildingManager".into(), Tag::Compound([
                ("buildings".into(), Tag::List(vec![Tag::Compound([
                    ("location".into(), Tag::Compound([
                        ("x".into(), Tag::Int(0)), ("y".into(), Tag::Int(0)), ("z".into(), Tag::Int(0)),
                    ].into())),
                    ("DataStoreToken".into(), token(4)),
                    ("Requestor".into(), factory(14, [
                        ("Id".into(), token(55)),
                        ("Location".into(), factory(1, [("Pos".into(), Tag::Long(0))].into())),
                    ].into())),
                ].into())])),
            ].into())),
        ].into();
        let mut manager = crate::colony_manager::ColonyManager {
            colonies: vec![colony], ..Default::default()
        };
        let requested = Requestable::Burnable { count: 4 };
        let id = manager.create_request(1, [0, 0, 0], 7, requested.clone(), &mut mod_api::LegacyRandom::new(42)).unwrap();
        let saved = compound_field(&manager.colonies[0], "requestManager").unwrap();
        let loaded = load_request_manager(saved, &ColonyRequestWorld::new(&manager.colonies[0])).unwrap();
        assert_eq!(loaded.requests[&id].request, requested);
        let uuid = loaded.imported_tokens.uuid(id).unwrap();
        assert_eq!(manager.request_cache[&1].imported_tokens.uuid(id), Some(uuid));
        assert_eq!(RequestNbt::read(saved).unwrap().building_requests(4, 7).unwrap(), (vec![uuid], vec![]));
        let resolver_id = loaded.imported_tokens.token(88).unwrap();
        assert_eq!(loaded.resolver_for(id), Some(resolver_id));
        assert_eq!(loaded.retrying[&id], (1, 1200));
        let before = manager.clone();
        assert!(manager.create_request(1, [0, 0, 0], 8, requested, &mut mod_api::LegacyRandom::new(1)).is_err());
        assert_eq!(manager, before);
        assert!(manager.create_request(1, [0, 0, 0], 7, Requestable::Opaque, &mut mod_api::LegacyRandom::new(1)).is_err());
        assert_eq!(manager, before);
        let mut unknown_world = manager.clone();
        unknown_world.request_cache.get_mut(&1).unwrap().add_resolver(ResolverKind::Building, [0, 0, 0]);
        let before = unknown_world.clone();
        assert_eq!(unknown_world.create_request(1, [0, 0, 0], 7, Requestable::Burnable { count: 1 },
            &mut mod_api::LegacyRandom::new(1)), Err("live resolver world unavailable"));
        assert_eq!(unknown_world, before);
    }

    #[test]
    fn retrying_assignment_survives_java_resolver_reload() {
        let id = (1_u128 << 100) | 8;
        let resolver = (2_u128 << 100) | 9;
        let mut request = typed_request_fixture(13, [("Count".into(), Tag::Int(4))].into());
        let Some(Tag::Compound(data)) = request.get_mut(&"Data".into()) else { panic!() };
        data.insert("Token".into(), token(id));
        data.insert("State".into(), Tag::Int(0));
        data.insert("Requester".into(), factory(14, [
            ("Id".into(), token(55)), ("Location".into(), factory(1, [("Pos".into(), Tag::Long(0))].into())),
        ].into()));
        let entry = |id, value| Tag::Compound([("Token".into(), token(id)), ("Value".into(), value)].into());
        let nbt: Compound = [
            ("RequestIdentitiesStoreId".into(), token(1)),
            ("RequestResolverIdentitiesStoreId".into(), token(2)),
            ("RequestResolverAssignmentsStoreId".into(), token(3)),
            ("DataStores".into(), factory(40, [("List".into(), Tag::List(vec![
                entry(1, factory(32, [("List".into(), Tag::List(vec![Tag::Compound([
                    ("Token".into(), token(id)), ("Request".into(), Tag::Compound(request)),
                ].into())]))].into())),
                entry(2, factory(33, [("List".into(), Tag::List(vec![Tag::Compound([
                    ("Token".into(), token(resolver)), ("Resolver".into(), factory(25, [
                        ("Token".into(), token(resolver)),
                        ("Location".into(), factory(1, [("Pos".into(), Tag::Long(0))].into())),
                        ("Requests".into(), Tag::List(vec![])), ("Delays".into(), Tag::List(vec![])),
                        ("future".into(), Tag::Long(123)),
                    ].into())),
                ].into())]))].into())),
                entry(3, factory(35, [("List".into(), Tag::List(vec![]))].into())),
            ]))].into())),
        ].into();
        let colony = Compound::new();
        let world = ColonyRequestWorld::new(&colony);
        let mut model = load_request_manager(&nbt, &world).unwrap();
        let request_id = model.imported_tokens.token(id).unwrap();
        let resolver_id = model.imported_tokens.token(resolver).unwrap();
        assert_eq!(model.assign(&world, request_id, &[]), Some(resolver_id));
        let saved = save_request_manager(&model).unwrap();
        let loaded = load_request_manager(&saved, &world).unwrap();
        assert_eq!(loaded.resolver_for(request_id), Some(resolver_id));
        assert_eq!(loaded.retrying[&request_id], (1, 1200));
        let wrapper = RequestNbt::read(&saved).unwrap();
        let resolver = wrapper.resolver(resolver).unwrap().unwrap();
        assert_eq!(compound_field(resolver, "Data").unwrap().get(&"future".into()), Some(&Tag::Long(123)));
    }

    #[test]
    fn request_manager_clone_preserves_full_uuid_mapping() {
        let mut manager = minecolonies_colony::requests::RequestManager::default();
        let first = (1_u128 << 100) | 9;
        let second = (2_u128 << 100) | 9;
        let a = manager.import_uuid(first).unwrap();
        let b = manager.import_uuid(second).unwrap();
        let created = manager.add_resolver(
            minecolonies_colony::requests::ResolverKind::Building, [0, 0, 0]);
        assert_ne!(manager.import_uuid(first + 1).unwrap(), created);
        let copy = manager.clone();
        assert_ne!(a, b);
        assert_eq!(copy.imported_tokens.uuid(a), Some(first));
        assert_eq!(copy.imported_tokens.uuid(b), Some(second));
        let decoded = minecolonies_colony::requests::RequestManager::from_json(&manager.to_json()).unwrap();
        assert_eq!(decoded.imported_tokens.uuid(a), Some(first));
        assert_eq!(decoded.imported_tokens.uuid(b), Some(second));
    }

    #[test]
    fn request_manager_rejects_duplicate_imported_uuid_mapping() {
        let manager = minecolonies_colony::requests::RequestManager::default();
        let mut json = manager.to_json();
        json["imported_tokens"] = serde_json::json!([[1, [1, 9]], [2, [1, 9]]]);
        assert!(minecolonies_colony::requests::RequestManager::from_json(&json).is_none());
    }

    #[test]
    fn request_nbt_retains_non_utf8_java_string_units() {
        let Tag::String(mut string) = Tag::String("".into()) else { panic!() };
        string.0 = vec![0xd800, b'a' as u16];
        let original = Tag::Compound([(string.clone(), Tag::String(string))].into());
        assert_eq!(restore_nbt(&retain_nbt(&original)), original);
    }

    #[test]
    fn colony_request_world_reads_building_identity_and_level() {
        let colony: Compound = [("buildingManager".into(), Tag::Compound([
            ("buildings".into(), Tag::List(vec![Tag::Compound([
                ("location".into(), Tag::Compound([
                    ("x".into(), Tag::Int(1)), ("y".into(), Tag::Int(2)), ("z".into(), Tag::Int(3)),
                ].into())),
                ("type".into(), Tag::String("minecolonies:warehouse".into())),
                ("level".into(), Tag::Int(4)),
            ].into())])),
        ].into()))].into();
        let world = ColonyRequestWorld::new(&colony);
        assert!(world.is_warehouse([1, 2, 3]));
        assert_eq!(world.building_level([1, 2, 3]), 4);
        assert!(!world.is_warehouse([1, 2, 4]));
        assert_eq!(world.building_level([1, 2, 4]), 0);
        assert!(!world.has_couriers([1, 2, 3]));
        assert!(!world.is_loaded([1, 2, 3]));
    }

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

    fn typed_request_fixture(id: i16, requested: Compound) -> Compound {
        let Tag::Compound(result) = factory(id, [
            ("Token".into(), token(u128::MAX)),
            ("State".into(), Tag::Int(3)),
            ("Children".into(), Tag::List(vec![])),
            ("Requester".into(), Tag::Compound(Compound::new())),
            ("Requested".into(), Tag::Compound(requested)),
            ("Deliveries".into(), Tag::List(vec![])),
            ("future".into(), Tag::Long(123)),
        ].into()) else { unreachable!() };
        result
    }

    #[test]
    fn request_job_removal_fails_assigned_tasks_and_rejects_missing_crafter_tokens() {
        let store_id = 7_u128;
        let request_id = (1_u128 << 96) | 8;
        let original: Compound = [("DataStores".into(), factory(40, [
            ("List".into(), Tag::List(vec![Tag::Compound([
                ("Token".into(), token(store_id)),
                ("Value".into(), factory(39, [
                    ("Token".into(), token(store_id)), ("List".into(), Tag::List(vec![token(request_id)])),
                    ("AssignedList".into(), Tag::List(vec![token(request_id)])),
                ].into())),
            ].into())])),
        ].into()))].into();
        let source = RequestNbt::read(&original).unwrap();
        let mut manager = RequestManager::default();
        let id = manager.import_uuid(request_id).unwrap();
        manager.requests.insert(id, Request {
            id, requester: Requester::Building([0, 0, 0]), request: Requestable::Opaque,
            state: RequestState::InProgress, parent: None, children: vec![], deliveries: vec![],
        });
        let colony = Compound::new();
        let world = ColonyRequestWorld::new(&colony);
        fail_job_requests(&source, &mut manager, &world, store_id, JobStoreKind::Crafter).unwrap();
        assert!(manager.requests.is_empty());
        let before = manager.clone();
        assert_eq!(fail_job_requests(&source, &mut manager, &world, store_id, JobStoreKind::Crafter),
                   Err("assigned crafter request missing"));
        assert_eq!(manager, before);
    }

    #[test]
    fn request_manager_roundtrip_retains_uuid_and_opaque_fields() {
        let request_id = (1_u128 << 100) | 9;
        let resolver_id = (2_u128 << 100) | 9;
        let loc = factory(1, [("Pos".into(), Tag::Long(0))].into());
        let mut request = typed_request_fixture(13, [("Count".into(), Tag::Int(4))].into());
        let Tag::Compound(data) = request.get_mut(&"Data".into()).unwrap() else { panic!() };
        data.insert("Token".into(), token(request_id));
        data.insert("Requester".into(), factory(14, [
            ("Id".into(), token(90)),
            ("Location".into(), factory(1, [("Pos".into(), Tag::Long(1_i64 << 38))].into())),
        ].into()));
        data.insert("Deliveries".into(), Tag::List(vec![Tag::Compound([
            ("id".into(), Tag::String("minecraft:stone".into())), ("Count".into(), Tag::Byte(2)),
            ("future".into(), Tag::Int(44)),
        ].into())]));
        let entry = |id, value| Tag::Compound([("Token".into(), token(id)), ("Value".into(), value)].into());
        let original: Compound = [
            ("RequestIdentitiesStoreId".into(), token(1)),
            ("RequestResolverIdentitiesStoreId".into(), token(2)),
            ("RequestResolverAssignmentsStoreId".into(), token(3)),
            ("ProviderAssignmentsStoreId".into(), token(5)),
            ("RequestableTypeAssignmentsStoreId".into(), token(6)),
            ("PlayerRequestResolverId".into(), token(92)),
            ("future".into(), Tag::LongArray(vec![1, -7])),
            ("DataStores".into(), factory(40, [("List".into(), Tag::List(vec![
                entry(1, factory(32, [("List".into(), Tag::List(vec![Tag::Compound([
                    ("Token".into(), token(request_id)), ("Request".into(), Tag::Compound(request)),
                ].into())]))].into())),
                entry(2, factory(33, [("List".into(), Tag::List(vec![
                    Tag::Compound([
                        ("Token".into(), token(resolver_id)), ("Resolver".into(), factory(23, [
                            ("Token".into(), token(resolver_id)), ("Location".into(), loc.clone()),
                        ].into())),
                    ].into()),
                    Tag::Compound([
                        ("Token".into(), token(92)), ("Resolver".into(), factory(24, [
                            ("Token".into(), token(92)), ("Location".into(), loc.clone()),
                            ("Requests".into(), Tag::List(vec![])),
                        ].into())),
                    ].into()),
                ]))].into())),
                entry(3, factory(35, [("List".into(), Tag::List(vec![Tag::Compound([
                    ("Token".into(), token(resolver_id)), ("List".into(), Tag::List(vec![token(request_id)])),
                ].into())]))].into())),
                entry(4, factory(37, [
                    ("OpenRequestByCitizen".into(), Tag::List(vec![Tag::Compound([
                        ("Token".into(), factory(30, [("Value".into(), Tag::Int(-1))].into())),
                        ("List".into(), Tag::List(vec![token(request_id)])),
                    ].into())])),
                    ("CompletedRequestByCitizen".into(), Tag::List(vec![])),
                    ("CitizenByOpenRequest".into(), Tag::List(vec![Tag::Compound([
                        ("Token".into(), token(request_id)),
                        ("Value".into(), factory(30, [("Value".into(), Tag::Int(-1))].into())),
                    ].into())])),
                    ("OpenRequestByRequestableType".into(), Tag::List(vec![])),
                ].into())),
                entry(5, factory(34, [("List".into(), Tag::List(vec![Tag::Compound([
                    ("Token".into(), token(91)), ("List".into(), Tag::List(vec![token(resolver_id)])),
                ].into())]))].into())),
                entry(6, factory(36, [("List".into(), Tag::List(vec![Tag::Compound([
                    ("Token".into(), Tag::Compound(Compound::new())),
                    ("List".into(), Tag::List(vec![token(resolver_id)])),
                ].into())]))].into())),
                entry(8, factory(37, [
                    ("OpenRequestByCitizen".into(), Tag::List(vec![])),
                    ("CompletedRequestByCitizen".into(), Tag::List(vec![])),
                    ("CitizenByOpenRequest".into(), Tag::List(vec![])),
                    ("OpenRequestByRequestableType".into(), Tag::List(vec![])),
                ].into())),
            ]))].into())),
        ].into();
        let colony = Compound::new();
        let world = ColonyRequestWorld::new(&colony);
        let mut manager = load_request_manager(&original, &world).unwrap();
        assert_eq!(save_request_manager(&manager).unwrap(), original);
        let mut cancelled = manager.clone();
        let cancelled_id = *cancelled.requests.keys().next().unwrap();
        cancelled.update_state(&world, cancelled_id, RequestState::Cancelled);
        let cancelled_nbt = save_request_manager(&cancelled).unwrap();
        let restored = load_request_manager(&cancelled_nbt, &world).unwrap();
        assert!(restored.requests.is_empty());
        let indexes = RequestNbt::read(&cancelled_nbt).unwrap();
        assert_eq!(indexes.building_requests(4, -1).unwrap(), (vec![], vec![]));
        assert_eq!(indexes.assigned_resolver(request_id).unwrap(), None);
        let mut job_source = RequestNbt::read(&original).unwrap();
        job_source.ensure_job_store(7, JobStoreKind::Crafter).unwrap();
        let job = job_source.store_mut(7).unwrap();
        let job = factory_data_mut(job, 39, ".StandardRequestSystemCrafterJobDataStore").unwrap();
        job.insert("AssignedList".into(), Tag::List(vec![token(request_id)]));
        let job_colony: Compound = [
            ("id".into(), Tag::Int(7)),
            ("requestManager".into(), Tag::Compound(job_source.write())),
        ].into();
        let mut colonies = crate::colony_manager::ColonyManager {
            colonies: vec![job_colony], ..Default::default()
        };
        colonies.fail_job_requests(7, 7, JobStoreKind::Crafter).unwrap();
        let Some(Tag::Compound(saved)) = colonies.colonies[0].get(&"requestManager".into()) else { panic!() };
        let cleaned = RequestNbt::read(saved).unwrap();
        assert!(cleaned.request(request_id).unwrap().is_none());
        let job = cleaned.store(7).unwrap().unwrap();
        let job = factory_data(job, 39, ".StandardRequestSystemCrafterJobDataStore").unwrap();
        assert_eq!(job.get(&"AssignedList".into()), Some(&Tag::List(vec![])));
        let mut removed_provider = manager.clone();
        let resolver = removed_provider.resolvers[0].id;
        removed_provider.assignments.clear();
        removed_provider.remove_resolver(resolver).unwrap();
        let removed_nbt = save_request_manager(&removed_provider).unwrap();
        let reloaded = load_request_manager(&removed_nbt, &world).unwrap();
        assert_eq!(reloaded.resolvers.len(), 1);
        assert_eq!(reloaded.resolvers[0].kind, ResolverKind::Player);
        assert!(reloaded.assignments.is_empty());
        assert!(RequestNbt::read(&removed_nbt).unwrap().provider_resolvers(91).unwrap().is_empty());
        let mut removing_colony: Compound = [
            ("id".into(), Tag::Int(1)),
            ("requestManager".into(), Tag::Compound(original.clone())),
            ("buildingManager".into(), Tag::Compound([("buildings".into(), Tag::List(vec![
                Tag::Compound([
                    ("location".into(), Tag::Compound([
                        ("x".into(), Tag::Int(0)), ("y".into(), Tag::Int(0)), ("z".into(), Tag::Int(0)),
                    ].into())),
                    ("DataStoreToken".into(), token(8)),
                    ("Requestor".into(), factory(14, [("Id".into(), token(91))].into())),
                ].into()),
            ]))].into())),
        ].into();
        assert_eq!(remove_building_provider(&mut removing_colony, [0, 0, 0]), Ok(true));
        let Some(Tag::Compound(saved)) = removing_colony.get(&"requestManager".into()) else { panic!() };
        let world = ColonyRequestWorld::new(&removing_colony);
        let reassigned = load_request_manager(saved, &world).unwrap();
        let request = *reassigned.requests.keys().next().unwrap();
        let player = reassigned.player_resolver().unwrap();
        assert_eq!(reassigned.resolver_for(request), Some(player));
        assert_eq!(reassigned.player_requests, vec![request]);
        let data = RequestNbt::read(saved).unwrap();
        assert!(data.store(8).unwrap().is_none());
        assert!(data.provider_resolvers(91).unwrap().is_empty());
        let request = manager.requests.values_mut().next().unwrap();
        request.state = RequestState::InProgress;
        request.request = Requestable::Burnable { count: 7 };
        request.deliveries[0].1 = 3;
        let saved = save_request_manager(&manager).unwrap();
        let loaded = load_request_manager(&saved, &world).unwrap();
        let restored = loaded.requests.values().next().unwrap();
        assert_eq!(restored.state, RequestState::InProgress);
        assert_eq!(restored.request, Requestable::Burnable { count: 7 });
        assert_eq!(restored.deliveries, vec![(ItemKey::new("minecraft:stone"), 3)]);
        let envelope = RequestNbt::read(&saved).unwrap();
        let data = compound_field(envelope.request(request_id).unwrap().unwrap(), "Data").unwrap();
        let Some(Tag::List(stacks)) = data.get(&"Deliveries".into()) else { panic!() };
        let Tag::Compound(stack) = &stacks[0] else { panic!() };
        assert_eq!(stack.get(&"future".into()), Some(&Tag::Int(44)));
        assert_eq!(loaded.imported_tokens.uuid(restored.id), Some(request_id));
        assert!(loaded.resolver_for(restored.id).is_some());
        assert_eq!(saved.get(&"future".into()), original.get(&"future".into()));
        let mut unassigned = loaded.clone();
        let request = *unassigned.requests.keys().next().unwrap();
        let resolver = unassigned.resolver_for(request).unwrap();
        unassigned.assignments.get_mut(&resolver).unwrap().clear();
        let saved = save_request_manager(&unassigned).unwrap();
        let mut reloaded = load_request_manager(&saved, &world).unwrap();
        let request = *reloaded.requests.keys().next().unwrap();
        assert_eq!(reloaded.resolver_for(request), None);
        let resolver = reloaded.resolvers[0].id;
        reloaded.assignments.entry(resolver).or_default().push(request);
        let saved = save_request_manager(&reloaded).unwrap();
        let reloaded = load_request_manager(&saved, &world).unwrap();
        let request = *reloaded.requests.keys().next().unwrap();
        assert_eq!(reloaded.resolver_for(request), Some(reloaded.resolvers[0].id));
        let mut orphan_source = RequestNbt::read(&original).unwrap();
        let store = orphan_source.store_mut(3).unwrap();
        let store = factory_data_mut(store, 35, ".StandardRequestResolverRequestAssignmentDataStore").unwrap();
        let Some(Tag::List(entries)) = store.get_mut(&"List".into()) else { panic!() };
        let Tag::Compound(entry) = &mut entries[0] else { panic!() };
        let Some(Tag::List(requests)) = entry.get_mut(&"List".into()) else { panic!() };
        requests.push(token(0xdead));
        let mut orphan = load_request_manager(&orphan_source.write(), &world).unwrap();
        orphan.assignments.clear();
        assert_eq!(save_request_manager(&orphan), Err("orphan request assignment"));
    }

    #[test]
    fn tool_request_roundtrip_preserves_extensions_and_updates_model_fields() {
        let input = typed_request_fixture(10, [
            ("Type".into(), Tag::String("minecolonies:axe".into())),
            ("MinLevel".into(), Tag::Int(1)), ("MaxLevel".into(), Tag::Int(3)),
            ("Result".into(), Tag::Compound([("future".into(), Tag::Long(7))].into())),
        ].into());
        let mut record = TypedRequestRecord::read(&input).unwrap();
        assert_eq!(record.write(), Some(input));
        record.requested = Some(Requestable::Tool { class: "minecolonies:pickaxe".into(), min_level: 2, max_level: 4 });
        let saved = record.write().unwrap();
        assert_eq!(TypedRequestRecord::read(&saved).unwrap().requested, record.requested);
        let payload = compound_field(compound_field(&saved, "Data").unwrap(), "Requested").unwrap();
        assert!(payload.contains_key(&"Result".into()));
    }

    #[test]
    fn burnable_request_roundtrip_preserves_extensions_and_updates_count() {
        let input = typed_request_fixture(13, [
            ("Count".into(), Tag::Int(10)), ("future".into(), Tag::Byte(1)),
        ].into());
        let mut record = TypedRequestRecord::read(&input).unwrap();
        assert_eq!(record.write(), Some(input));
        record.requested = Some(Requestable::Burnable { count: 5 });
        let saved = record.write().unwrap();
        assert_eq!(TypedRequestRecord::read(&saved).unwrap().requested, record.requested);
        assert_eq!(compound_field(compound_field(&saved, "Data").unwrap(), "Requested").unwrap().get(&"future".into()), Some(&Tag::Byte(1)));
    }

    #[test]
    fn tag_request_roundtrip_supports_legacy_size() {
        let input = typed_request_fixture(7, [
            ("Tag".into(), Tag::String("minecraft:logs".into())),
            ("size".into(), Tag::Int(8)), ("future".into(), Tag::Byte(1)),
        ].into());
        let mut record = TypedRequestRecord::read(&input).unwrap();
        assert_eq!(record.requested, Some(Requestable::Tag { tag: "minecraft:logs".into(), count: 8, min_count: 8 }));
        assert_eq!(record.write(), Some(input));
        record.requested = Some(Requestable::Tag { tag: "minecraft:planks".into(), count: 9, min_count: 2 });
        let saved = record.write().unwrap();
        assert_eq!(TypedRequestRecord::read(&saved).unwrap().requested, record.requested);
    }

    #[test]
    fn pickup_request_roundtrip_preserves_day_and_quantity() {
        let input = typed_request_fixture(9, [
            ("Priority".into(), factory(30, [("Value".into(), Tag::Int(4))].into())),
            ("day".into(), factory(30, [("Value".into(), Tag::Int(12))].into())),
            ("qty".into(), factory(30, [("Value".into(), Tag::Int(21))].into())),
        ].into());
        let mut record = TypedRequestRecord::read(&input).unwrap();
        assert_eq!(record.write(), Some(input));
        record.requested = Some(Requestable::Pickup { priority: 9 });
        let saved = record.write().unwrap();
        assert_eq!(TypedRequestRecord::read(&saved).unwrap().requested, record.requested);
        let payload = compound_field(compound_field(&saved, "Data").unwrap(), "Requested").unwrap();
        assert!(payload.contains_key(&"day".into()));
        assert!(payload.contains_key(&"qty".into()));
    }

    #[test]
    fn delivery_request_roundtrips_and_updates_typed_fields() {
        let loc = |pos| {
            let Tag::Compound(mut wrapper) = factory(1, [("Pos".into(), Tag::Long(0)), ("future".into(), Tag::Int(9))].into()) else { panic!() };
            write_location(&mut wrapper, pos).unwrap();
            Tag::Compound(wrapper)
        };
        let input = typed_request_fixture(8, [
            ("Start".into(), loc([-1, 64, 17])), ("Target".into(), loc([4, -20, -8])),
            ("Stack".into(), Tag::Compound([
                ("id".into(), Tag::String("minecraft:stone".into())), ("Count".into(), Tag::Byte(4)),
                ("future".into(), Tag::Int(1)),
            ].into())),
            ("Priority".into(), factory(30, [("Value".into(), Tag::Int(5))].into())),
        ].into());
        let mut record = TypedRequestRecord::read(&input).unwrap();
        assert_eq!(record.write(), Some(input));
        let Some(Requestable::Delivery { start, count, priority, .. }) = &mut record.requested else { panic!() };
        *start = [10, 20, 30];
        *count = 7;
        *priority = 8;
        let saved = record.write().unwrap();
        assert_eq!(TypedRequestRecord::read(&saved).unwrap().requested, record.requested);
        let data = compound_field(compound_field(&saved, "Data").unwrap(), "Requested").unwrap();
        assert_eq!(compound_field(data, "Stack").unwrap().get(&"future".into()), Some(&Tag::Int(1)));
    }

    #[test]
    fn stack_request_roundtrip_and_metadata_fallback() {
        let input = typed_request_fixture(5, [
            ("Stack".into(), Tag::Compound([("id".into(), Tag::String("minecraft:stone".into())), ("Count".into(), Tag::Byte(1))].into())),
            ("Count".into(), Tag::Int(16)), ("MinCount".into(), Tag::Int(4)),
            ("MatchNBT".into(), Tag::Byte(0)),
        ].into());
        let mut record = TypedRequestRecord::read(&input).unwrap();
        assert_eq!(record.write(), Some(input.clone()));
        let Some(Requestable::Stack { count, .. }) = &mut record.requested else { panic!() };
        *count = 20;
        assert_eq!(TypedRequestRecord::read(&record.write().unwrap()).unwrap().requested, record.requested);
        let mut tagged = input;
        let Tag::Compound(data) = tagged.get_mut(&"Data".into()).unwrap() else { panic!() };
        let Tag::Compound(req) = data.get_mut(&"Requested".into()).unwrap() else { panic!() };
        let Tag::Compound(stack) = req.get_mut(&"Stack".into()).unwrap() else { panic!() };
        stack.insert("tag".into(), Tag::Compound(Compound::new()));
        let opaque = TypedRequestRecord::read(&tagged).unwrap();
        assert_eq!(opaque.requested, None);
        assert_eq!(opaque.write(), Some(tagged));
    }

    #[test]
    fn food_request_roundtrip_preserves_exclusion_stacks() {
        let input = typed_request_fixture(11, [
            ("Count".into(), Tag::Int(3)), ("MinNutrition".into(), Tag::Int(4)),
            ("Exclusion".into(), Tag::List(vec![Tag::Compound([
                ("id".into(), Tag::String("minecraft:apple".into())), ("Count".into(), Tag::Byte(1))
            ].into())])),
        ].into());
        let mut record = TypedRequestRecord::read(&input).unwrap();
        assert_eq!(record.write(), Some(input));
        let Some(Requestable::Food { count, .. }) = &mut record.requested else { panic!() };
        *count = 6;
        assert_eq!(TypedRequestRecord::read(&record.write().unwrap()).unwrap().requested, record.requested);
    }

    #[test]
    fn unknown_request_roundtrips_opaque_without_interpreting_payload() {
        let input = typed_request_fixture(300, [("future".into(), Tag::LongArray(vec![1, -2]))].into());
        let record = TypedRequestRecord::read(&input).unwrap();
        assert_eq!(record.requested, None);
        assert_eq!(record.write(), Some(input));
    }

    #[test]
    fn opaque_request_common_fields_can_change_without_losing_payload() {
        let input = typed_request_fixture(300, [("future".into(), Tag::LongArray(vec![1, -2]))].into());
        let mut record = TypedRequestRecord::read(&input).unwrap();
        record.record.state = 4;
        record.record.parent = Some(u128::MAX - 1);
        record.record.children = vec![u128::MAX - 2];
        let saved = record.write().unwrap();
        let loaded = TypedRequestRecord::read(&saved).unwrap();
        assert_eq!(loaded.record.state, 4);
        assert_eq!(loaded.record.parent, record.record.parent);
        assert_eq!(loaded.record.children, record.record.children);
        assert_eq!(compound_field(compound_field(&saved, "Data").unwrap(), "Requested").unwrap(),
                   compound_field(compound_field(&input, "Data").unwrap(), "Requested").unwrap());
    }

    #[test]
    fn recognizes_java_resolver_factories_without_claiming_callback_support() {
        assert_eq!(RESOLVER_FACTORIES.len(), 12);
        for &(id, suffix) in RESOLVER_FACTORIES {
            let numeric: Compound = [
                ("NType".into(), Tag::Short(id)),
                ("Data".into(), Tag::Compound(Compound::default())),
            ].into();
            assert_eq!(resolver_factory_id(&numeric), Some(id));
            let named: Compound = [
                ("Type".into(), Tag::String(format!("example{suffix}").as_str().into())),
                ("Data".into(), Tag::Compound(Compound::default())),
            ].into();
            assert_eq!(resolver_factory_id(&named), Some(id));
        }
        let invalid: Compound = [
            ("NType".into(), Tag::Short(99)),
            ("Type".into(), Tag::String("example.StandardPlayerRequestResolver".into())),
            ("Data".into(), Tag::Compound(Compound::default())),
        ].into();
        assert_eq!(resolver_factory_id(&invalid), None);
    }

    #[test]
    fn resolves_full_width_assignment_and_refuses_duplicate_assignment() {
        let request = (1_u128 << 100) | 9;
        let resolver = (2_u128 << 100) | 9;
        let assignment = |owner, requests| Tag::Compound([
            ("Token".into(), token(owner)), ("List".into(), Tag::List(requests)),
        ].into());
        let store_entry = |id, value| Tag::Compound([
            ("Token".into(), token(id)), ("Value".into(), value),
        ].into());
        let manager: Compound = [
            ("RequestResolverAssignmentsStoreId".into(), token(1)),
            ("RequestResolverIdentitiesStoreId".into(), token(2)),
            ("DataStores".into(), factory(40, [("List".into(), Tag::List(vec![
                store_entry(1, factory(35, [("List".into(), Tag::List(vec![
                    assignment(resolver, vec![token(request)]),
                ]))].into())),
                store_entry(2, factory(33, [("List".into(), Tag::List(vec![Tag::Compound([
                    ("Token".into(), token(resolver)), ("Resolver".into(), factory(24, [
                        ("future".into(), Tag::Long(44)),
                    ].into())),
                ].into())]))].into())),
            ]))].into())),
        ].into();
        let mut loaded = RequestNbt::read(&manager).unwrap();
        assert_eq!(loaded.assigned_resolver(request), Ok(Some(resolver)));
        assert_eq!(loaded.assigned_resolver(9), Ok(None));
        assert_eq!(resolver_factory_id(loaded.resolver(resolver).unwrap().unwrap()), Some(24));
        assert_eq!(loaded.write(), manager);
        let store = loaded.store_mut(1).unwrap();
        let data = factory_data_mut(store, 35, ".StandardRequestResolverRequestAssignmentDataStore").unwrap();
        let Some(Tag::List(items)) = data.get_mut(&"List".into()) else { panic!() };
        items.push(assignment(77, vec![token(request)]));
        let before = loaded.write();
        assert_eq!(loaded.assigned_resolver(request), Err("duplicate request assignment"));
        assert_eq!(loaded.write(), before);
    }

    #[test]
    fn generated_tokens_are_uuid_v4_and_roundtrip_without_truncation() {
        let mut random = mod_api::LegacyRandom::new(1);
        let a = new_token(&mut random);
        let b = new_token(&mut random);
        assert_ne!(a, b);
        assert_eq!((a >> 76) & 0xf, 4);
        assert_eq!((a >> 62) & 0x3, 2);
        let Tag::Compound(encoded) = serialized_token(a) else { panic!() };
        assert_eq!(read_token(&encoded), Some(a));
    }

    #[test]
    fn allocation_skips_token_used_elsewhere_in_colony() {
        let mut random = mod_api::LegacyRandom::new(42);
        let first = new_token(&mut mod_api::LegacyRandom::new(42));
        let mut colony: Compound = [
            ("other".into(), token(first)),
            ("requestManager".into(), Tag::Compound([
                ("DataStores".into(), factory(40, [("List".into(), Tag::List(vec![]))].into())),
            ].into())),
        ].into();
        let Tag::Compound(allocated) = allocate_job_store(&mut colony, JobStoreKind::Crafter, &mut random).unwrap() else { panic!() };
        assert_ne!(read_token(&allocated), Some(first));
        assert_eq!(colony.get(&"other".into()), Some(&token(first)));
    }

    #[test]
    fn lazily_creates_java_job_stores_and_refuses_wrong_kind_without_mutation() {
        let original: Compound = [
            ("future".into(), Tag::Long(42)),
            ("DataStores".into(), factory(40, [
                ("List".into(), Tag::List(vec![])), ("future".into(), Tag::Int(5)),
            ].into())),
        ].into();
        let mut manager = RequestNbt::read(&original).unwrap();
        let crafter = (1_u128 << 96) | 7;
        let delivery = (2_u128 << 96) | 7;
        assert!(manager.ensure_job_store(crafter, JobStoreKind::Crafter).unwrap());
        assert!(!manager.ensure_job_store(crafter, JobStoreKind::Crafter).unwrap());
        assert!(manager.ensure_job_store(delivery, JobStoreKind::Delivery).unwrap());
        let store = manager.store(crafter).unwrap().unwrap();
        let data = factory_data(store, 39, ".StandardRequestSystemCrafterJobDataStore").unwrap();
        assert_eq!(token_value(compound_field(data, "Token").unwrap()), Some(crafter));
        assert_eq!(data.get(&"List".into()), Some(&Tag::List(vec![])));
        assert_eq!(data.get(&"AssignedList".into()), Some(&Tag::List(vec![])));
        let store = manager.store(delivery).unwrap().unwrap();
        let data = factory_data(store, 38, ".StandardRequestSystemDeliveryManJobDataStore").unwrap();
        assert_eq!(data.get(&"OngoingList".into()), Some(&Tag::List(vec![])));
        let before = manager.write();
        assert!(manager.ensure_job_store(crafter, JobStoreKind::Delivery).is_err());
        assert_eq!(manager.write(), before);
        assert_eq!(manager.write().get(&"future".into()), Some(&Tag::Long(42)));
    }

    #[test]
    fn removes_only_idle_job_stores_and_preserves_unrelated_data() {
        let original: Compound = [("DataStores".into(), factory(40, [
            ("List".into(), Tag::List(vec![])), ("future".into(), Tag::Int(11)),
        ].into()))].into();
        let mut manager = RequestNbt::read(&original).unwrap();
        manager.ensure_job_store(10, JobStoreKind::Crafter).unwrap();
        manager.ensure_job_store(11, JobStoreKind::Delivery).unwrap();
        let store = manager.store_mut(10).unwrap();
        let data = factory_data_mut(store, 39, ".StandardRequestSystemCrafterJobDataStore").unwrap();
        data.insert("AssignedList".into(), Tag::List(vec![token(42)]));
        let before = manager.write();
        assert!(manager.remove_idle_job_store(10, JobStoreKind::Crafter).is_err());
        assert_eq!(manager.write(), before);
        assert!(manager.remove_idle_job_store(11, JobStoreKind::Delivery).unwrap());
        assert!(!manager.remove_idle_job_store(11, JobStoreKind::Delivery).unwrap());
        assert!(manager.store(10).unwrap().is_some());
        assert!(manager.store(11).unwrap().is_none());
        let stores = compound_field(&manager.original, "DataStores").unwrap();
        let data = factory_data(stores, 40, ".StandardDataStoreManager").unwrap();
        assert_eq!(data.get(&"future".into()), Some(&Tag::Int(11)));
    }

    #[test]
    fn delivery_store_removal_only_discards_verified_missing_queue_requests() {
        let identity = 1;
        let active = (1_u128 << 96) | 42;
        let manager: Compound = [
            ("RequestIdentitiesStoreId".into(), token(identity)),
            ("DataStores".into(), factory(40, [("List".into(), Tag::List(vec![Tag::Compound([
                ("Token".into(), token(identity)),
                ("Value".into(), factory(32, [("List".into(), Tag::List(vec![Tag::Compound([
                    ("Token".into(), token(active)),
                    ("Request".into(), factory(8, Compound::default())),
                ].into())]))].into())),
            ].into())]))].into())),
        ].into();
        let mut manager = RequestNbt::read(&manager).unwrap();
        manager.ensure_job_store(10, JobStoreKind::Delivery).unwrap();
        let store = manager.store_mut(10).unwrap();
        let store = factory_data_mut(store, 38, ".StandardRequestSystemDeliveryManJobDataStore").unwrap();
        store.insert("List".into(), Tag::List(vec![token(active)]));
        let before = manager.write();
        assert_eq!(manager.remove_idle_job_store(10, JobStoreKind::Delivery), Err("job store has active requests"));
        assert_eq!(manager.write(), before);
        let store = manager.store_mut(10).unwrap();
        let store = factory_data_mut(store, 38, ".StandardRequestSystemDeliveryManJobDataStore").unwrap();
        store.insert("List".into(), Tag::List(vec![token(42)]));
        store.insert("OngoingList".into(), Tag::List(vec![token(42)]));
        let before = manager.write();
        assert!(manager.remove_idle_job_store(10, JobStoreKind::Delivery).is_err());
        assert_eq!(manager.write(), before);
        let store = manager.store_mut(10).unwrap();
        let store = factory_data_mut(store, 38, ".StandardRequestSystemDeliveryManJobDataStore").unwrap();
        store.insert("OngoingList".into(), Tag::List(vec![]));
        assert_eq!(manager.remove_idle_job_store(10, JobStoreKind::Delivery), Ok(true));
        assert!(manager.store(10).unwrap().is_none());
        assert!(manager.request(active).unwrap().is_some());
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
    fn registers_request_without_replacing_extensions_and_rejects_duplicate_token() {
        let identity = 77;
        let id = (1_u128 << 110) | 19;
        let wrapper = match factory(5, [
            ("Token".into(), token(id)),
            ("State".into(), Tag::Int(0)),
            ("Requester".into(), factory(14, [("Id".into(), token(5))].into())),
            ("Requested".into(), Tag::Compound([("future".into(), Tag::Int(7))].into())),
            ("Children".into(), Tag::List(vec![])),
            ("Deliveries".into(), Tag::List(vec![])),
            ("extension".into(), Tag::Long(99)),
        ].into()) { Tag::Compound(value) => value, _ => unreachable!() };
        let manager: Compound = [
            ("RequestIdentitiesStoreId".into(), token(identity)),
            ("DataStores".into(), factory(40, [("List".into(), Tag::List(vec![Tag::Compound([
                ("Token".into(), token(identity)),
                ("Value".into(), factory(32, [("List".into(), Tag::List(vec![]))].into())),
            ].into())]))].into())),
        ].into();
        let mut manager = RequestNbt::read(&manager).unwrap();
        assert_eq!(manager.register_request(wrapper.clone()), Ok(id));
        assert_eq!(manager.request(id), Ok(Some(&wrapper)));
        let before = manager.write();
        assert_eq!(manager.register_request(wrapper), Err("request already registered"));
        assert_eq!(manager.write(), before);
        assert_eq!(manager.register_request(Compound::default()), Err("invalid request"));
        assert_eq!(manager.write(), before);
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
    fn cancels_only_safe_root_requests_and_keeps_unrelated_nbt() {
        let (identity, assignments, building, request_id, requester) = (1_u128, 2_u128, 3_u128, (1_u128 << 96) | 4, 55_u128);
        let record = factory(19, [
            ("Token".into(), token(request_id)), ("State".into(), Tag::Int(1)),
            ("Requester".into(), factory(14, [("Id".into(), token(requester))].into())),
            ("Requested".into(), Tag::Compound(Compound::default())),
            ("Children".into(), Tag::List(vec![])), ("Deliveries".into(), Tag::List(vec![])),
        ].into());
        let identities: Compound = [("List".into(), Tag::List(vec![Tag::Compound([
            ("Token".into(), token(request_id)), ("Request".into(), record),
        ].into())]))].into();
        let building_data: Compound = [
            ("OpenRequestByCitizen".into(), Tag::List(vec![Tag::Compound([
                ("Token".into(), factory(30, [("Value".into(), Tag::Int(7))].into())),
                ("List".into(), Tag::List(vec![token(request_id)])),
            ].into())])),
            ("CompletedRequestByCitizen".into(), Tag::List(vec![])),
            ("CitizenByOpenRequest".into(), Tag::List(vec![Tag::Compound([
                ("Token".into(), token(request_id)), ("Value".into(), factory(30, [("Value".into(), Tag::Int(7))].into())),
            ].into())])),
            ("OpenRequestByRequestableType".into(), Tag::List(vec![Tag::Compound([
                ("Token".into(), Tag::Compound(Compound::default())), ("List".into(), Tag::List(vec![token(request_id)])),
            ].into())])),
            ("future".into(), Tag::Long(99)),
        ].into();
        let entry = |id, value| Tag::Compound([("Token".into(), token(id)), ("Value".into(), value)].into());
        let original: Compound = [
            ("RequestIdentitiesStoreId".into(), token(identity)),
            ("RequestResolverAssignmentsStoreId".into(), token(assignments)),
            ("DataStores".into(), factory(40, [("List".into(), Tag::List(vec![
                entry(identity, factory(32, identities)),
                entry(assignments, factory(35, [("List".into(), Tag::List(vec![]))].into())),
                entry(building, factory(37, building_data)),
            ]))].into())),
        ].into();
        let mut manager = RequestNbt::read(&original).unwrap();
        assert_eq!(manager.requests_by_requester(requester), Ok(vec![request_id]));
        assert_eq!(manager.requests_by_requester((1_u128 << 100) | requester), Ok(vec![]));
        assert_eq!(manager.write(), original);
        let mut assigned = manager.clone();
        let store = assigned.store_mut(assignments).unwrap();
        let store = factory_data_mut(store, 35, ".StandardRequestResolverRequestAssignmentDataStore").unwrap();
        store.insert("List".into(), Tag::List(vec![Tag::Compound([
            ("Token".into(), token(88)), ("List".into(), Tag::List(vec![token(request_id)])),
        ].into())]));
        let before = assigned.write();
        assert_eq!(assigned.cancel_supported(building, 7, requester), Err("invalid resolver identities token"));
        assert_eq!(assigned.write(), before);
        let mut blocked: Compound = [
            ("requestManager".into(), Tag::Compound(before)),
            ("buildingManager".into(), Tag::Compound([("buildings".into(), Tag::List(vec![Tag::Compound([
                ("location".into(), Tag::Compound([("x".into(), Tag::Int(1)), ("y".into(), Tag::Int(2)), ("z".into(), Tag::Int(3))].into())),
                ("DataStoreToken".into(), token(building)),
                ("Requestor".into(), factory(14, [("Id".into(), token(requester))].into())),
            ].into())]))].into())),
        ].into();
        let before = blocked.clone();
        assert!(cancel_citizen_requests(&mut blocked, [1, 2, 3], 7).is_err());
        assert_eq!(blocked, before);

        let resolver_store_id = 5_u128;
        assigned.original.insert("PlayerRequestResolverId".into(), token(88));
        assigned.original.insert("RequestResolverIdentitiesStoreId".into(), token(resolver_store_id));
        let Some(Tag::Compound(stores)) = assigned.original.get_mut(&"DataStores".into()) else { panic!() };
        let stores = factory_data_mut(stores, 40, ".StandardDataStoreManager").unwrap();
        let Some(Tag::List(store_entries)) = stores.get_mut(&"List".into()) else { panic!() };
        store_entries.push(entry(resolver_store_id, factory(33, [("List".into(), Tag::List(vec![Tag::Compound([
            ("Token".into(), token(88)),
            ("Resolver".into(), factory(24, [("Requests".into(), Tag::List(vec![token(request_id)]))].into())),
        ].into())]))].into())));
        let mut warehouse = assigned.clone();
        warehouse.original.remove(&"PlayerRequestResolverId".into());
        let store = warehouse.store_mut(resolver_store_id).unwrap();
        let store = factory_data_mut(store, 33, ".StandardRequestResolversIdentitiesDataStore").unwrap();
        let Some(Tag::List(warehouse_entries)) = store.get_mut(&"List".into()) else { panic!() };
        let Tag::Compound(resolver) = &mut warehouse_entries[0] else { panic!() };
        resolver.insert("Resolver".into(), factory(17, Compound::default()));
        assert_eq!(warehouse.cancel_supported(building, 7, requester), Ok(vec![request_id]));
        assert_eq!(warehouse.request(request_id).unwrap(), None);

        for factory_id in [19, 20, 21, 23, 58] {
            let mut candidate = assigned.clone();
            candidate.original.remove(&"PlayerRequestResolverId".into());
            let store = candidate.store_mut(resolver_store_id).unwrap();
            let store = factory_data_mut(store, 33, ".StandardRequestResolversIdentitiesDataStore").unwrap();
            let Some(Tag::List(resolvers)) = store.get_mut(&"List".into()) else { panic!() };
            let Tag::Compound(resolver) = &mut resolvers[0] else { panic!() };
            resolver.insert("Resolver".into(), factory(factory_id, Compound::default()));
            assert_eq!(candidate.cancel_supported(building, 7, requester), Ok(vec![request_id]), "factory {factory_id}");
            assert_eq!(candidate.assigned_resolver(request_id), Ok(None));
            assert_eq!(candidate.request(request_id), Ok(None));
        }

        assert_eq!(assigned.cancel_supported(building, 7, requester), Ok(vec![request_id]));
        assert_eq!(assigned.request(request_id).unwrap(), None);
        let resolver_store = assigned.store(resolver_store_id).unwrap().unwrap();
        let resolver_store = factory_data(resolver_store, 33, ".StandardRequestResolversIdentitiesDataStore").unwrap();
        let Tag::Compound(resolver_entry) = &entries(resolver_store).unwrap()[0] else { panic!() };
        let resolver = factory_data(compound_field(resolver_entry, "Resolver").unwrap(), 24, ".StandardPlayerRequestResolver").unwrap();
        assert_eq!(resolver.get(&"Requests".into()), Some(&Tag::List(vec![])));
        assert_eq!(manager.cancel_supported(building, 7, requester), Ok(vec![request_id]));
        assert_eq!(manager.request(request_id).unwrap(), None);
        assert_eq!(manager.building_requests(building, 7), Ok((vec![], vec![])));
        let store = manager.store(building).unwrap().unwrap();
        assert_eq!(factory_data(store, 37, ".StandardRequestSystemBuildingDataStore").unwrap().get(&"future".into()), Some(&Tag::Long(99)));

        let mut colony: Compound = [
            ("requestManager".into(), Tag::Compound(original)),
            ("buildingManager".into(), Tag::Compound([("buildings".into(), Tag::List(vec![Tag::Compound([
                ("location".into(), Tag::Compound([("x".into(), Tag::Int(1)), ("y".into(), Tag::Int(2)), ("z".into(), Tag::Int(3))].into())),
                ("DataStoreToken".into(), token(building)),
                ("Requestor".into(), factory(14, [("Id".into(), token(requester))].into())),
            ].into())]))].into())),
            ("citizens".into(), Tag::List(vec![Tag::Compound([
                ("id".into(), Tag::Int(7)),
                ("job".into(), Tag::Compound([("asyncRequests".into(), Tag::List(vec![token(request_id)]))].into())),
            ].into())])),
        ].into();
        assert_eq!(cancel_citizen_requests(&mut colony, [1, 2, 3], 7), Ok(true));
        let citizen = crate::colony_manager::ColonyManager::citizens(&colony).unwrap().remove(0);
        let Some(Tag::Compound(job)) = citizen.get(&"job".into()) else { panic!() };
        assert_eq!(job.get(&"asyncRequests".into()), Some(&Tag::List(vec![])));
        let mut populated = colony.clone();
        let Some(Tag::Compound(saved)) = populated.get_mut(&"requestManager".into()) else { panic!() };
        saved.insert("ProviderAssignmentsStoreId".into(), token(9));
        saved.insert("RequestResolverAssignmentsStoreId".into(), token(assignments));
        saved.insert("RequestResolverIdentitiesStoreId".into(), token(10));
        saved.insert("RequestableTypeAssignmentsStoreId".into(), token(11));
        let Some(Tag::Compound(stores)) = saved.get_mut(&"DataStores".into()) else { panic!() };
        let stores = factory_data_mut(stores, 40, ".StandardDataStoreManager").unwrap();
        let Some(Tag::List(stores)) = stores.get_mut(&"List".into()) else { panic!() };
        stores.push(entry(9, factory(34, [("List".into(), Tag::List(vec![
            Tag::Compound([("Token".into(), token(requester)), ("List".into(), Tag::List(vec![token(88)]))].into())
        ]))].into())));
        stores.push(entry(10, factory(33, [("List".into(), Tag::List(vec![
            Tag::Compound([("Token".into(), token(88)), ("Resolver".into(), factory(17, Compound::default()))].into())
        ]))].into())));
        stores.push(entry(11, factory(36, [("List".into(), Tag::List(vec![Tag::Compound([
            ("Token".into(), Tag::Compound(Compound::default())), ("List".into(), Tag::List(vec![token(88)])),
        ].into())]))].into())));
        let Some(Tag::Compound(saved)) = populated.get(&"requestManager".into()) else { panic!() };
        let mut live = RequestNbt::read(saved).unwrap();
        let assignment = live.store_mut(assignments).unwrap();
        let assignment = factory_data_mut(assignment, 35, ".StandardRequestResolverRequestAssignmentDataStore").unwrap();
        assignment.insert("List".into(), Tag::List(vec![Tag::Compound([
            ("Token".into(), token(88)), ("List".into(), Tag::List(vec![token(request_id)])),
        ].into())]));
        let before = live.write();
        assert_eq!(live.remove_provider(requester), Err("building provider needs resolver reassignment"));
        assert_eq!(live.write(), before);
        assert_eq!(remove_building_provider(&mut populated, [1, 2, 3]), Ok(true));
        let Some(Tag::Compound(saved)) = populated.get(&"requestManager".into()) else { panic!() };
        let manager = RequestNbt::read(saved).unwrap();
        let identities = manager.store(10).unwrap().unwrap();
        let identities = factory_data(identities, 33, ".StandardRequestResolversIdentitiesDataStore").unwrap();
        assert!(entries(identities).unwrap().is_empty());
        let types = manager.store(11).unwrap().unwrap();
        let types = factory_data(types, 36, ".StandardRequestableTypeRequestResolverAssignmentDataStore").unwrap();
        let Tag::Compound(type_entry) = &entries(types).unwrap()[0] else { panic!() };
        assert_eq!(type_entry.get(&"List".into()), Some(&Tag::List(vec![])));
        let Some(Tag::Compound(saved)) = colony.get_mut(&"requestManager".into()) else { panic!() };
        saved.insert("ProviderAssignmentsStoreId".into(), token(9));
        let Some(Tag::Compound(stores)) = saved.get_mut(&"DataStores".into()) else { panic!() };
        let stores = factory_data_mut(stores, 40, ".StandardDataStoreManager").unwrap();
        let Some(Tag::List(stores)) = stores.get_mut(&"List".into()) else { panic!() };
        stores.push(entry(9, factory(34, [("List".into(), Tag::List(vec![
            Tag::Compound([("Token".into(), token(requester)), ("List".into(), Tag::List(vec![]))].into())
        ]))].into())));
        assert_eq!(remove_building_provider(&mut colony, [1, 2, 3]), Ok(true));
        let Some(Tag::Compound(saved)) = colony.get(&"requestManager".into()) else { panic!() };
        assert!(RequestNbt::read(saved).unwrap().store(building).unwrap().is_none());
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
