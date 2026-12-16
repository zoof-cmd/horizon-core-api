//! Per-level colony records. The compound layout follows the Java manager's
//! `colonies` list; Horizon stores it in its own level attachment file.

use mod_api::{AttachmentCodec, AttachmentError, AttachmentType, Compound, Holder, Tag};

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct ColonyManager {
    pub colonies: Vec<Compound>,
    pub(crate) request_cache: std::collections::BTreeMap<i32, minecolonies_colony::requests::RequestManager>,
}

pub(crate) fn uuid_string(uuid: u128) -> String {
    let hex = format!("{uuid:032x}");
    format!("{}-{}-{}-{}-{}", &hex[0..8], &hex[8..12], &hex[12..16], &hex[16..20], &hex[20..32])
}

impl ColonyManager {
    /// Create and assign a synchronous request transactionally. Until the
    /// world adapter can inspect inventories, refuse providers whose choice
    /// would depend on unavailable world data rather than misassigning them.
    pub(crate) fn create_request(
        &mut self, colony_id: i32, workplace: [i32; 3], citizen: i32,
        request: minecolonies_colony::requests::Requestable, random: &mut mod_api::LegacyRandom,
    ) -> Result<minecolonies_colony::requests::Token, &'static str> {
        let mut colonies = self.colonies.iter().filter(|colony|
            matches!(colony.get(&"id".into()), Some(Tag::Int(id)) if *id == colony_id));
        let colony = colonies.next().ok_or("colony missing")?.clone();
        if colonies.next().is_some() { return Err("duplicate colony id"); }
        let records = Self::citizens(&colony).map_err(|_| "invalid citizens")?;
        let mut citizens = records.iter().filter(|record|
            matches!(record.get(&"id".into()), Some(Tag::Int(id)) if *id == citizen));
        if citizens.next().is_none() { return Err("citizen missing"); }
        if citizens.next().is_some() { return Err("duplicate citizen id"); }
        self.update_requests(colony_id, |manager| {
            use minecolonies_colony::requests::ResolverKind;
            if manager.resolvers.iter().any(|resolver|
                !matches!(resolver.kind, ResolverKind::Retrying | ResolverKind::Player)) {
                return Err("live resolver world unavailable");
            }
            let id = crate::request_nbt::prepare_building_request(
                manager, &colony, workplace, citizen, request, random)?;
            let world = crate::request_nbt::ColonyRequestWorld::new(&colony);
            manager.assign(&world, id, &[]).ok_or("no applicable resolver")?;
            Ok(id)
        })
    }

    /// Stage job request failures in the cached manager and write them through.
    pub(crate) fn fail_job_requests(
        &mut self, colony_id: i32, store_id: u128, kind: crate::request_nbt::JobStoreKind,
    ) -> Result<(), &'static str> {
        let mut staged = self.clone();
        let colony = staged.colonies.iter().find(|colony|
            matches!(colony.get(&"id".into()), Some(Tag::Int(id)) if *id == colony_id))
            .cloned().ok_or("colony missing")?;
        let Some(Tag::Compound(saved)) = colony.get(&"requestManager".into()) else {
            return Err("request manager missing");
        };
        let source = crate::request_nbt::RequestNbt::read(saved).ok_or("invalid request manager")?;
        let world = crate::request_nbt::ColonyRequestWorld::new(&colony);
        staged.update_requests(colony_id, |manager|
            crate::request_nbt::fail_job_requests(&source, manager, &world, store_id, kind))?;
        let colony = staged.colonies.iter_mut().find(|colony|
            matches!(colony.get(&"id".into()), Some(Tag::Int(id)) if *id == colony_id))
            .ok_or("colony missing")?;
        crate::request_nbt::clear_finished_job_requests(colony, store_id, kind)?;
        *self = staged;
        Ok(())
    }

    /// Mutate requests transactionally, writing the result through to the colony NBT.
    pub(crate) fn update_requests<T>(
        &mut self, colony_id: i32,
        update: impl FnOnce(&mut minecolonies_colony::requests::RequestManager) -> Result<T, &'static str>,
    ) -> Result<T, &'static str> {
        let mut matching = self.colonies.iter_mut().filter(|colony|
            matches!(colony.get(&"id".into()), Some(Tag::Int(id)) if *id == colony_id));
        let colony = matching.next().ok_or("colony missing")?;
        if matching.next().is_some() { return Err("duplicate colony id"); }
        let current = Self::load_requests(colony).map_err(|_| "unsupported request manager")?;
        let mut requests = match self.request_cache.get(&colony_id) {
            Some(cached) if cached.java_nbt == current.java_nbt => cached.clone(),
            _ => current,
        };
        let result = update(&mut requests)?;
        let mut updated = colony.clone();
        Self::save_requests(&mut updated, &requests).map_err(|_| "request save failed")?;
        let refreshed = Self::load_requests(&updated).map_err(|_| "request reload failed")?;
        *colony = updated;
        self.request_cache.insert(colony_id, refreshed);
        Ok(result)
    }

    /// Load the request model from the colony's Java request-manager envelope.
    pub(crate) fn load_requests(colony: &Compound) -> Result<minecolonies_colony::requests::RequestManager, AttachmentError> {
        let Some(Tag::Compound(saved)) = colony.get(&"requestManager".into()) else {
            return Err(AttachmentError::Decode);
        };
        let world = crate::request_nbt::ColonyRequestWorld::new(colony);
        crate::request_nbt::load_request_manager(saved, &world).map_err(|_| AttachmentError::Decode)
    }

    /// Update only the request-manager field after a successful lossless merge.
    pub(crate) fn save_requests(
        colony: &mut Compound, requests: &minecolonies_colony::requests::RequestManager,
    ) -> Result<(), AttachmentError> {
        if Self::load_requests(colony)?.java_nbt != requests.java_nbt {
            return Err(AttachmentError::Decode);
        }
        let saved = crate::request_nbt::save_request_manager(requests).map_err(|_| AttachmentError::Decode)?;
        colony.insert("requestManager".into(), Tag::Compound(saved));
        Ok(())
    }

    /// Java's CitizenManager persists full citizen compounds directly under
    /// `citizens`. Reject corrupt entries instead of silently dropping them.
    pub(crate) fn citizens(colony: &Compound) -> Result<Vec<Compound>, AttachmentError> {
        match colony.get(&"citizens".into()) {
            None => Ok(Vec::new()),
            Some(Tag::List(entries)) => entries.iter().map(|entry| match entry {
                Tag::Compound(value) => Ok(value.clone()),
                _ => Err(AttachmentError::Decode),
            }).collect(),
            _ => Err(AttachmentError::Decode),
        }
    }

    pub(crate) fn set_citizens(colony: &mut Compound, citizens: Vec<Compound>) {
        colony.insert(
            "citizens".into(),
            Tag::List(citizens.into_iter().map(Tag::Compound).collect()),
        );
    }

    /// Write a loaded citizen back without overwriting a concurrent NBT update.
    pub(crate) fn save_citizen(
        colony: &mut Compound, citizen: &crate::citizen::decode::LoadedCitizen,
    ) -> Result<(), AttachmentError> {
        let mut citizens = Self::citizens(colony)?;
        let Some(Tag::Int(id)) = citizen.original.get(&"id".into()) else { return Err(AttachmentError::Decode) };
        let indexes: Vec<_> = citizens.iter().enumerate()
            .filter_map(|(index, value)| (value.get(&"id".into()) == Some(&Tag::Int(*id))).then_some(index))
            .collect();
        let [index] = indexes.as_slice() else { return Err(AttachmentError::Decode) };
        if citizens[*index] != citizen.original { return Err(AttachmentError::Decode); }
        let effect = crate::research_runtime::effect_strength(colony, "minecolonies:effects/citizeninvslotsaddition");
        citizens[*index] = citizen.write_with_inventory_research(effect).ok_or(AttachmentError::Decode)?;
        Self::set_citizens(colony, citizens);
        Ok(())
    }

    /// Java's `Permissions.savePermissions` stores the owner's UUID as `ownerid`.
    pub(crate) fn has_owner(&self, uuid: u128) -> bool {
        let owner = uuid_string(uuid);
        self.colonies.iter().any(|colony| {
            matches!(colony.get(&"ownerid".into()), Some(Tag::String(value))
                if value.to_string_lossy() == owner)
        })
    }

    pub(crate) fn next_id(&self) -> Option<i32> {
        self.colonies.iter().try_fold(0_i32, |max, colony| {
            match colony.get(&"id".into()) {
                Some(Tag::Int(id)) if *id > 0 => Some(max.max(*id)),
                _ => None,
            }
        })?.checked_add(1)
    }

    /// Refuse unknown records rather than silently ignoring a nearby colony.
    pub(crate) fn nearby(&self, target: [i32; 3], distance: i32) -> Result<Option<String>, ()> {
        for colony in &self.colonies {
            let Some(Tag::Compound(center)) = colony.get(&"center".into()) else { return Err(()) };
            let (Some(Tag::Int(x)), Some(Tag::Int(y)), Some(Tag::Int(z))) =
                (center.get(&"x".into()), center.get(&"y".into()), center.get(&"z".into()))
                else { return Err(()) };
            let squared: i128 = [*x, *y, *z].iter().zip(target)
                .map(|(&a, b)| { let d = i128::from(a) - i128::from(b); d * d }).sum();
            if squared < i128::from(distance) * i128::from(distance) {
                let name = match colony.get(&"name".into()) {
                    Some(Tag::String(name)) => name.to_string_lossy(),
                    _ => String::new(),
                };
                return Ok(Some(name));
            }
        }
        Ok(None)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Claim {
    owning_colony: i32,
    claiming_colonies: std::collections::BTreeSet<i32>,
    building_claims: std::collections::BTreeMap<i32, std::collections::BTreeSet<[i32; 3]>>,
}

impl Claim {
    fn add_building(&mut self, colony: i32, position: [i32; 3]) {
        if self.owning_colony == 0 {
            self.owning_colony = colony;
        }
        self.building_claims.entry(colony).or_default().insert(position);
    }

    fn remove_building(&mut self, colony: i32, position: [i32; 3]) {
        let Some(buildings) = self.building_claims.get_mut(&colony) else { return };
        buildings.remove(&position);
        if buildings.is_empty() {
            self.building_claims.remove(&colony);
            if self.owning_colony == colony && !self.claiming_colonies.contains(&colony) {
                self.owning_colony = self.building_claims.keys().next().copied()
                    .or_else(|| self.claiming_colonies.iter().next().copied()).unwrap_or(0);
            }
        }
    }
}

fn encode_claim(value: &Claim) -> Result<Compound, AttachmentError> {
    let colonies = value.claiming_colonies.iter().map(|id|
        Tag::Compound([("id".into(), Tag::Int(*id))].into())).collect();
    let buildings = value.building_claims.iter().map(|(id, positions)| {
        let positions = positions.iter().map(|p| Tag::Compound([
            ("building".into(), Tag::Compound([
                ("x".into(), Tag::Int(p[0])), ("y".into(), Tag::Int(p[1])),
                ("z".into(), Tag::Int(p[2])),
            ].into())),
        ].into())).collect();
        Tag::Compound([("id".into(), Tag::Int(*id)), ("buildings".into(), Tag::List(positions))].into())
    }).collect();
    Ok([("id".into(), Tag::Int(value.owning_colony)),
        ("colonies".into(), Tag::List(colonies)),
        ("buildingsClaim".into(), Tag::List(buildings))].into())
}
fn decode_claim(value: &Compound) -> Result<Claim, AttachmentError> {
    fn list<'a>(value: &'a Compound, key: &str) -> Result<&'a [Tag], AttachmentError> {
        match value.get(&key.into()) {
            None => Ok(&[]),
            Some(Tag::List(v)) => Ok(v),
            _ => Err(AttachmentError::Decode),
        }
    }
    fn integer(value: &Compound, key: &str) -> Result<i32, AttachmentError> {
        match value.get(&key.into()) { Some(Tag::Int(v)) => Ok(*v), _ => Err(AttachmentError::Decode) }
    }
    let mut claim = Claim { owning_colony: integer(value, "id")?, ..Claim::default() };
    for entry in list(value, "colonies")? {
        let Tag::Compound(entry) = entry else { return Err(AttachmentError::Decode) };
        claim.claiming_colonies.insert(integer(entry, "id")?);
    }
    for entry in list(value, "buildingsClaim")? {
        let Tag::Compound(entry) = entry else { return Err(AttachmentError::Decode) };
        let id = integer(entry, "id")?;
        for building in list(entry, "buildings")? {
            let Tag::Compound(building) = building else { return Err(AttachmentError::Decode) };
            let Some(Tag::Compound(pos)) = building.get(&"building".into()) else { return Err(AttachmentError::Decode) };
            claim.building_claims.entry(id).or_default().insert([
                integer(pos, "x")?, integer(pos, "y")?, integer(pos, "z")?
            ]);
        }
    }
    if claim.owning_colony == 0 {
        claim.owning_colony = claim.claiming_colonies.iter().next().copied().unwrap_or(0);
    }
    Ok(claim)
}
static CLAIM: AttachmentType<Claim> = AttachmentType {
    namespace: "minecolonies", name: "colony_claim", default: Claim::default,
    codec: Some(AttachmentCodec { encode: encode_claim, decode: decode_claim }),
    copy_on_death: false, sync: false,
};
pub(crate) fn read_claim(host: &mut dyn mod_api::ServerHost, chunk: [i32; 2]) -> Result<Option<i32>, AttachmentError> {
    Ok(CLAIM.get_existing(host, Holder::Chunk(chunk))?.and_then(|claim| (claim.owning_colony != 0).then_some(claim.owning_colony)))
}
pub(crate) fn write_claim(host: &mut dyn mod_api::ServerHost, chunk: [i32; 2], id: i32) -> Result<(), AttachmentError> {
    let mut claim = CLAIM.get_existing(host, Holder::Chunk(chunk))?.unwrap_or_default();
    claim.claiming_colonies.insert(id);
    if claim.owning_colony == 0 { claim.owning_colony = id; }
    CLAIM.set(host, Holder::Chunk(chunk), claim)
}
pub(crate) fn update_building_claim(
    host: &mut dyn mod_api::ServerHost,
    chunk: [i32; 2],
    colony: i32,
    position: [i32; 3],
    add: bool,
) -> Result<(), AttachmentError> {
    let mut claim = match CLAIM.get_existing(host, Holder::Chunk(chunk))? {
        Some(claim) => claim,
        None if add => Claim::default(),
        None => return Ok(()),
    };
    if add {
        claim.add_building(colony, position);
    } else {
        claim.remove_building(colony, position);
    }
    CLAIM.set(host, Holder::Chunk(chunk), claim)
}
pub(crate) fn remove_claim(host: &mut dyn mod_api::ServerHost, chunk: [i32; 2]) -> Result<(), AttachmentError> {
    CLAIM.remove(host, Holder::Chunk(chunk)).map(|_| ())
}

#[cfg(test)]
mod claim_tests {
    use super::*;

    #[test]
    fn java_claim_nbt_roundtrip_and_overlapping_buildings() {
        let mut claim = Claim::default();
        claim.claiming_colonies.insert(8);
        claim.add_building(3, [-1, 64, 16]);
        claim.add_building(3, [2, 70, 3]);
        claim.add_building(4, [4, 70, 3]);
        let encoded = encode_claim(&claim).unwrap();
        assert!(matches!(encoded.get(&"buildingsClaim".into()), Some(Tag::List(v)) if v.len() == 2));
        assert_eq!(decode_claim(&encoded).unwrap(), claim);
        claim.remove_building(3, [-1, 64, 16]);
        assert_eq!(claim.owning_colony, 3);
        claim.remove_building(3, [2, 70, 3]);
        assert_eq!(claim.owning_colony, 4);
        claim.remove_building(4, [4, 70, 3]);
        assert_eq!(claim.owning_colony, 8);
    }
}
pub(crate) fn remove_owner(host: &mut dyn mod_api::ServerHost, player: mod_api::PlayerRef) -> Result<(), AttachmentError> {
    OWNER.remove(host, Holder::Player(player.uuid())).map(|_| ())
}

fn encode(manager: &ColonyManager) -> Result<Compound, AttachmentError> {
    let mut colonies = manager.colonies.clone();
    for colony in &mut colonies {
        crate::building_modules::save_colony_modules(colony).map_err(|_| AttachmentError::Decode)?;
    }
    Ok([(
        "colonies".into(),
        Tag::List(colonies.into_iter().map(Tag::Compound).collect()),
    )]
    .into())
}

fn decode(value: &Compound) -> Result<ColonyManager, AttachmentError> {
    let Some(Tag::List(colonies)) = value.get(&"colonies".into()) else {
        return Err(AttachmentError::Decode);
    };
    let colonies = colonies
        .iter()
        .map(|value| match value {
            Tag::Compound(colony) => Ok(colony.clone()),
            _ => Err(AttachmentError::Decode),
        })
        .collect::<Result<_, _>>()?;
    let mut manager = ColonyManager { colonies, ..Default::default() };
    for colony in &manager.colonies {
        let Some(Tag::Int(id)) = colony.get(&"id".into()) else { continue };
        if let Ok(requests) = ColonyManager::load_requests(colony) {
            manager.request_cache.insert(*id, requests);
        }
    }
    Ok(manager)
}

static COLONIES: AttachmentType<ColonyManager> = AttachmentType {
    namespace: "minecolonies",
    name: "colony_manager",
    default: ColonyManager::default,
    codec: Some(AttachmentCodec { encode, decode }),
    copy_on_death: false,
    sync: false,
};

fn job_stores_missing(manager: &ColonyManager) -> bool {
    manager.colonies.iter().any(|colony| {
        let Ok(citizens) = ColonyManager::citizens(colony) else { return false };
        citizens.iter().any(|citizen| {
            let Some(Tag::Compound(job)) = citizen.get(&"job".into()) else { return false };
            let Some(Tag::String(kind)) = job.get(&"type".into()) else { return false };
            crate::citizen::job_registry::get(&kind.to_string_lossy())
                .and_then(|entry| entry.store_kind()).is_some()
                && !job.contains_key(&"DataStoreToken".into())
        })
    })
}

/// Allocate missing stores and update jobs and request NBT together.
fn ensure_job_stores(manager: &mut ColonyManager, random: &mut mod_api::LegacyRandom) -> Option<bool> {
    let mut next = manager.clone();
    let mut changed = false;
    for colony in &mut next.colonies {
        let mut citizens = ColonyManager::citizens(colony).ok()?;
        let mut colony_changed = false;
        for citizen in &mut citizens {
            let Some(Tag::Compound(job)) = citizen.get_mut(&"job".into()) else { continue };
            let Some(Tag::String(kind)) = job.get(&"type".into()) else { continue };
            let Some(kind) = crate::citizen::job_registry::get(&kind.to_string_lossy())
                .and_then(|entry| entry.store_kind()) else { continue };
            if job.contains_key(&"DataStoreToken".into()) { continue; }
            let token = crate::request_nbt::allocate_job_store(colony, kind, random)?;
            job.insert("DataStoreToken".into(), token);
            // Include allocated tokens in collision checks for subsequent jobs.
            colony_changed = true;
        }
        if colony_changed {
            ColonyManager::set_citizens(colony, citizens);
            changed = true;
        }
    }
    if changed {
        next.request_cache.clear();
        *manager = next;
    }
    Some(changed)
}

pub(crate) fn read_level(host: &mut dyn mod_api::ServerHost) -> Result<ColonyManager, AttachmentError> {
    let mut manager = COLONIES.get(host, Holder::Level)?;
    if job_stores_missing(&manager) {
        let level = host.level(host.dimension()).ok_or(AttachmentError::Decode)?;
        let changed = level.with_random(host, |random| ensure_job_stores(&mut manager, random))
            .flatten().ok_or(AttachmentError::Decode)?;
        if changed { COLONIES.set(host, Holder::Level, manager.clone())?; }
    }
    Ok(manager)
}

pub(crate) fn write_level(
    host: &mut dyn mod_api::ServerHost,
    manager: ColonyManager,
) -> Result<(), AttachmentError> {
    COLONIES.set(host, Holder::Level, manager)
}

/// A best-effort cross-dimension index for colonies founded through this port.
/// TODO(Port): reconcile on ownership transfer, deletion and pre-existing worlds;
/// until then this index cannot replace Java's scan of every loaded dimension.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct OwnedColony {
    pub dimension: String,
    pub id: i32,
}

fn encode_owner(owner: &OwnedColony) -> Result<Compound, AttachmentError> {
    Ok([
        ("dimension".into(), Tag::String(owner.dimension.as_str().into())),
        ("id".into(), Tag::Int(owner.id)),
    ].into())
}

fn decode_owner(value: &Compound) -> Result<OwnedColony, AttachmentError> {
    let (Some(Tag::String(dimension)), Some(Tag::Int(id))) =
        (value.get(&"dimension".into()), value.get(&"id".into()))
    else {
        return Err(AttachmentError::Decode);
    };
    Ok(OwnedColony { dimension: dimension.to_string_lossy(), id: *id })
}

static OWNER: AttachmentType<OwnedColony> = AttachmentType {
    namespace: "minecolonies",
    name: "owned_colony",
    default: OwnedColony::default,
    codec: Some(AttachmentCodec { encode: encode_owner, decode: decode_owner }),
    copy_on_death: true,
    sync: false,
};

pub(crate) fn read_owner(
    host: &mut dyn mod_api::ServerHost,
    player: mod_api::PlayerRef,
) -> Result<Option<OwnedColony>, AttachmentError> {
    OWNER.get_existing(host, Holder::Player(player.uuid()))
}

pub(crate) fn write_owner(
    host: &mut dyn mod_api::ServerHost,
    player: mod_api::PlayerRef,
    owner: OwnedColony,
) -> Result<(), AttachmentError> {
    OWNER.set(host, Holder::Player(player.uuid()), owner)
}

// TODO(Library): `Levels::list_levels` supplies the loaded LevelRefs, but
// `horizon-mod-runtime/src/attachments.rs::AttachmentType::get` accepts only
// `Holder::Level`, not `AttachmentHolder::Level(LevelRef)`. On the game side,
// `horizon-client/src/game/modding/mod_api_host.rs::Game::attachment_slot` uses
// `self.world` (the current level), while
// `horizon-client/src/game/modding/attachment_index/mod.rs::Game::attachment_query`
// queries only `self.dim`. Expose scoped attachment reads for a different
// LevelRef before checking `ColonyManager::getColonyByOwner` across all levels.

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn attachment_save_loads_legacy_warehouse_modules_without_losing_foreign_nbt() {
        let building: Compound = [
            ("type".into(), Tag::String("minecolonies:warehouse".into())),
            ("location".into(), Tag::Compound([
                ("x".into(), Tag::Int(1)), ("y".into(), Tag::Int(64)), ("z".into(), Tag::Int(2)),
            ].into())),
            ("tagStorage".into(), Tag::Int(3)),
            ("building_modules".into(), Tag::Compound([
                ("worker".into(), Tag::Compound([("custom".into(), Tag::Int(7))].into())),
            ].into())),
        ].into();
        let colony: Compound = [("buildingManager".into(), Tag::Compound([
            ("buildings".into(), Tag::List(vec![Tag::Compound(building)])),
        ].into()))].into();
        let manager = ColonyManager { colonies: vec![colony], ..Default::default() };
        let saved = decode(&encode(&manager).unwrap()).unwrap();
        let Tag::Compound(manager) = saved.colonies[0].get(&"buildingManager".into()).unwrap() else { panic!() };
        let Tag::List(buildings) = manager.get(&"buildings".into()).unwrap() else { panic!() };
        let Tag::Compound(building) = &buildings[0] else { panic!() };
        let Tag::Compound(modules) = building.get(&"building_modules".into()).unwrap() else { panic!() };
        let Tag::Compound(warehouse) = modules.get(&"warehouse_options".into()).unwrap() else { panic!() };
        assert_eq!(warehouse.get(&"tagStorage".into()), Some(&Tag::Int(3)));
        assert!(modules.contains_key(&"worker".into()));
    }

    #[test]
    fn loading_allocates_missing_job_stores_once_and_preserves_nbt() {
        let job = |kind: &str| Tag::Compound([
            ("type".into(), Tag::String(kind.into())),
            ("future".into(), Tag::Int(42)),
        ].into());
        let colony: Compound = [
            ("id".into(), Tag::Int(1)),
            ("citizens".into(), Tag::List(vec![
                Tag::Compound([("id".into(), Tag::Int(1)), ("job".into(), job("minecolonies:baker"))].into()),
                Tag::Compound([("id".into(), Tag::Int(2)), ("job".into(), job("minecolonies:deliveryman"))].into()),
            ])),
            ("requestManager".into(), Tag::Compound([
                ("DataStores".into(), Tag::Compound([
                    ("NType".into(), Tag::Short(40)),
                    ("Data".into(), Tag::Compound([("List".into(), Tag::List(vec![]))].into())),
                ].into())),
            ].into())),
        ].into();
        let mut manager = ColonyManager { colonies: vec![colony], ..Default::default() };
        assert!(job_stores_missing(&manager));
        let mut random = mod_api::LegacyRandom::new(4);
        assert_eq!(ensure_job_stores(&mut manager, &mut random), Some(true));
        let colony = &manager.colonies[0];
        let citizens = ColonyManager::citizens(colony).unwrap();
        for (citizen, kind) in citizens.iter().zip([
            crate::request_nbt::JobStoreKind::Crafter,
            crate::request_nbt::JobStoreKind::Delivery,
        ]) {
            let Some(Tag::Compound(job)) = citizen.get(&"job".into()) else { panic!() };
            let Some(Tag::Compound(token)) = job.get(&"DataStoreToken".into()) else { panic!() };
            assert!(crate::request_nbt::valid_job_store(colony, token, kind).is_some());
            assert_eq!(job.get(&"future".into()), Some(&Tag::Int(42)));
        }
        let before = manager.clone();
        assert!(!job_stores_missing(&manager));
        assert_eq!(ensure_job_stores(&mut manager, &mut random), Some(false));
        assert_eq!(manager, before);
    }

    #[test]
    fn failed_store_allocation_does_not_mutate_colony() {
        let colony: Compound = [("citizens".into(), Tag::List(vec![
            Tag::Compound([("job".into(), Tag::Compound([
                ("type".into(), Tag::String("minecolonies:baker".into())),
            ].into()))].into()),
        ]))].into();
        let mut manager = ColonyManager { colonies: vec![colony], ..Default::default() };
        let before = manager.clone();
        assert_eq!(ensure_job_stores(&mut manager, &mut mod_api::LegacyRandom::new(2)), None);
        assert_eq!(manager, before);
    }

    #[test]
    fn request_manager_load_save_preserves_colony_and_rejects_stale_data() {
        let token = |id| Tag::Compound([
            ("NType".into(), Tag::Short(0)),
            ("Data".into(), Tag::Compound([
                ("Id_MSB".into(), Tag::Long(0)), ("Id_LSB".into(), Tag::Long(id)),
            ].into())),
        ].into());
        let factory = |kind, data| Tag::Compound([
            ("NType".into(), Tag::Short(kind)), ("Data".into(), Tag::Compound(data)),
        ].into());
        let location = factory(1, [("Pos".into(), Tag::Long(0))].into());
        let request = factory(13, [
            ("Token".into(), token(100)), ("State".into(), Tag::Int(0)),
            ("Requester".into(), factory(14, [("Location".into(), location), ("Id".into(), token(101))].into())),
            ("Requested".into(), Tag::Compound([("Count".into(), Tag::Int(4))].into())),
            ("Children".into(), Tag::List(vec![])), ("Deliveries".into(), Tag::List(vec![])),
        ].into());
        let entry = |id, kind| Tag::Compound([
            ("Token".into(), token(id)),
            ("Value".into(), factory(kind, [("List".into(), Tag::List(if id == 1 {
                vec![Tag::Compound([("Token".into(), token(100)), ("Request".into(), request.clone())].into())]
            } else { vec![] }))].into())),
        ].into());
        let saved: Compound = [
            ("RequestIdentitiesStoreId".into(), token(1)),
            ("RequestResolverIdentitiesStoreId".into(), token(2)),
            ("RequestResolverAssignmentsStoreId".into(), token(3)),
            ("DataStores".into(), factory(40, [("List".into(), Tag::List(vec![
                entry(1, 32), entry(2, 33), entry(3, 35),
            ]))].into())),
        ].into();
        let mut colony: Compound = [
            ("id".into(), Tag::Int(7)),
            ("requestManager".into(), Tag::Compound(saved)),
            ("other".into(), Tag::Long(42)),
        ].into();
        let original = colony.clone();
        let manager = ColonyManager::load_requests(&colony).unwrap();
        ColonyManager::save_requests(&mut colony, &manager).unwrap();
        assert_eq!(colony, original);
        let Some(Tag::Compound(envelope)) = colony.get_mut(&"requestManager".into()) else { panic!() };
        envelope.insert("future".into(), Tag::Int(1));
        let changed = colony.clone();
        assert!(ColonyManager::save_requests(&mut colony, &manager).is_err());
        assert_eq!(colony, changed);
        let input: Compound = [("colonies".into(), Tag::List(vec![Tag::Compound(original)]))].into();
        let mut loaded = decode(&input).unwrap();
        assert_eq!(loaded.request_cache.len(), 1);
        loaded.update_requests(7, |requests| {
            let request = requests.requests.values_mut().next().ok_or("missing request")?;
            request.state = minecolonies_colony::requests::RequestState::InProgress;
            Ok(())
        }).unwrap();
        let written = encode(&loaded).unwrap();
        let again = decode(&written).unwrap();
        let request = again.request_cache[&7].requests.values().next().unwrap();
        assert_eq!(request.state, minecolonies_colony::requests::RequestState::InProgress);
        assert_eq!(again.colonies[0].get(&"other".into()), Some(&Tag::Long(42)));
    }

    #[test]
    fn citizen_compounds_survive_colony_attachment_roundtrip() {
        let skills: Compound = [("levelMap".into(), Tag::List(vec![
            Tag::Compound([
                ("skill".into(), Tag::Int(0)),
                ("level".into(), Tag::Int(4)),
                ("experience".into(), Tag::Double(1.5_f64.to_bits())),
            ].into()),
        ]))].into();
        let citizen: Compound = [
            ("id".into(), Tag::Int(7)),
            ("name".into(), Tag::String("Ada".into())),
            ("female".into(), Tag::Byte(1)),
            ("saturation".into(), Tag::Double(12.5_f64.to_bits())),
            ("newSkills".into(), Tag::Compound(skills)),
            ("inventory".into(), Tag::List(vec![])),
        ].into();
        let mut colony: Compound = [("id".into(), Tag::Int(2)),
            ("unrelated".into(), Tag::Long(17))].into();
        ColonyManager::set_citizens(&mut colony, vec![citizen.clone()]);
        let manager = ColonyManager { colonies: vec![colony], ..Default::default() };
        let decoded = decode(&encode(&manager).unwrap()).unwrap();
        assert_eq!(ColonyManager::citizens(&decoded.colonies[0]).unwrap(), vec![citizen]);
        assert_eq!(decoded.colonies[0].get(&"unrelated".into()), Some(&Tag::Long(17)));
    }

    #[test]
    fn rejects_invalid_citizen_entries() {
        let colony: Compound = [("citizens".into(), Tag::List(vec![Tag::Int(1)]))].into();
        assert!(ColonyManager::citizens(&colony).is_err());
    }

    #[test]
    fn codec_roundtrips_colonies_and_unknown_fields() {
        let colony: Compound = [
            ("id".into(), Tag::Int(7)),
            ("name".into(), Tag::String("Example".into())),
            ("unknown".into(), Tag::Long(42)),
        ]
        .into();
        let manager = ColonyManager { colonies: vec![colony], ..Default::default() };
        assert_eq!(decode(&encode(&manager).unwrap()).unwrap(), manager);
    }

    #[test]
    fn malformed_colonies_are_not_silently_discarded() {
        let bad: Compound = [("colonies".into(), Tag::List(vec![Tag::Int(1)]))].into();
        assert!(decode(&bad).is_err());
    }

    #[test]
    fn owner_index_roundtrips_dimension_and_id() {
        let owner = OwnedColony { dimension: "minecraft:the_nether".into(), id: 42 };
        assert_eq!(decode_owner(&encode_owner(&owner).unwrap()).unwrap(), owner);
    }

    #[test]
    fn finds_java_owner_uuid_in_current_level() {
        let uuid = 0x00112233445566778899aabbccddeeff;
        let colony: Compound = [("ownerid".into(),
            Tag::String("00112233-4455-6677-8899-aabbccddeeff".into()))].into();
        let manager = ColonyManager { colonies: vec![colony], ..Default::default() };
        assert!(manager.has_owner(uuid));
        assert!(!manager.has_owner(uuid + 1));
    }

    #[test]
    fn ids_and_distance_are_per_level_and_fail_closed_for_bad_records() {
        let center: Compound = [("x".into(), Tag::Int(0)), ("y".into(), Tag::Int(64)),
            ("z".into(), Tag::Int(0))].into();
        let colony: Compound = [("id".into(), Tag::Int(9)), ("center".into(), Tag::Compound(center)),
            ("name".into(), Tag::String("A".into()))].into();
        let manager = ColonyManager { colonies: vec![colony], ..Default::default() };
        assert_eq!(manager.next_id(), Some(10));
        assert_eq!(manager.nearby([127, 64, 0], 128), Ok(Some("A".into())));
        assert_eq!(manager.nearby([128, 64, 0], 128), Ok(None));
        let bad = ColonyManager { colonies: vec![Compound::default()], ..Default::default() };
        assert!(bad.next_id().is_none());
        assert!(bad.nearby([0, 0, 0], 128).is_err());
    }
}
