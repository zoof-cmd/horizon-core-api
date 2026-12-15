//! The request system (`requestsystem`): buildings ask for things, resolvers (the building's own
//! racks, warehouses, couriers, the player) take the requests on, split them into child requests
//! and finish them with follow-ups such as deliveries.
//!
//! Ported: request states and their transitions (`StandardRequestManager.updateRequestState`,
//! `RequestHandler`), resolver choice by priority and suitability (`assignRequestDefault`),
//! the building, station, warehouse (normal and concrete), delivery, pickup, crafting (private and
//! public, request and production), retrying and player resolvers, the warehouse's courier queue
//! with the courier's task choice and priority aging, and crafters' task queues.
//!
//! Tokens are numbers instead of UUIDs. Resolvers are visited in registration order where Java
//! iterates hash sets.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::buildings::BlockPos;
use crate::storage::ItemKey;

pub type Token = u64;

/// Lossless representation of Java NBT retained by persistence adapters.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum OpaqueNbt {
    End,
    Byte(i8),
    Short(i16),
    Int(i32),
    Long(i64),
    Float(u32),
    Double(u64),
    ByteArray(Vec<u8>),
    String(Vec<u16>),
    List(Vec<OpaqueNbt>),
    Compound(Vec<(Vec<u16>, OpaqueNbt)>),
    IntArray(Vec<i32>),
    LongArray(Vec<i64>),
}

/// Lossless per-load mapping between Java UUIDs and model-local tokens.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ImportedTokens {
    by_uuid: BTreeMap<u128, Token>,
    by_token: BTreeMap<Token, u128>,
}

impl Serialize for ImportedTokens {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.by_token.iter().map(|(&token, &uuid)|
            (token, [(uuid >> 64) as u64, uuid as u64])
        ).collect::<Vec<_>>().serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for ImportedTokens {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let entries = Vec::<(Token, [u64; 2])>::deserialize(deserializer)?;
        let mut tokens = Self::default();
        for (token, [high, low]) in entries {
            let uuid = (u128::from(high) << 64) | u128::from(low);
            if !tokens.associate(token, uuid) {
                return Err(serde::de::Error::custom("duplicate imported token or UUID"));
            }
        }
        Ok(tokens)
    }
}

impl ImportedTokens {
    pub fn intern(&mut self, uuid: u128) -> Option<Token> {
        if let Some(&token) = self.by_uuid.get(&uuid) {
            return Some(token);
        }
        let token = self.by_token.last_key_value().map_or(Some(1), |(&last, _)| last.checked_add(1))?;
        self.by_uuid.insert(uuid, token);
        self.by_token.insert(token, uuid);
        Some(token)
    }

    pub fn uuid(&self, token: Token) -> Option<u128> {
        self.by_token.get(&token).copied()
    }

    pub fn token(&self, uuid: u128) -> Option<Token> {
        self.by_uuid.get(&uuid).copied()
    }

    /// Associate a freshly generated model token with a newly generated Java UUID.
    pub fn associate(&mut self, token: Token, uuid: u128) -> bool {
        if self.by_token.contains_key(&token) || self.by_uuid.contains_key(&uuid) {
            return false;
        }
        self.by_token.insert(token, uuid);
        self.by_uuid.insert(uuid, token);
        true
    }

    pub fn reserve_in(&self, manager: &mut RequestManager) {
        if let Some((&last, _)) = self.by_token.last_key_value() {
            manager.reserve_imported_tokens_through(last);
        }
    }
}

/// `RSConstants`.
pub const BUILDING_RESOLVER_PRIORITY: i32 = 200;
pub const WAREHOUSE_RESOLVER_PRIORITY: i32 = 150;
pub const CRAFTING_RESOLVER_PRIORITY: i32 = 125;
pub const DEFAULT_RESOLVER_PRIORITY: i32 = 100;
pub const RETRYING_RESOLVER_PRIORITY: i32 = 50;
pub const PLAYER_RESOLVER_PRIORITY: i32 = 0;
/// `AbstractDeliverymanRequestable`.
pub const MAX_BUILDING_PRIORITY: i32 = 10;
pub const DEFAULT_DELIVERY_PRIORITY: i32 = 13;
pub const MAX_AGING_PRIORITY: i32 = 14;
pub const PLAYER_ACTION_PRIORITY: i32 = 15;

/// `RequestState`, in Java's order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum RequestState {
    Created,
    Reported,
    Assigning,
    Assigned,
    InProgress,
    Resolved,
    FollowupInProgress,
    Completed,
    Overruled,
    Cancelled,
    Received,
    Finalizing,
    Failed,
}

/// What is asked for (`IRequestable` implementations).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Requestable {
    /// Unknown Java request payload, kept by the persistence adapter.
    Opaque,
    /// `Stack` (or `MinimumStack` when `minimum`, a minimum-stock refill).
    Stack {
        item: ItemKey,
        match_nbt: bool,
        count: u32,
        min_count: u32,
        building_ok: bool,
        minimum: bool,
    },
    /// `StackList`: any of the items; `leftover` stays in the warehouse.
    StackList {
        items: Vec<ItemKey>,
        description: String,
        count: u32,
        min_count: u32,
        leftover: u32,
    },
    /// `RequestTag`.
    Tag {
        tag: String,
        count: u32,
        min_count: u32,
    },
    /// `Tool`: a tool of a class within a level range.
    Tool {
        class: String,
        min_level: i32,
        max_level: i32,
    },
    /// `Food`: food with enough nutrition (raw cookables always count), not excluded.
    Food {
        count: u32,
        exclude: Vec<ItemKey>,
        min_nutrition: i32,
    },
    /// `Burnable`: furnace fuel.
    Burnable { count: u32 },
    /// `Delivery`: a courier carries items from `start` to `target`.
    Delivery {
        start: BlockPos,
        target: BlockPos,
        item: ItemKey,
        count: u32,
        priority: i32,
    },
    /// `Pickup`: a courier empties the requester's inventory into the warehouse.
    Pickup { priority: i32 },
    /// `PrivateCrafting` / `PublicCrafting`: `count` runs of `recipe`, which makes `item`.
    Crafting {
        public: bool,
        item: ItemKey,
        count: u32,
        min_count: u32,
        recipe: String,
    },
}

/// Type tokens a resolver can be registered for (`TypeConstants`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ReqType {
    MinimumStack,
    Stack,
    StackList,
    Tag,
    Tool,
    Food,
    Burnable,
    Concrete,
    NonExhaustive,
    Deliverable,
    Retryable,
    Delivery,
    Pickup,
    Deliveryman,
    PrivateCrafting,
    PublicCrafting,
    Crafting,
    Requestable,
}

impl ReqType {
    /// Requestable superclasses used by ResolverHandler.registerResolver.
    fn supertypes(self) -> &'static [Self] {
        use ReqType::*;
        match self {
            MinimumStack => &[MinimumStack, Stack, Concrete, Deliverable, Retryable, Requestable],
            Stack => &[Stack, Concrete, Deliverable, Retryable, Requestable],
            StackList => &[StackList, Concrete, NonExhaustive, Deliverable, Retryable, Requestable],
            Tag => &[Tag, Deliverable, Retryable, Requestable],
            Tool => &[Tool, Deliverable, Retryable, Requestable],
            Food => &[Food, Deliverable, Retryable, Requestable],
            Burnable => &[Burnable, Deliverable, Retryable, Requestable],
            Concrete => &[Concrete, Deliverable, Retryable, Requestable],
            NonExhaustive => &[NonExhaustive, Deliverable, Retryable, Requestable],
            Deliverable => &[Deliverable, Retryable, Requestable],
            Retryable => &[Retryable, Requestable],
            Delivery => &[Delivery, Deliveryman, Requestable],
            Pickup => &[Pickup, Deliveryman, Requestable],
            Deliveryman => &[Deliveryman, Requestable],
            PrivateCrafting => &[PrivateCrafting, Crafting, Requestable],
            PublicCrafting => &[PublicCrafting, Crafting, Requestable],
            Crafting => &[Crafting, Requestable],
            Requestable => &[Requestable],
        }
    }
}

/// Item facts the request system needs from the game.
pub trait ItemInfo {
    fn in_tag(&self, item: &ItemKey, tag: &str) -> bool;
    fn is_fuel(&self, item: &ItemKey) -> bool;
    /// Nutrition of a food, `None` when not edible.
    fn nutrition(&self, item: &ItemKey) -> Option<i32>;
    /// Raw food that cooks into something.
    fn is_cookable(&self, item: &ItemKey) -> bool;
    /// The tool level for a tool class, `None` when the item is not that tool.
    fn tool_level(&self, item: &ItemKey, class: &str) -> Option<i32>;
    fn max_stack(&self, _item: &ItemKey) -> u32 {
        64
    }
    /// Uses left in a damageable item, `None` when it does not wear.
    fn durability(&self, _item: &ItemKey) -> Option<u32> {
        None
    }
    /// What stays behind after crafting (`getCraftingRemainingItem`, a bucket for a milk bucket).
    fn remainder(&self, _item: &ItemKey) -> Option<ItemKey> {
        None
    }
}

/// A recipe a building's crafting modules know (`IRecipeStorage`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CraftRecipe {
    pub id: String,
    pub output: ItemKey,
    pub output_count: u32,
    /// Cleaned input: item and amount per run.
    pub inputs: Vec<(ItemKey, u32)>,
    /// Tools used up slowly (`getCraftingTools`).
    pub tools: Vec<ItemKey>,
    pub secondary_outputs: Vec<ItemKey>,
    /// The block the work happens at (`getIntermediate`), e.g. `minecraft:furnace`; `None` for the
    /// crafting grid.
    pub intermediate: Option<String>,
}

impl Requestable {
    /// `getSuperClasses`, most specific first.
    pub fn types(&self) -> &'static [ReqType] {
        use ReqType::*;
        match self {
            Self::Opaque => &[],
            Self::Stack { minimum: true, .. } => &[
                MinimumStack,
                Stack,
                Concrete,
                Deliverable,
                Retryable,
                Requestable,
            ],
            Self::Stack { .. } => &[Stack, Concrete, Deliverable, Retryable, Requestable],
            Self::StackList { .. } => &[
                StackList,
                Concrete,
                NonExhaustive,
                Deliverable,
                Retryable,
                Requestable,
            ],
            Self::Tag { .. } => &[Tag, Deliverable, Retryable, Requestable],
            Self::Tool { .. } => &[Tool, Deliverable, Retryable, Requestable],
            Self::Food { .. } => &[Food, Deliverable, Retryable, Requestable],
            Self::Burnable { .. } => &[Burnable, Deliverable, Retryable, Requestable],
            Self::Delivery { .. } => &[Delivery, Deliveryman, Requestable],
            Self::Pickup { .. } => &[Pickup, Deliveryman, Requestable],
            Self::Crafting { public: true, .. } => &[PublicCrafting, Crafting, Requestable],
            Self::Crafting { .. } => &[PrivateCrafting, Crafting, Requestable],
        }
    }

    pub fn is_deliverable(&self) -> bool {
        self.types().contains(&ReqType::Deliverable)
    }

    pub fn is_concrete(&self) -> bool {
        self.types().contains(&ReqType::Concrete)
    }

    pub fn count(&self) -> u32 {
        match self {
            Self::Stack { count, .. }
            | Self::StackList { count, .. }
            | Self::Tag { count, .. }
            | Self::Food { count, .. }
            | Self::Burnable { count }
            | Self::Delivery { count, .. }
            | Self::Crafting { count, .. } => *count,
            Self::Tool { .. } | Self::Pickup { .. } | Self::Opaque => 1,
        }
    }

    /// `getMinimumCount`: the least that still helps.
    pub fn min_count(&self) -> u32 {
        match self {
            Self::Stack { min_count, .. }
            | Self::StackList { min_count, .. }
            | Self::Tag { min_count, .. }
            | Self::Crafting { min_count, .. } => *min_count,
            _ => 1,
        }
    }

    /// `INonExhaustiveDeliverable.getLeftOver`.
    pub fn leftover(&self) -> u32 {
        match self {
            Self::StackList { leftover, .. } => *leftover,
            _ => 0,
        }
    }

    pub fn can_be_resolved_by_building(&self) -> bool {
        match self {
            Self::Stack { building_ok, .. } => *building_ok,
            Self::Food { .. } => false,
            _ => true,
        }
    }

    /// `matches(ItemStack)`.
    pub fn matches(&self, item: &ItemKey, info: &dyn ItemInfo) -> bool {
        match self {
            Self::Stack {
                item: want,
                match_nbt,
                ..
            } => want.id == item.id && (!match_nbt || want.nbt == item.nbt),
            Self::StackList { items, .. } => {
                items.iter().any(|i| i.id == item.id && i.nbt == item.nbt)
            }
            Self::Tag { tag, .. } => info.in_tag(item, tag),
            Self::Tool {
                class,
                min_level,
                max_level,
            } => info
                .tool_level(item, class)
                .is_some_and(|l| (*min_level..=*max_level).contains(&l)),
            Self::Food {
                exclude,
                min_nutrition,
                ..
            } => {
                let Some(n) = info.nutrition(item) else {
                    return false;
                };
                !exclude.contains(item) && (info.is_cookable(item) || n >= *min_nutrition)
            }
            Self::Burnable { .. } => info.is_fuel(item),
            Self::Delivery { .. } | Self::Pickup { .. } | Self::Crafting { .. } | Self::Opaque => false,
        }
    }

    /// `copyWithCount`.
    pub fn with_count(&self, n: u32) -> Self {
        let mut c = self.clone();
        match &mut c {
            Self::Stack { count, .. }
            | Self::StackList { count, .. }
            | Self::Tag { count, .. }
            | Self::Food { count, .. }
            | Self::Burnable { count }
            | Self::Delivery { count, .. }
            | Self::Crafting { count, .. } => *count = n,
            Self::Tool { .. } | Self::Pickup { .. } | Self::Opaque => {}
        }
        c
    }
}

/// Who asked: a building, or a resolver asking on behalf of a request it took on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Requester {
    Building(BlockPos),
    Resolver(Token),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Request {
    pub id: Token,
    pub requester: Requester,
    pub request: Requestable,
    pub state: RequestState,
    pub parent: Option<Token>,
    pub children: Vec<Token>,
    /// Items on their way to the requester (`getDeliveries`).
    pub deliveries: Vec<(ItemKey, u32)>,
}

/// The resolver implementations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ResolverKind {
    /// `BuildingRequestResolver`: the building's own racks.
    Building,
    /// `WarehouseRequestResolver`: predicate requests (tags, tools, food, fuel).
    Warehouse,
    /// `WarehouseConcreteRequestResolver`: requests for named items.
    WarehouseConcrete,
    /// `DeliveryRequestResolver`.
    Delivery,
    /// `PickupRequestResolver`.
    Pickup,
    /// `StandardPlayerRequestResolver`: the player takes what nobody else can.
    Player,
    /// `StationRequestResolver`: a quarry hands its racks to the miner working there.
    Station,
    /// `Private`/`PublicWorkerCraftingRequestResolver`: answers a deliverable request with crafting
    /// requests. Private ones only serve their own building.
    CraftingRequest { public: bool },
    /// `Private`/`PublicWorkerCraftingProductionResolver`: crafts, after asking for the materials.
    CraftingProduction { public: bool },
    /// `StandardRetryingRequestResolver`: holds requests nobody can take now and tries again.
    Retrying,
}

impl ResolverKind {
    pub fn priority(self) -> i32 {
        match self {
            Self::Building => BUILDING_RESOLVER_PRIORITY,
            Self::Warehouse | Self::WarehouseConcrete => WAREHOUSE_RESOLVER_PRIORITY,
            Self::Delivery | Self::Pickup => DEFAULT_RESOLVER_PRIORITY,
            Self::Player => PLAYER_RESOLVER_PRIORITY,
            Self::Station => BUILDING_RESOLVER_PRIORITY,
            Self::CraftingRequest { .. } => CRAFTING_RESOLVER_PRIORITY,
            Self::CraftingProduction { .. } => DEFAULT_RESOLVER_PRIORITY,
            Self::Retrying => RETRYING_RESOLVER_PRIORITY,
        }
    }

    pub fn request_type(self) -> ReqType {
        match self {
            Self::Building | Self::Warehouse | Self::WarehouseConcrete => ReqType::Deliverable,
            Self::Delivery => ReqType::Delivery,
            Self::Pickup => ReqType::Pickup,
            Self::Player => ReqType::Requestable,
            Self::Station | Self::CraftingRequest { .. } => ReqType::Deliverable,
            Self::CraftingProduction { public: true } => ReqType::PublicCrafting,
            Self::CraftingProduction { public: false } => ReqType::PrivateCrafting,
            Self::Retrying => ReqType::Retryable,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Resolver {
    pub id: Token,
    pub kind: ResolverKind,
    /// The providing building (the colony's position for the player resolver).
    pub location: BlockPos,
    /// The job of a crafting resolver.
    #[serde(default)]
    pub job: Option<String>,
}

/// Resolver and requester lifecycle hooks from `IRequestResolver` / `IRequester`.
pub trait ResolverCallbacks {
    fn on_assigned_request_being_cancelled(&self, manager: &mut RequestManager, request: &Request);
    fn on_assigned_request_cancelled(&self, manager: &mut RequestManager, request: &Request);
    fn on_requested_request_complete(&self, manager: &mut RequestManager, request: &Request);
    fn on_requested_request_cancelled(&self, manager: &mut RequestManager, request: &Request);
}

impl ResolverCallbacks for Resolver {
    fn on_assigned_request_being_cancelled(&self, manager: &mut RequestManager, request: &Request) {
        match self.kind {
            ResolverKind::Player => manager.player_requests.retain(|id| *id != request.id),
            ResolverKind::Retrying => { manager.retrying.remove(&request.id); }
            _ => {}
        }
    }

    fn on_assigned_request_cancelled(&self, manager: &mut RequestManager, request: &Request) {
        match self.kind {
            ResolverKind::Delivery | ResolverKind::Pickup => {
                if let Some(queue) = manager.queues.get_mut(&self.location) {
                    queue.retain(|id| *id != request.id);
                }
                // TODO(Port) group 5: remove the live deliveryman's assigned task.
            }
            ResolverKind::CraftingProduction { public: true } => {
                if let Some(queue) = manager.crafting_queues.get_mut(&self.location) {
                    queue.retain(|id| *id != request.id);
                }
                // TODO(Port) group 5: notify the live crafter job.
            }
            _ => {}
        }
    }

    fn on_requested_request_complete(&self, _manager: &mut RequestManager, _request: &Request) {
        // TODO(Port) group 5: resolver-specific live inventory and delivery effects.
    }

    fn on_requested_request_cancelled(&self, _manager: &mut RequestManager, _request: &Request) {
        // TODO(Port) group 5: resolver-specific live AI callbacks.
    }
}

/// The rest of the colony as the request system sees it.
pub trait RequestWorld {
    fn items(&self) -> &dyn ItemInfo;
    /// Item stacks in a building's racks, in container order.
    fn building_stacks(&self, pos: BlockPos) -> Vec<(ItemKey, u32)>;
    /// Stacks in a warehouse's racks with the rack they lie in
    /// (`getMatchingItemStacksInWarehouse`).
    fn warehouse_stacks(&self, pos: BlockPos) -> Vec<(ItemKey, u32, BlockPos)>;
    fn is_warehouse(&self, pos: BlockPos) -> bool;
    /// The warehouse has couriers assigned.
    fn has_couriers(&self, pos: BlockPos) -> bool;
    /// Items the building holds back for other requests (`reservedStacksExcluding`).
    fn reserved(&self, _pos: BlockPos, _item: &ItemKey) -> u32 {
        0
    }
    fn building_level(&self, _pos: BlockPos) -> i32 {
        1
    }
    /// Recipes of the building's crafting modules, in module order.
    fn recipes(&self, _pos: BlockPos) -> Vec<CraftRecipe> {
        Vec::new()
    }
    /// A citizen with this job works in the building (`hasModuleForJob`; for public crafting, a
    /// crafter that can take tasks).
    fn has_worker(&self, _pos: BlockPos, _job: &str) -> bool {
        false
    }
    /// Extra inventory slots from research (`CITIZEN_INV_SLOTS`).
    fn inventory_bonus(&self) -> u32 {
        0
    }
    /// A quarry (`station`) hosts a citizen whose work building is `requester` and who needs the
    /// request (`StationRequestResolver`).
    fn station_serves(&self, _station: BlockPos, _requester: BlockPos) -> bool {
        false
    }
    /// The chunk at this position is loaded (couriers skip unloaded targets).
    fn is_loaded(&self, _pos: BlockPos) -> bool {
        true
    }
}

/// What requesters are told (`onRequestedRequestComplete` / `onRequestedRequestCancelled`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum RequestEvent {
    Completed {
        requester: Requester,
        token: Token,
    },
    Cancelled {
        requester: Requester,
        token: Token,
    },
    /// A private crafter's materials are in: the building runs the recipe `times` times
    /// (`fullFillRecipe`).
    Craft {
        building: BlockPos,
        recipe: String,
        times: u32,
    },
}

/// `StandardRequestManager` with its data stores.
#[derive(Debug, Clone, PartialEq)]
pub struct PendingJavaRequest {
    pub building_store: u128,
    pub citizen: i32,
    pub requestable_type: OpaqueNbt,
    pub request: OpaqueNbt,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RequestManager {
    next_token: Token,
    /// Mapping of persisted Java UUIDs to local model tokens.
    #[serde(default)]
    pub imported_tokens: ImportedTokens,
    /// Original Java manager envelope, including unsupported stores and payloads.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub java_nbt: Option<OpaqueNbt>,
    /// Transient serialization context for newly-created Java requests.
    #[serde(skip)]
    pub pending_java_requests: BTreeMap<Token, PendingJavaRequest>,
    pub requests: BTreeMap<Token, Request>,
    /// Resolvers in registration order.
    pub resolvers: Vec<Resolver>,
    /// Requestable type (including supertypes) → registered resolver IDs.
    #[serde(default)]
    pub type_assignments: BTreeMap<ReqType, Vec<Token>>,
    /// Resolver → requests it took on.
    pub assignments: BTreeMap<Token, Vec<Token>>,
    /// Each warehouse's courier queue (`WarehouseRequestQueueModule`).
    #[serde(with = "pos_map")]
    pub queues: BTreeMap<BlockPos, Vec<Token>>,
    /// Requests waiting for the player.
    pub player_requests: Vec<Token>,
    /// Public crafting tasks per crafter building, in the order they were scheduled.
    #[serde(with = "pos_map")]
    pub crafting_queues: BTreeMap<BlockPos, Vec<Token>>,
    /// The retrying resolver's requests: tries so far and ticks left until the next try.
    pub retrying: BTreeMap<Token, (u32, i32)>,
    #[serde(default)]
    retry_current: Option<Token>,
    pub events: Vec<RequestEvent>,
    player_resolver: Option<Token>,
    #[serde(default)]
    retrying_resolver: Option<Token>,
    /// Transient blacklist while provider resolvers are being removed.
    #[serde(skip)]
    removing_resolvers: Vec<Token>,
}

/// `StandardRetryingRequestResolver.MAX_RETRIES` and `RETRY_DELAY` (in request-system ticks).
pub const MAX_RETRIES: u32 = 3;
pub const RETRY_DELAY: i32 = 1200;
/// `Constants.MAX_CRAFTING_CYCLE_DEPTH`.
const MAX_CRAFTING_CYCLE_DEPTH: u32 = 20;

/// What a building offers the request system (its modules' `createResolvers`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProviderSpec {
    /// Worker modules: job, and whether it crafts privately (`NoPrivateCrafterWorkerModule` does not).
    pub workers: Vec<(String, bool)>,
    /// Jobs of the crafting modules (public crafting).
    pub crafting_jobs: Vec<String>,
    pub warehouse: bool,
    pub station: bool,
}

impl ProviderSpec {
    /// From the building registry.
    pub fn for_type(reg: &crate::buildings::BuildingRegistry, type_id: &str) -> Self {
        let mut s = Self {
            warehouse: type_id == "minecolonies:warehouse",
            ..Self::default()
        };
        let Some(t) = reg.get(type_id) else { return s };
        for key in &t.modules {
            let Some(m) = reg.modules.get(key) else {
                continue;
            };
            if let Some(w) = &m.worker {
                s.workers
                    .push((w.job.clone(), m.kind != "NoPrivateCrafterWorkerModule"));
            }
            if let Some(j) = &m.crafting_job {
                s.crafting_jobs.push(j.clone());
            }
            s.station |= m.station;
        }
        s
    }
}

/// Saves a position-keyed map as a list of pairs (JSON keys must be strings).
mod pos_map {
    use super::{BTreeMap, BlockPos, Token};
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    pub fn serialize<S: Serializer>(
        m: &BTreeMap<BlockPos, Vec<Token>>,
        s: S,
    ) -> Result<S::Ok, S::Error> {
        m.iter().collect::<Vec<_>>().serialize(s)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        d: D,
    ) -> Result<BTreeMap<BlockPos, Vec<Token>>, D::Error> {
        Ok(Vec::<(BlockPos, Vec<Token>)>::deserialize(d)?
            .into_iter()
            .collect())
    }
}

fn distance(a: BlockPos, b: BlockPos) -> f64 {
    let d = |i: usize| f64::from(a[i] - b[i]);
    (d(0) * d(0) + d(1) * d(1) + d(2) * d(2)).sqrt()
}

impl RequestManager {
    /// Intern a persisted UUID and reserve its token before creating new objects.
    pub fn import_uuid(&mut self, uuid: u128) -> Option<Token> {
        if let Some(&token) = self.imported_tokens.by_uuid.get(&uuid) {
            self.reserve_imported_tokens_through(token);
            return Some(token);
        }
        let last = self.imported_tokens.by_token.last_key_value().map_or(0, |(&id, _)| id);
        let token = self.next_token.max(last).checked_add(1)?;
        if !self.imported_tokens.associate(token, uuid) { return None; }
        self.reserve_imported_tokens_through(token);
        Some(token)
    }

    /// A manager with the colony's player resolver.
    pub fn new(colony_center: BlockPos) -> Self {
        let mut m = Self::default();
        let id = m.add_resolver(ResolverKind::Player, colony_center);
        m.player_resolver = Some(id);
        m.retrying_resolver = Some(m.add_resolver(ResolverKind::Retrying, colony_center));
        m
    }

    /// Adds a building's resolvers in Java's module order: per worker module the building
    /// resolver (and private crafting), per crafting module public crafting, then the warehouse's
    /// and the station's own.
    pub fn add_building(&mut self, pos: BlockPos, spec: &ProviderSpec) -> Vec<Token> {
        let mut out = Vec::new();
        for (job, private) in &spec.workers {
            out.push(self.add_resolver(ResolverKind::Building, pos));
            if *private {
                out.push(self.add_job_resolver(
                    ResolverKind::CraftingRequest { public: false },
                    pos,
                    job,
                ));
                out.push(self.add_job_resolver(
                    ResolverKind::CraftingProduction { public: false },
                    pos,
                    job,
                ));
            }
        }
        for job in &spec.crafting_jobs {
            out.push(self.add_job_resolver(
                ResolverKind::CraftingRequest { public: true },
                pos,
                job,
            ));
            out.push(self.add_job_resolver(
                ResolverKind::CraftingProduction { public: true },
                pos,
                job,
            ));
        }
        if spec.warehouse {
            out.extend(self.add_provider(
                pos,
                &[
                    ResolverKind::Warehouse,
                    ResolverKind::WarehouseConcrete,
                    ResolverKind::Delivery,
                    ResolverKind::Pickup,
                ],
            ));
        }
        if spec.station {
            out.push(self.add_resolver(ResolverKind::Station, pos));
        }
        out
    }

    pub fn add_job_resolver(&mut self, kind: ResolverKind, location: BlockPos, job: &str) -> Token {
        let id = self.add_resolver(kind, location);
        self.resolvers.last_mut().expect("just added").job = Some(job.to_owned());
        id
    }

    fn token(&mut self) -> Token {
        self.next_token += 1;
        self.next_token
    }

    /// Reserve IDs imported by a persistence adapter before generating new tokens.
    pub fn reserve_imported_tokens_through(&mut self, last: Token) {
        self.next_token = self.next_token.max(last);
    }

    pub fn add_resolver(&mut self, kind: ResolverKind, location: BlockPos) -> Token {
        let id = self.token();
        self.resolvers.push(Resolver {
            id,
            kind,
            location,
            job: None,
        });
        for ty in kind.request_type().supertypes() {
            self.type_assignments.entry(*ty).or_default().push(id);
        }
        id
    }

    /// Register an already identified resolver from persistent storage.
    pub fn import_resolver(&mut self, resolver: Resolver) -> Result<(), &'static str> {
        if self.resolvers.iter().any(|existing| existing.id == resolver.id) {
            return Err("duplicate resolver token");
        }
        if matches!(resolver.kind, ResolverKind::Player) {
            if self.player_resolver.is_some() { return Err("duplicate player resolver"); }
            self.player_resolver = Some(resolver.id);
        }
        if matches!(resolver.kind, ResolverKind::Retrying) {
            if self.retrying_resolver.is_some() { return Err("duplicate retrying resolver"); }
            self.retrying_resolver = Some(resolver.id);
        }
        for ty in resolver.kind.request_type().supertypes() {
            self.type_assignments.entry(*ty).or_default().push(resolver.id);
        }
        self.reserve_imported_tokens_through(resolver.id);
        self.resolvers.push(resolver);
        Ok(())
    }

    /// The resolvers a building provides (`createResolvers`): workers' buildings answer from their
    /// racks; a warehouse also answers from its racks and runs the couriers.
    pub fn resolver_kinds(has_worker: bool, warehouse: bool) -> Vec<ResolverKind> {
        let mut v = Vec::new();
        if has_worker {
            v.push(ResolverKind::Building);
        }
        if warehouse {
            v.extend([
                ResolverKind::Warehouse,
                ResolverKind::WarehouseConcrete,
                ResolverKind::Delivery,
                ResolverKind::Pickup,
            ]);
        }
        v
    }

    /// `onProviderAddedToColony`.
    pub fn add_provider(&mut self, pos: BlockPos, kinds: &[ResolverKind]) -> Vec<Token> {
        kinds.iter().map(|k| self.add_resolver(*k, pos)).collect()
    }

    /// `onProviderRemovedFromColony` + `removeRequester`: the building's own requests are
    /// cancelled and the requests its resolvers held go to other resolvers.
    pub fn remove_provider(&mut self, w: &dyn RequestWorld, pos: BlockPos) -> Result<(), &'static str> {
        let own: Vec<Token> = self
            .requests
            .values()
            .filter(|r| r.requester == Requester::Building(pos))
            .map(|r| r.id)
            .collect();
        for t in own {
            self.on_cancelled(w, t);
        }
        let gone: Vec<Token> = self
            .resolvers
            .iter()
            .filter(|r| {
                r.location == pos
                    && !matches!(r.kind, ResolverKind::Player | ResolverKind::Retrying)
            })
            .map(|r| r.id)
            .collect();
        self.removing_resolvers.extend(gone.iter().copied());
        for rid in &gone {
            for t in self.assignments.get(rid).cloned().unwrap_or_default() {
                if !self.requests.contains_key(&t) {
                    continue;
                }
                for c in self.requests[&t].children.clone() {
                    self.cancel_directly(c);
                }
            }
            for t in self.assignments.get(rid).cloned().unwrap_or_default() {
                self.reassign(w, t, &gone);
            }
        }
        // Do not unregister a resolver that still owns requests.
        let result = self.remove_resolvers(&gone);
        self.removing_resolvers.retain(|id| !gone.contains(id));
        result?;
        self.queues.remove(&pos);
        Ok(())
    }

    /// `RequestHandler.removeRequester`: cancel all requests from a requester.
    pub fn remove_requester(&mut self, w: &dyn RequestWorld, requester: Requester) {
        let to_cancel: Vec<Token> = self
            .requests
            .values()
            .filter(|r| r.requester == requester)
            .map(|r| r.id)
            .collect();
        for t in to_cancel {
            self.on_cancelled(w, t);
        }
    }

    /// `RequestHandler.getRequestsMadeByRequester`: all requests by a requester.
    pub fn requests_by_requester(&self, requester: &Requester) -> Vec<&Request> {
        self.requests
            .values()
            .filter(|r| &r.requester == requester)
            .collect()
    }

    /// `ResolverHandler.removeResolver` by token.
    pub fn remove_resolver(&mut self, token: Token) -> Result<(), &'static str> {
        let idx = self.resolvers.iter().position(|r| r.id == token)
            .ok_or("Resolver not found")?;
        // Check if resolver has assigned requests
        if let Some(assigned) = self.assignments.get(&token)
            && !assigned.is_empty()
        {
            return Err("Cannot remove a resolver that is still in use. Reassign all registered requests before removing");
        }

        let resolver = self.resolvers.remove(idx);
        for ty in resolver.kind.request_type().supertypes() {
            if let Some(ids) = self.type_assignments.get_mut(ty) {
                ids.retain(|id| *id != token);
            }
        }
        Ok(())
    }

    /// `ResolverHandler.getRequestsAssignedToResolver`.
    pub fn get_resolver_requests(&self, resolver_token: Token) -> Vec<Token> {
        self.assignments.get(&resolver_token).cloned().unwrap_or_default()
    }

    /// `ResolverHandler.removeResolvers` (multiple).
    pub fn remove_resolvers(&mut self, tokens: &[Token]) -> Result<(), &'static str> {
        for token in tokens {
            self.remove_resolver(*token)?;
        }
        Ok(())
    }

    /// `ResolverHandler.isBeingRemoved`: checks temp blacklist during provider removal.
    pub fn is_being_removed(&self, token: Token) -> bool {
        self.removing_resolvers.contains(&token)
    }

    /// `ProviderHandler.getRegisteredResolvers` by provider position.
    pub fn get_provider_resolvers(&self, pos: BlockPos) -> Vec<Token> {
        self.resolvers
            .iter()
            .filter(|r| r.location == pos
                && !matches!(r.kind, ResolverKind::Player | ResolverKind::Retrying))
            .map(|r| r.id)
            .collect()
    }

    /// `StandardRequestManager.getPlayerResolver`.
    pub fn player_resolver(&self) -> Option<Token> {
        self.player_resolver
    }

    /// `StandardRequestManager.getRetryingRequestResolver`.
    pub fn retrying_resolver(&self) -> Option<Token> {
        self.retrying_resolver
    }

    fn resolver(&self, id: Token) -> Option<&Resolver> {
        self.resolvers.iter().find(|r| r.id == id)
    }

    /// The resolver a request is assigned to.
    pub fn resolver_for(&self, token: Token) -> Option<Token> {
        self.assignments
            .iter()
            .find(|(_, v)| v.contains(&token))
            .map(|(r, _)| *r)
    }

    pub fn get(&self, token: Token) -> Option<&Request> {
        self.requests.get(&token)
    }

    /// `createRequest`: registers a new request in state `Created`.
    pub fn create(&mut self, requester: Requester, request: Requestable) -> Token {
        let id = self.token();
        self.requests.insert(
            id,
            Request {
                id,
                requester,
                request,
                state: RequestState::Created,
                parent: None,
                children: Vec::new(),
                deliveries: Vec::new(),
            },
        );
        id
    }

    /// `createRequest` + `assignRequest`, as buildings do.
    pub fn create_and_assign(
        &mut self,
        w: &dyn RequestWorld,
        requester: Requester,
        request: Requestable,
    ) -> Token {
        let t = self.create(requester, request);
        self.assign(w, t, &[]);
        t
    }

    fn set_state(&mut self, t: Token, s: RequestState) {
        if let Some(r) = self.requests.get_mut(&t) {
            r.state = s;
        }
    }

    // ---- resolver behaviour ----

    fn requester_location(&self, r: &Request) -> BlockPos {
        match r.requester {
            Requester::Building(p) => p,
            Requester::Resolver(id) => self.resolver(id).map_or([0, 0, 0], |x| x.location),
        }
    }

    fn chain_valid(&self, t: Token) -> bool {
        // `isRequestChainValid` walks up to the root and accepts.
        let mut cur = self.requests.get(&t).and_then(|r| r.parent);
        let mut guard = 0;
        while let Some(p) = cur {
            guard += 1;
            if guard > 1000 {
                return false;
            }
            cur = self.requests.get(&p).and_then(|r| r.parent);
        }
        true
    }

    fn warehouse_internal_count(
        &self,
        w: &dyn RequestWorld,
        kind: ResolverKind,
        pos: BlockPos,
        r: &Requestable,
    ) -> u32 {
        let info = w.items();
        let stacks = w.warehouse_stacks(pos);
        match kind {
            ResolverKind::Warehouse if !r.is_concrete() => stacks
                .iter()
                .filter(|(k, _, _)| r.matches(k, info))
                .map(|(_, n, _)| n)
                .sum(),
            ResolverKind::WarehouseConcrete if r.is_concrete() => {
                let total: u32 = stacks
                    .iter()
                    .filter(|(k, _, _)| r.matches(k, info))
                    .map(|(_, n, _)| n)
                    .sum();
                total.saturating_sub(r.leftover())
            }
            _ => 0,
        }
    }

    fn can_resolve(&self, w: &dyn RequestWorld, res: &Resolver, t: Token) -> bool {
        let r = &self.requests[&t];
        let req_loc = self.requester_location(r);
        let info = w.items();
        match res.kind {
            ResolverKind::Player => true,
            ResolverKind::Building => {
                if req_loc != res.location
                    || w.is_warehouse(res.location)
                    || !r.request.can_be_resolved_by_building()
                {
                    return false;
                }
                // Items the parent request asks for are not taken from the building itself.
                let parent_req = r
                    .parent
                    .and_then(|p| self.requests.get(&p))
                    .map(|p| &p.request);
                let n: u32 = w
                    .building_stacks(res.location)
                    .iter()
                    .filter(|(k, _)| {
                        r.request.matches(k, info)
                            && !parent_req
                                .is_some_and(|pr| pr.is_deliverable() && pr.matches(k, info))
                    })
                    .map(|(_, n)| n)
                    .sum();
                n >= r.request.min_count()
            }
            ResolverKind::Warehouse | ResolverKind::WarehouseConcrete => {
                if req_loc == res.location || !w.is_warehouse(res.location) {
                    return false;
                }
                if matches!(r.request, Requestable::Stack { minimum: true, .. })
                    && w.is_warehouse(req_loc)
                {
                    return false;
                }
                if !self.chain_valid(t) {
                    return false;
                }
                let mut total =
                    self.warehouse_internal_count(w, res.kind, res.location, &r.request);
                if total == 0 {
                    return false;
                }
                let others: Vec<BlockPos> = self
                    .resolvers
                    .iter()
                    .filter(|o| {
                        o.kind == res.kind
                            && o.location != res.location
                            && w.is_warehouse(o.location)
                    })
                    .map(|o| o.location)
                    .collect();
                for o in others {
                    total += self.warehouse_internal_count(w, res.kind, o, &r.request);
                    if total >= r.request.count() {
                        return true;
                    }
                }
                total >= r.request.min_count()
            }
            ResolverKind::Delivery | ResolverKind::Pickup => {
                if !w.is_warehouse(res.location) {
                    return false;
                }
                if w.is_warehouse(req_loc) && req_loc != res.location {
                    return false;
                }
                w.has_couriers(res.location)
            }
            ResolverKind::Station => {
                if w.is_warehouse(res.location)
                    || req_loc == res.location
                    || !w.station_serves(res.location, req_loc)
                {
                    return false;
                }
                self.building_count_excluding_parent(w, res.location, r) > 0
            }
            ResolverKind::CraftingRequest { public } => {
                (public || req_loc == res.location) && self.can_craft_for(w, res, t, public)
            }
            ResolverKind::CraftingProduction { .. } => req_loc == res.location,
            // Java's check here never refuses (it reads the attempt count backwards); the retry
            // limit works through the blacklist in `tick`.
            ResolverKind::Retrying => true,
        }
    }

    /// Matching items in a building's racks, minus those the parent request wants too.
    fn building_count_excluding_parent(
        &self,
        w: &dyn RequestWorld,
        pos: BlockPos,
        r: &Request,
    ) -> u32 {
        let info = w.items();
        let parent_req = r
            .parent
            .and_then(|p| self.requests.get(&p))
            .map(|p| &p.request);
        w.building_stacks(pos)
            .iter()
            .filter(|(k, _)| {
                r.request.matches(k, info)
                    && !parent_req.is_some_and(|pr| pr.is_deliverable() && pr.matches(k, info))
            })
            .map(|(_, n)| n)
            .sum()
    }

    /// Same request apart from the count (Java compares the requestables with `equals`).
    fn same_kind(a: &Requestable, b: &Requestable) -> bool {
        match (a, b) {
            (Requestable::Stack { item: x, .. }, Requestable::Stack { item: y, .. }) => x == y,
            _ => a.with_count(0) == b.with_count(0),
        }
    }

    /// `createsCraftingCycle`: the same thing (in no greater amount) is already being asked for
    /// further up the chain.
    fn creates_cycle(&self, from: Token, target: &Requestable, target_req: Option<Token>) -> bool {
        let mut cur = Some(from);
        let mut depth = 0;
        while let Some(t) = cur {
            if depth > MAX_CRAFTING_CYCLE_DEPTH {
                return true;
            }
            let Some(r) = self.requests.get(&t) else {
                return false;
            };
            if target_req != Some(t)
                && Self::same_kind(&r.request, target)
                && r.request.is_deliverable()
                && r.request.count() <= target.count()
            {
                return true;
            }
            cur = r.parent;
            depth += 1;
        }
        false
    }

    /// `canResolveForBuilding` of the crafting request resolvers.
    fn can_craft_for(&self, w: &dyn RequestWorld, res: &Resolver, t: Token, public: bool) -> bool {
        let Some(job) = res.job.as_deref() else {
            return false;
        };
        if w.building_level(res.location) <= 0 || !w.has_worker(res.location, job) {
            return false;
        }
        let r = &self.requests[&t];
        if self.creates_cycle(t, &r.request, Some(t)) {
            return false;
        }
        let food = matches!(r.request, Requestable::Food { .. });
        let info = w.items();
        for recipe in w.recipes(res.location) {
            if !r.request.matches(&recipe.output, info) {
                continue;
            }
            let furnace = recipe.intermediate.as_deref() == Some("minecraft:furnace");
            let grid = recipe
                .intermediate
                .as_deref()
                .is_none_or(|i| i == "minecraft:air");
            if (food && furnace) || !(public || grid) || recipe.output_count == 0 {
                continue;
            }
            let runs = r.request.count() / recipe.output_count;
            let cycle = recipe.inputs.iter().any(|(item, amount)| {
                let n = amount * runs;
                let st = Requestable::Stack {
                    item: item.clone(),
                    match_nbt: true,
                    count: n,
                    min_count: n,
                    building_ok: true,
                    minimum: false,
                };
                self.creates_cycle(t, &st, None)
            });
            if !cycle {
                return true;
            }
        }
        false
    }

    /// `createRequestsForRecipe` of the crafting request resolvers: crafting requests in batches
    /// small enough for the crafter's inventory.
    fn crafting_batches(
        &mut self,
        w: &dyn RequestWorld,
        res: &Resolver,
        public: bool,
        recipe: &CraftRecipe,
        count: u32,
        min_count: u32,
    ) -> Vec<Token> {
        let info = w.items();
        let slots = 27 + w.inventory_bonus();
        let max_slots = slots - slots % 8;
        let out_n = recipe.output_count.max(1);
        let mut runs = count.div_ceil(out_n);
        let mut min_runs = min_count.div_ceil(out_n);
        let mut batch = runs;
        let mut total = u32::MAX;
        let helpers: Vec<&ItemKey> = recipe
            .tools
            .iter()
            .chain(&recipe.secondary_outputs)
            .collect();
        while total > max_slots {
            let mut needed = (out_n * batch).div_ceil(info.max_stack(&recipe.output).max(1));
            for (item, amount) in &recipe.inputs {
                if helpers.iter().any(|h| h.id == item.id) {
                    needed += 1;
                } else {
                    needed += (amount * batch).div_ceil(info.max_stack(item).max(1));
                }
            }
            if needed > max_slots {
                batch =
                    (f64::from(batch) * (f64::from(max_slots) / f64::from(needed))).floor() as u32;
            }
            total = total.min(needed);
        }
        let batch = batch.max(1);
        let mut out = Vec::new();
        while runs > 0 {
            let req = Requestable::Crafting {
                public,
                item: recipe.output.clone(),
                count: batch.min(runs),
                min_count: batch.min(min_runs).max(1),
                recipe: recipe.id.clone(),
            };
            out.push(self.create(Requester::Resolver(res.id), req));
            runs = runs.saturating_sub(batch);
            min_runs = min_runs.saturating_sub(batch);
        }
        out
    }

    /// The building has the materials for `runs` runs of the recipe.
    fn fulfillable(w: &dyn RequestWorld, pos: BlockPos, recipe: &CraftRecipe, runs: u32) -> bool {
        let stacks = w.building_stacks(pos);
        recipe.inputs.iter().all(|(item, amount)| {
            let have: u32 = stacks
                .iter()
                .filter(|(k, _)| k == item)
                .map(|(_, n)| n)
                .sum();
            have >= amount * runs
        })
    }

    /// `AbstractCraftingProductionResolver.createRequestsForRecipe`: material requests.
    fn material_requests(
        &mut self,
        w: &dyn RequestWorld,
        res: &Resolver,
        recipe: &CraftRecipe,
        count: u32,
        min_count: u32,
    ) -> Vec<Token> {
        let info = w.items();
        let mut out = Vec::new();
        for (item, amount) in &recipe.inputs {
            let (n, min, exact) = if recipe.secondary_outputs.iter().any(|x| x.id == item.id) {
                (*amount, *amount, false)
            } else if recipe.tools.iter().any(|x| x.id == item.id) {
                let n = info
                    .durability(item)
                    .map_or(*amount, |d| count.div_ceil(d.max(1)));
                (n, n, false)
            } else if info.remainder(item).is_some_and(|c| c.id == item.id) {
                (*amount, *amount, false)
            } else {
                (amount * count, amount * min_count, true)
            };
            let st = Requestable::Stack {
                item: item.clone(),
                match_nbt: exact,
                count: n,
                min_count: min,
                building_ok: true,
                minimum: false,
            };
            out.push(self.create(Requester::Resolver(res.id), st));
        }
        out
    }

    /// `attemptResolveRequest`: `None` when the resolver turns it down, else the child requests
    /// it needs first.
    fn attempt(&mut self, w: &dyn RequestWorld, res: &Resolver, t: Token) -> Option<Vec<Token>> {
        let r = self.requests[&t].clone();
        let info = w.items();
        match res.kind {
            ResolverKind::Player => Some(Vec::new()),
            ResolverKind::Delivery | ResolverKind::Pickup => {
                w.has_couriers(res.location).then(Vec::new)
            }
            ResolverKind::Building | ResolverKind::Station => {
                let mut available: u32 = w
                    .building_stacks(res.location)
                    .iter()
                    .filter(|(k, _)| r.request.matches(k, info))
                    .map(|(_, n)| n)
                    .sum();
                if let Requestable::Stack { item, .. } = &r.request {
                    available = available.saturating_sub(w.reserved(res.location, item));
                }
                if available == 0 {
                    return None;
                }
                if available >= r.request.count() || available >= r.request.min_count() {
                    return Some(Vec::new());
                }
                let rest = r.request.with_count(r.request.count() - available);
                Some(vec![self.create(Requester::Resolver(res.id), rest)])
            }
            ResolverKind::Warehouse | ResolverKind::WarehouseConcrete => {
                let available = self.available_in_warehouse(w, res.location, &r.request);
                if available >= r.request.count() || available >= r.request.min_count() {
                    return Some(Vec::new());
                }
                let rest = r.request.with_count(r.request.count() - available);
                Some(vec![self.create(Requester::Resolver(res.id), rest)])
            }
            ResolverKind::Retrying => Some(Vec::new()),
            ResolverKind::CraftingRequest { public } => {
                let recipe = w
                    .recipes(res.location)
                    .into_iter()
                    .find(|rc| r.request.matches(&rc.output, info))?;
                Some(self.crafting_batches(
                    w,
                    res,
                    public,
                    &recipe,
                    r.request.count(),
                    r.request.min_count(),
                ))
            }
            ResolverKind::CraftingProduction { public } => {
                let Requestable::Crafting {
                    recipe: id,
                    count,
                    min_count,
                    ..
                } = &r.request
                else {
                    return None;
                };
                let recipes = w.recipes(res.location);
                let recipe = recipes.iter().find(|rc| &rc.id == id)?.clone();
                if public
                    && !res
                        .job
                        .as_deref()
                        .is_some_and(|j| w.has_worker(res.location, j))
                {
                    return None;
                }
                let ready = recipes
                    .iter()
                    .filter(|rc| rc.output.id == recipe.output.id)
                    .any(|rc| Self::fulfillable(w, res.location, rc, *count));
                if ready {
                    return Some(Vec::new());
                }
                Some(self.material_requests(w, res, &recipe, *count, *min_count))
            }
        }
    }

    /// Matching stacks of a warehouse after keeping the request's leftover of each item.
    fn warehouse_takeable(
        w: &dyn RequestWorld,
        pos: BlockPos,
        r: &Requestable,
    ) -> Vec<(ItemKey, u32, BlockPos)> {
        let info = w.items();
        let keep = r.leftover();
        let mut kept: BTreeMap<ItemKey, u32> = BTreeMap::new();
        let mut out = Vec::new();
        for (k, n, at) in w.warehouse_stacks(pos) {
            if n == 0 || !r.matches(&k, info) {
                continue;
            }
            let mut left = n;
            if keep > 0 {
                let already = kept.entry(k.clone()).or_default();
                if *already < keep {
                    let hold = (keep - *already).min(n);
                    *already += hold;
                    left -= hold;
                }
            }
            if left > 0 {
                out.push((k, left, at));
            }
        }
        out
    }

    fn available_in_warehouse(&self, w: &dyn RequestWorld, pos: BlockPos, r: &Requestable) -> u32 {
        Self::warehouse_takeable(w, pos, r)
            .iter()
            .map(|(_, n, _)| n)
            .sum()
    }

    /// `getSuitabilityMetric`: lower is better.
    fn metric(&self, res: &Resolver, t: Token) -> i32 {
        let r = &self.requests[&t];
        let d = distance(self.requester_location(r), res.location) as i32;
        match res.kind {
            ResolverKind::Warehouse | ResolverKind::WarehouseConcrete | ResolverKind::Delivery => {
                (d / 10).max(1) + self.queues.get(&res.location).map_or(0, Vec::len) as i32
            }
            ResolverKind::Pickup => d,
            _ => 0,
        }
    }

    /// `resolveRequest` of the assigned resolver.
    fn run_resolver(&mut self, w: &dyn RequestWorld, res: &Resolver, t: Token) {
        match res.kind {
            ResolverKind::Building | ResolverKind::Station => {
                let r = self.requests[&t].request.clone();
                let total = r.count();
                let mut got = 0;
                let mut deliveries = Vec::new();
                for (k, n) in w.building_stacks(res.location) {
                    if got < total && r.matches(&k, w.items()) {
                        got += n;
                        deliveries.push((k, n));
                    }
                }
                self.requests
                    .get_mut(&t)
                    .expect("known")
                    .deliveries
                    .extend(deliveries);
                self.update_state(w, t, RequestState::Resolved);
            }
            ResolverKind::Warehouse | ResolverKind::WarehouseConcrete => {
                self.update_state(w, t, RequestState::Resolved)
            }
            ResolverKind::Delivery | ResolverKind::Pickup => {
                if w.is_warehouse(res.location) && w.has_couriers(res.location) {
                    self.queues.entry(res.location).or_default().push(t);
                }
            }
            ResolverKind::Player => {
                if !self.player_requests.contains(&t) {
                    self.player_requests.push(t);
                }
            }
            ResolverKind::Retrying => {
                let tries = self.retrying.get(&t).map_or(1, |(n, _)| n + 1);
                self.retrying.insert(t, (tries, RETRY_DELAY));
            }
            ResolverKind::CraftingRequest { .. } => self.update_state(w, t, RequestState::Resolved),
            ResolverKind::CraftingProduction { public: false } => {
                let Requestable::Crafting { recipe, count, .. } = self.requests[&t].request.clone()
                else {
                    return;
                };
                self.set_state(t, RequestState::Finalizing);
                if !w.recipes(res.location).iter().any(|rc| rc.id == recipe) {
                    self.update_state(w, t, RequestState::Failed);
                    return;
                }
                self.events.push(RequestEvent::Craft {
                    building: res.location,
                    recipe,
                    times: count,
                });
                self.update_state(w, t, RequestState::Resolved);
            }
            ResolverKind::CraftingProduction { public: true } => {
                // The crafter AI crafts and reports with `crafted`.
                if !self
                    .crafting_queues
                    .get(&res.location)
                    .is_some_and(|q| q.contains(&t))
                {
                    self.update_state(w, t, RequestState::Cancelled);
                }
            }
        }
    }

    /// `onRequestAssigned`: a public crafter building schedules the task for its crafter.
    fn on_assigned(&mut self, w: &dyn RequestWorld, res: &Resolver, t: Token) {
        if let ResolverKind::CraftingProduction { public: true } = res.kind
            && res
                .job
                .as_deref()
                .is_some_and(|j| w.has_worker(res.location, j))
        {
            self.crafting_queues
                .entry(res.location)
                .or_default()
                .push(t);
        }
    }

    /// A public crafter finished a task (`onTaskBeingResolved` … `RESOLVED`): what it made goes to
    /// whoever asked.
    pub fn crafted(&mut self, w: &dyn RequestWorld, t: Token, produced: Vec<(ItemKey, u32)>) {
        if let Some(r) = self.requests.get_mut(&t) {
            r.deliveries = produced;
            self.update_state(w, t, RequestState::Resolved);
        }
    }

    /// Public crafting tasks waiting at a crafter building.
    pub fn crafting_tasks(&self, pos: BlockPos) -> &[Token] {
        self.crafting_queues.get(&pos).map_or(&[], Vec::as_slice)
    }

    /// `getFollowupRequestForCompletion`: a warehouse sends deliveries from its racks.
    fn followups(&mut self, w: &dyn RequestWorld, res: &Resolver, t: Token) -> Vec<Token> {
        if let ResolverKind::CraftingProduction { public: true } = res.kind {
            return self.crafter_deliveries(res, t);
        }
        if !matches!(
            res.kind,
            ResolverKind::Warehouse | ResolverKind::WarehouseConcrete
        ) {
            return Vec::new();
        }
        let r = self.requests[&t].clone();
        let target = self.requester_location(&r);
        let mut remaining = r.request.count();
        let mut out = Vec::new();
        for (k, n, at) in Self::warehouse_takeable(w, res.location, &r.request) {
            let count = remaining.min(n);
            self.requests
                .get_mut(&t)
                .expect("known")
                .deliveries
                .push((k.clone(), count));
            let d = Requestable::Delivery {
                start: at,
                target,
                item: k,
                count,
                priority: DEFAULT_DELIVERY_PRIORITY,
            };
            out.push(self.create(Requester::Resolver(res.id), d));
            remaining -= count;
            if remaining == 0 {
                break;
            }
        }
        out
    }

    /// Public crafting follow-up: deliveries from the crafter to whoever asked for the parent.
    fn crafter_deliveries(&mut self, res: &Resolver, t: Token) -> Vec<Token> {
        if let Some(q) = self.crafting_queues.get_mut(&res.location) {
            q.retain(|x| *x != t);
        }
        let done = self.requests[&t].clone();
        let Some(parent) = done.parent.and_then(|p| self.requests.get(&p)).cloned() else {
            return Vec::new();
        };
        let target = self.requester_location(&parent);
        if target == res.location {
            return Vec::new();
        }
        self.requests
            .get_mut(&parent.id)
            .expect("known")
            .deliveries
            .extend(done.deliveries.iter().cloned());
        let mut out = Vec::new();
        for (item, count) in done.deliveries {
            let d = Requestable::Delivery {
                start: res.location,
                target,
                item,
                count,
                priority: DEFAULT_DELIVERY_PRIORITY,
            };
            out.push(self.create(Requester::Resolver(res.id), d));
        }
        out
    }

    // ---- RequestHandler ----

    fn is_assigned(&self, t: Token) -> bool {
        self.resolver_for(t).is_some()
    }

    fn unassign(&mut self, rid: Token, t: Token) {
        if let Some(v) = self.assignments.get_mut(&rid) {
            v.retain(|x| *x != t);
            if v.is_empty() {
                self.assignments.remove(&rid);
            }
        }
    }

    /// `assignRequest` (priority based): resolvers of the request's types, highest priority
    /// first; within the first priority that accepts, the best suitability wins.
    pub fn assign(&mut self, w: &dyn RequestWorld, t: Token, blacklist: &[Token]) -> Option<Token> {
        if !self.requests.contains_key(&t) {
            return None;
        }
        self.set_state(t, RequestState::Assigning);
        let types = self.requests[&t].request.types();
        let mut list: Vec<Resolver> = Vec::new();
        for ty in types {
            for id in self.type_assignments.get(ty).into_iter().flatten() {
                if let Some(resolver) = self.resolver(*id)
                    && types.contains(&resolver.kind.request_type())
                    && !list.iter().any(|r| r.id == *id)
                {
                    list.push(resolver.clone());
                }
            }
        }
        let idx = |r: &Resolver| {
            types
                .iter()
                .position(|x| *x == r.kind.request_type())
                .unwrap_or(usize::MAX)
        };
        list.sort_by_key(|r| (-r.kind.priority(), idx(r)));

        let mut chosen: Option<Resolver> = None;
        let mut best_metric = i32::MAX;
        let mut result: Vec<Token> = Vec::new();
        for res in list {
            if blacklist.contains(&res.id) || self.is_being_removed(res.id) {
                continue;
            }
            if chosen
                .as_ref()
                .is_some_and(|c| c.kind.priority() != res.kind.priority())
            {
                break;
            }
            if !self.can_resolve(w, &res, t) {
                continue;
            }
            if chosen.is_none() {
                if let Some(children) = self.attempt(w, &res, t) {
                    best_metric = self.metric(&res, t);
                    chosen = Some(res);
                    result = children;
                }
            } else if self.metric(&res, t) < best_metric
                && let Some(children) = self.attempt(w, &res, t)
            {
                best_metric = self.metric(&res, t);
                chosen = Some(res);
                for old in std::mem::replace(&mut result, children) {
                    self.update_state(w, old, RequestState::Cancelled);
                }
            }
        }
        let res = chosen?;
        self.assignments.entry(res.id).or_default().push(t);
        // ResolverHandler.addRequestToResolver sets ASSIGNED before onRequestAssigned.
        self.set_state(t, RequestState::Assigned);
        self.on_assigned(w, &res, t);
        for c in &result {
            if let Some(cr) = self.requests.get_mut(c) {
                cr.parent = Some(t);
            }
            self.requests.get_mut(&t).expect("known").children.push(*c);
        }
        for c in result {
            if !self.is_assigned(c) {
                self.assign(w, c, blacklist);
            }
        }
        if self
            .requests
            .get(&t)
            .is_some_and(|r| r.state < RequestState::InProgress)
        {
            self.set_state(t, RequestState::InProgress);
            if self.requests[&t].children.is_empty() {
                self.resolve_request(w, t);
            }
        }
        Some(res.id)
    }

    /// `reassignRequest`.
    pub fn reassign(
        &mut self,
        w: &dyn RequestWorld,
        t: Token,
        blacklist: &[Token],
    ) -> Option<Token> {
        if self
            .requests
            .get(&t)?
            .children
            .iter()
            .any(|c| self.requests.contains_key(c))
        {
            return None;
        }
        if let Some(rid) = self.resolver_for(t) {
            let res = self.resolver(rid).cloned();
            if let Some(res) = &res {
                let request = self.requests[&t].clone();
                res.on_assigned_request_being_cancelled(self, &request);
            }
            self.unassign(rid, t);
            if let Some(res) = res {
                let request = self.requests[&t].clone();
                res.on_assigned_request_cancelled(self, &request);
            }
        }
        self.set_state(t, RequestState::Reported);
        self.assign(w, t, blacklist)
    }

    fn resolve_request(&mut self, w: &dyn RequestWorld, t: Token) {
        let Some(rid) = self.resolver_for(t) else {
            return;
        };
        let Some(res) = self.resolver(rid).cloned() else {
            return;
        };
        if self
            .requests
            .get(&t)
            .is_none_or(|r| r.state != RequestState::InProgress || !r.children.is_empty())
        {
            return;
        }
        self.run_resolver(w, &res, t);
    }

    /// `updateRequestState` with its follow-up handling.
    pub fn update_state(&mut self, w: &dyn RequestWorld, t: Token, s: RequestState) {
        if !self.requests.contains_key(&t) {
            return;
        }
        self.set_state(t, s);
        match s {
            RequestState::Resolved => self.on_resolved(w, t),
            RequestState::Completed => self.on_completed(w, t),
            RequestState::Overruled => self.on_overruled(w, t),
            RequestState::Failed | RequestState::Cancelled => self.on_cancelled(w, t),
            RequestState::Received => self.clean(t),
            _ => {}
        }
    }

    fn on_resolved(&mut self, w: &dyn RequestWorld, t: Token) {
        let Some(res) = self.resolver_for(t).and_then(|r| self.resolver(r).cloned()) else {
            return;
        };
        let follow = self.followups(w, &res, t);
        self.set_state(t, RequestState::FollowupInProgress);
        for f in &follow {
            self.requests.get_mut(&t).expect("known").children.push(*f);
            if let Some(fr) = self.requests.get_mut(f) {
                fr.parent = Some(t);
            }
        }
        for f in follow {
            if !self.is_assigned(f) {
                self.assign(w, f, &[]);
            }
        }
        if self.requests.get(&t).is_some_and(|r| r.children.is_empty()) {
            self.update_state(w, t, RequestState::Completed);
        }
    }

    fn on_completed(&mut self, w: &dyn RequestWorld, t: Token) {
        let r = self.requests[&t].clone();
        if let Requester::Resolver(id) = r.requester
            && let Some(resolver) = self.resolver(id).cloned()
        {
            resolver.on_requested_request_complete(self, &r);
        }
        // TODO(Port) group 5: dispatch the live building requester callback.
        self.events.push(RequestEvent::Completed {
            requester: r.requester,
            token: t,
        });
        let Some(p) = r.parent else { return };
        self.update_state(w, t, RequestState::Received);
        let Some(parent) = self.requests.get_mut(&p) else {
            return;
        };
        parent.children.retain(|c| *c != t);
        if parent.children.is_empty() {
            match parent.state {
                RequestState::InProgress => self.resolve_request(w, p),
                RequestState::FollowupInProgress => {
                    self.update_state(w, p, RequestState::Completed)
                }
                _ => {}
            }
        }
    }

    fn on_overruled(&mut self, w: &dyn RequestWorld, t: Token) {
        let Some(rid) = self.resolver_for(t) else {
            self.requests.remove(&t);
            return;
        };
        for c in self.requests[&t].children.clone() {
            self.cancel_directly(c);
        }
        let resolver = self.resolver(rid).cloned();
        if let Some(resolver) = &resolver {
            let request = self.requests[&t].clone();
            resolver.on_assigned_request_being_cancelled(self, &request);
        }
        let mut completed = self.requests[&t].clone();
        completed.state = RequestState::Completed;
        self.update_state(w, t, RequestState::Completed);
        if let Some(resolver) = resolver {
            // The callback also runs when completion consumed the request.
            let request = self.requests.get(&t).cloned().unwrap_or(completed);
            resolver.on_assigned_request_cancelled(self, &request);
        }
    }

    fn on_cancelled(&mut self, w: &dyn RequestWorld, t: Token) {
        let Some(r) = self.requests.get(&t) else {
            return;
        };
        if r.parent.is_some() {
            self.on_child_cancelled(w, t);
        } else {
            self.cancel_directly(t);
        }
    }

    /// `onChildRequestCancelled`: the parent drops all its children and looks for a new resolver.
    fn on_child_cancelled(&mut self, w: &dyn RequestWorld, t: Token) {
        let Some(p) = self.requests[&t].parent else {
            return;
        };
        let Some(parent) = self.requests.get_mut(&p) else {
            return;
        };
        parent.deliveries.clear();
        for c in parent.children.clone() {
            self.cancel_directly(c);
        }
        self.reassign(w, p, &[]);
    }

    fn cancel_directly(&mut self, t: Token) {
        let Some(r) = self.requests.get(&t) else {
            return;
        };
        for c in r.children.clone() {
            self.cancel_directly(c);
        }
        let requester = self.requests[&t].requester;
        let rid = self.resolver_for(t);
        let resolver = rid.and_then(|id| self.resolver(id).cloned());
        if let Some(resolver) = &resolver {
            let request = self.requests[&t].clone();
            resolver.on_assigned_request_being_cancelled(self, &request);
        }
        if let Some(rid) = rid {
            self.unassign(rid, t);
        }
        if let Some(p) = self.requests[&t].parent
            && let Some(parent) = self.requests.get_mut(&p)
        {
            parent.children.retain(|c| *c != t);
        }
        let r = self.requests.get_mut(&t).expect("known");
        r.parent = None;
        r.state = RequestState::Cancelled;
        let request = self.requests[&t].clone();
        if let Some(resolver) = resolver {
            resolver.on_assigned_request_cancelled(self, &request);
        }
        if let Requester::Resolver(id) = requester
            && let Some(resolver) = self.resolver(id).cloned()
        {
            resolver.on_requested_request_cancelled(self, &request);
        }
        // TODO(Port) group 5: dispatch the live building requester cancellation callback.
        self.events.push(RequestEvent::Cancelled {
            requester,
            token: t,
        });
        self.clean(t);
    }

    /// `cleanRequestData`.
    fn clean(&mut self, t: Token) {
        if let Some(rid) = self.resolver_for(t) {
            self.unassign(rid, t);
        }
        self.requests.remove(&t);
        for q in self.queues.values_mut() {
            q.retain(|x| *x != t);
        }
        self.player_requests.retain(|x| *x != t);
        for q in self.crafting_queues.values_mut() {
            q.retain(|x| *x != t);
        }
        self.retrying.remove(&t);
    }

    /// `StandardRequestManager.tick` → `StandardRetryingRequestResolver.tick`: every held request
    /// counts down; at zero it is offered to the other resolvers again, and after the third try
    /// the retrying resolver steps aside (usually for the player).
    pub fn tick(&mut self, w: &dyn RequestWorld) {
        let Some(me) = self.retrying_resolver else {
            return;
        };
        for (_, d) in self.retrying.values_mut() {
            *d -= 1;
        }
        let due: Vec<Token> = self
            .retrying
            .iter()
            .filter(|(_, (_, d))| *d == 0)
            .map(|(t, _)| *t)
            .collect();
        for t in due {
            let Some(&(tries, _)) = self.retrying.get(&t) else {
                continue;
            };
            let blacklist: &[Token] = if tries < MAX_RETRIES { &[] } else { &[me] };
            self.retry_current = Some(t);
            let result = self.reassign(w, t, blacklist);
            self.retry_current = None;
            match result {
                Some(r) if r == me => {
                    let delay = self.retrying.get(&t).map_or(RETRY_DELAY, |(_, d)| *d);
                    self.retrying.insert(t, (tries + 1, delay));
                }
                _ => {
                    self.retrying.remove(&t);
                }
            }
        }
    }

    /// `onColonyUpdate`: something changed (a courier was hired, a recipe learned); held requests
    /// matching the predicate, or whose ancestor does, look for a resolver right away.
    pub fn on_colony_update(&mut self, w: &dyn RequestWorld, pred: &dyn Fn(&Request) -> bool) {
        let Some(me) = self.retrying_resolver else {
            return;
        };
        for t in self.retrying.keys().copied().collect::<Vec<_>>() {
            let Some(r) = self.requests.get(&t).cloned() else {
                continue;
            };
            if pred(&r) {
                if self.reassign(w, t, &[me]).is_some_and(|x| x != me) {
                    self.retrying.remove(&t);
                }
                continue;
            }
            let mut cur = r.parent;
            while let Some(p) = cur {
                let Some(pr) = self.requests.get(&p).cloned() else {
                    break;
                };
                if pred(&pr) {
                    for c in pr.children.clone() {
                        self.cancel_directly(c);
                    }
                    if self.reassign(w, p, &[me]) != Some(me) {
                        self.retrying.remove(&t);
                        break;
                    }
                }
                cur = pr.parent;
            }
        }
    }

    /// `overruleRequest`: the player (or the requester itself) provided the items.
    pub fn overrule(&mut self, w: &dyn RequestWorld, t: Token, delivered: Option<(ItemKey, u32)>) {
        if let (Some(d), Some(r)) = (delivered, self.requests.get_mut(&t)) {
            r.deliveries = vec![d];
        }
        self.update_state(w, t, RequestState::Overruled);
    }

    /// `getMaxParallelDeliveries`: a courier carries one more load per 5 levels of its
    /// secondary skill.
    pub fn max_parallel_deliveries(secondary_skill: i32) -> usize {
        1 + (secondary_skill.max(0) / 5) as usize
    }

    fn courier_source(&self, warehouse: BlockPos, r: &Request) -> BlockPos {
        match r.request {
            Requestable::Delivery { start, .. } => start,
            _ => warehouse,
        }
    }

    fn courier_target(&self, r: &Request) -> BlockPos {
        match r.request {
            Requestable::Delivery { target, .. } => target,
            _ => self.requester_location(r),
        }
    }

    /// `JobDeliveryman.getCurrentTask` when the courier has nothing queued: picks the best task
    /// from the warehouse queue (priority, waiting time, distance), takes along up to
    /// `max_parallel` deliveries to the same place, and ages the tasks it passed over.
    pub fn courier_tasks(
        &mut self,
        w: &dyn RequestWorld,
        warehouse: BlockPos,
        max_parallel: usize,
    ) -> Vec<Token> {
        let list = self.queues.get(&warehouse).cloned().unwrap_or_default();
        let mut remove: Vec<Token> = Vec::new();
        let mut best: Option<Token> = None;
        let mut best_p = i32::MIN;
        for (i, t) in list.iter().enumerate() {
            let Some(r) = self.requests.get(t) else {
                remove.push(*t);
                continue;
            };
            let target = self.courier_target(r);
            let mut p = 1;
            if !w.is_loaded(target) {
                p -= 1000;
            }
            if let Requestable::Delivery { priority, .. } | Requestable::Pickup { priority } =
                r.request
            {
                p += priority;
            }
            p += (list.len() - i) as i32;
            let s = self.courier_source(warehouse, r);
            let manhattan = (0..3).map(|k| (s[k] - target[k]).abs()).sum::<i32>();
            p -= f64::from(manhattan).sqrt() as i32;
            if p > best_p {
                best_p = p;
                best = Some(*t);
            }
        }
        let mut tasks = Vec::new();
        if let Some(res) = best {
            let result_index = list.iter().position(|x| *x == res).expect("from the list");
            remove.push(res);
            let res_req = self.requests[&res].clone();
            let is_delivery = matches!(res_req.request, Requestable::Delivery { .. });
            if is_delivery {
                tasks.push(res);
            }
            let res_target = self.courier_target(&res_req);
            let mut extended = 1;
            for (index, t) in list.iter().enumerate() {
                if index == result_index {
                    continue;
                }
                let Some(r) = self.requests.get_mut(t) else {
                    continue;
                };
                if index < result_index
                    && let Requestable::Delivery { priority, .. } | Requestable::Pickup { priority } =
                        &mut r.request
                {
                    *priority = (*priority + 1).min(MAX_AGING_PRIORITY);
                }
                let r = self.requests[t].clone();
                if self.courier_target(&r) == res_target {
                    tasks.push(*t);
                    extended += 1;
                    remove.push(*t);
                }
                if extended >= max_parallel {
                    break;
                }
            }
            if !is_delivery {
                tasks.push(res);
            }
        }
        if let Some(q) = self.queues.get_mut(&warehouse) {
            q.retain(|x| !remove.contains(x));
        }
        tasks
    }

    /// Open requests made by a building.
    pub fn requests_of(&self, pos: BlockPos) -> impl Iterator<Item = &Request> {
        self.requests
            .values()
            .filter(move |r| r.requester == Requester::Building(pos))
    }

    pub fn to_json(&self) -> Value {
        serde_json::to_value(self).expect("plain data")
    }

    pub fn from_json(v: &Value) -> Option<Self> {
        let mut manager: Self = serde_json::from_value(v.clone()).ok()?;
        if let Some((&last, _)) = manager.imported_tokens.by_token.last_key_value() {
            manager.reserve_imported_tokens_through(last);
        }
        // Saves produced before the index existed must remain assignable.
        if v.get("type_assignments").is_none() {
            for resolver in &manager.resolvers {
                for ty in resolver.kind.request_type().supertypes() {
                    manager.type_assignments.entry(*ty).or_default().push(resolver.id);
                }
            }
        }
        Some(manager)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Items;
    impl ItemInfo for Items {
        fn in_tag(&self, item: &ItemKey, tag: &str) -> bool {
            tag == "minecraft:logs" && item.id.ends_with("_log")
        }
        fn is_fuel(&self, item: &ItemKey) -> bool {
            item.id == "minecraft:coal"
        }
        fn nutrition(&self, item: &ItemKey) -> Option<i32> {
            match item.id.as_str() {
                "minecraft:bread" => Some(5),
                "minecraft:beef" => Some(3),
                _ => None,
            }
        }
        fn is_cookable(&self, item: &ItemKey) -> bool {
            item.id == "minecraft:beef"
        }
        fn tool_level(&self, item: &ItemKey, class: &str) -> Option<i32> {
            (class == "axe" && item.id == "minecraft:iron_axe").then_some(2)
        }
    }

    #[derive(Default)]
    struct World {
        racks: BTreeMap<BlockPos, Vec<(ItemKey, u32, BlockPos)>>,
        warehouses: Vec<BlockPos>,
        couriers: bool,
        recipes: BTreeMap<BlockPos, Vec<CraftRecipe>>,
        workers: Vec<(BlockPos, &'static str)>,
        stations: Vec<(BlockPos, BlockPos)>,
    }
    impl RequestWorld for World {
        fn items(&self) -> &dyn ItemInfo {
            &Items
        }
        fn building_stacks(&self, pos: BlockPos) -> Vec<(ItemKey, u32)> {
            self.warehouse_stacks(pos)
                .into_iter()
                .map(|(k, n, _)| (k, n))
                .collect()
        }
        fn warehouse_stacks(&self, pos: BlockPos) -> Vec<(ItemKey, u32, BlockPos)> {
            self.racks.get(&pos).cloned().unwrap_or_default()
        }
        fn is_warehouse(&self, pos: BlockPos) -> bool {
            self.warehouses.contains(&pos)
        }
        fn has_couriers(&self, pos: BlockPos) -> bool {
            self.couriers && self.is_warehouse(pos)
        }
        fn recipes(&self, pos: BlockPos) -> Vec<CraftRecipe> {
            self.recipes.get(&pos).cloned().unwrap_or_default()
        }
        fn has_worker(&self, pos: BlockPos, job: &str) -> bool {
            self.workers.contains(&(pos, job))
        }
        fn station_serves(&self, station: BlockPos, requester: BlockPos) -> bool {
            self.stations.contains(&(station, requester))
        }
    }

    const SAWMILL: BlockPos = [60, 64, 0];

    fn planks_recipe() -> CraftRecipe {
        CraftRecipe {
            id: "minecolonies:planks".into(),
            output: ItemKey::new("minecraft:oak_planks"),
            output_count: 4,
            inputs: vec![(ItemKey::new("minecraft:oak_log"), 1)],
            tools: vec![],
            secondary_outputs: vec![],
            intermediate: None,
        }
    }

    fn planks(n: u32) -> Requestable {
        Requestable::Stack {
            item: ItemKey::new("minecraft:oak_planks"),
            match_nbt: false,
            count: n,
            min_count: n,
            building_ok: true,
            minimum: false,
        }
    }

    #[test]
    fn create_registers_request_in_created_state_with_fresh_token() {
        let mut manager = RequestManager::new([0, 0, 0]);
        let requester = Requester::Building([1, 2, 3]);
        let first = manager.create(requester, planks(4));
        let second = manager.create(requester, planks(4));
        assert_ne!(first, second);
        let request = manager.get(first).unwrap();
        assert_eq!(request.id, first);
        assert_eq!(request.requester, requester);
        assert_eq!(request.request, planks(4));
        assert_eq!(request.state, RequestState::Created);
        assert!(request.parent.is_none());
        assert!(request.children.is_empty());
        assert!(request.deliveries.is_empty());
        assert!(!manager.is_assigned(first));
    }

    #[test]
    fn resolver_removal_refuses_active_assignments_and_keeps_other_resolvers() {
        let mut manager = RequestManager::new([0, 0, 0]);
        let first = manager.add_resolver(ResolverKind::Building, [1, 0, 0]);
        let second = manager.add_resolver(ResolverKind::Station, [1, 0, 0]);
        let request = manager.create(Requester::Building([1, 0, 0]), planks(1));
        manager.assignments.insert(first, vec![request]);
        assert_eq!(manager.get_resolver_requests(first), vec![request]);
        assert!(manager.remove_resolver(first).is_err());
        assert_eq!(manager.get_provider_resolvers([1, 0, 0]), vec![first, second]);
        manager.assignments.remove(&first);
        manager.remove_resolvers(&[first, second]).unwrap();
        assert!(manager.get_provider_resolvers([1, 0, 0]).is_empty());
        assert!(manager.remove_resolver(first).is_err());
        assert!(manager.player_resolver().is_some());
        assert!(manager.retrying_resolver().is_some());
    }

    #[test]
    fn resolver_type_index_tracks_supertypes_removal_and_legacy_saves() {
        let mut manager = RequestManager::new([0, 0, 0]);
        let delivery = manager.add_resolver(ResolverKind::Delivery, [1, 0, 0]);
        assert!(manager.type_assignments[&ReqType::Delivery].contains(&delivery));
        assert!(manager.type_assignments[&ReqType::Deliveryman].contains(&delivery));
        assert!(manager.type_assignments[&ReqType::Requestable].contains(&delivery));
        assert!(!manager.type_assignments.get(&ReqType::Deliverable).is_some_and(|v| v.contains(&delivery)));
        let mut old = manager.to_json();
        old.as_object_mut().unwrap().remove("type_assignments");
        let mut loaded = RequestManager::from_json(&old).unwrap();
        assert!(loaded.type_assignments[&ReqType::Delivery].contains(&delivery));
        loaded.remove_resolver(delivery).unwrap();
        assert!(!loaded.type_assignments.values().any(|ids| ids.contains(&delivery)));
    }

    #[test]
    fn removing_requester_cancels_only_its_requests() {
        let world = World::default();
        let mut manager = RequestManager::new([0, 0, 0]);
        let a = Requester::Building([1, 0, 0]);
        let b = Requester::Building([2, 0, 0]);
        let first = manager.create(a, planks(1));
        let second = manager.create(b, planks(2));
        assert_eq!(manager.requests_by_requester(&a).len(), 1);
        manager.remove_requester(&world, a);
        assert!(manager.get(first).is_none());
        assert!(manager.get(second).is_some());
        assert!(manager.requests_by_requester(&a).is_empty());
    }

    #[test]
    fn removal_blacklist_is_transient_and_prevents_assignment() {
        let world = World::default();
        let mut manager = RequestManager::new([0, 0, 0]);
        let player = manager.player_resolver().unwrap();
        let retry = manager.retrying_resolver().unwrap();
        manager.removing_resolvers.push(retry);
        let request = manager.create(Requester::Building([1, 0, 0]), planks(1));
        assert!(manager.is_being_removed(retry));
        assert_eq!(manager.assign(&world, request, &[]), Some(player));
        let restored = RequestManager::from_json(&manager.to_json()).unwrap();
        assert!(!restored.is_being_removed(retry));
    }

    fn deliver_all(m: &mut RequestManager, w: &World) {
        loop {
            let tasks = m.courier_tasks(w, WH, 3);
            if tasks.is_empty() {
                break;
            }
            for t in tasks {
                m.update_state(w, t, RequestState::Resolved);
            }
        }
    }

    #[test]
    fn private_crafting() {
        let (mut m, mut w) = colony();
        let home = [90, 64, 0];
        m.add_building(
            home,
            &ProviderSpec {
                workers: vec![("minecolonies:blacksmith".into(), true)],
                ..ProviderSpec::default()
            },
        );
        w.workers.push((home, "minecolonies:blacksmith"));
        w.recipes.insert(home, vec![planks_recipe()]);
        let t = m.create_and_assign(&w, Requester::Building(home), planks(8));
        // Crafting request → two runs → two logs from the warehouse.
        let craft = m.get(t).unwrap().children[0];
        let Requestable::Crafting { count, public, .. } = &m.get(craft).unwrap().request else {
            panic!()
        };
        assert_eq!((*count, *public), (2, false));
        let logs = m.get(craft).unwrap().children[0];
        assert!(
            matches!(&m.get(logs).unwrap().request, Requestable::Stack { count: 2, item, .. } if item.id == "minecraft:oak_log")
        );
        deliver_all(&mut m, &w);
        // With the logs in, the building crafts and the request is done.
        assert!(m.events.contains(&RequestEvent::Craft {
            building: home,
            recipe: "minecolonies:planks".into(),
            times: 2
        }));
        assert_eq!(m.get(t).unwrap().state, RequestState::Completed);
    }

    #[test]
    fn public_crafting() {
        let (mut m, mut w) = colony();
        m.add_building(
            SAWMILL,
            &ProviderSpec {
                workers: vec![("minecolonies:sawmill".into(), true)],
                crafting_jobs: vec!["minecolonies:sawmill".into()],
                ..ProviderSpec::default()
            },
        );
        w.workers.push((SAWMILL, "minecolonies:sawmill"));
        w.recipes.insert(SAWMILL, vec![planks_recipe()]);
        let t = m.create_and_assign(&w, Requester::Building(SMITH), planks(8));
        let craft = m.get(t).unwrap().children[0];
        assert!(matches!(
            m.get(craft).unwrap().request,
            Requestable::Crafting { public: true, .. }
        ));
        assert_eq!(m.crafting_tasks(SAWMILL), &[craft]);
        deliver_all(&mut m, &w);
        // Logs delivered to the sawmill; the crafter works and reports.
        assert_eq!(m.get(craft).unwrap().state, RequestState::InProgress);
        m.crafted(&w, craft, vec![(ItemKey::new("minecraft:oak_planks"), 8)]);
        assert!(m.crafting_tasks(SAWMILL).is_empty());
        let r = m.get(t).unwrap();
        assert_eq!(
            r.deliveries,
            vec![(ItemKey::new("minecraft:oak_planks"), 8)]
        );
        // The planks travel from the sawmill to the smith.
        let tasks = m.courier_tasks(&w, WH, 1);
        let Requestable::Delivery { start, target, .. } = &m.get(tasks[0]).unwrap().request else {
            panic!()
        };
        assert_eq!((*start, *target), (SAWMILL, SMITH));
        for task in tasks {
            m.update_state(&w, task, RequestState::Resolved);
        }
        assert_eq!(m.get(t).unwrap().state, RequestState::Completed);
    }

    #[test]
    fn crafting_cycle_is_refused() {
        let (mut m, mut w) = colony();
        // Planks from logs and logs from planks: asking for planks must not loop.
        let mut back = planks_recipe();
        back.id = "x:logs".into();
        back.output = ItemKey::new("minecraft:birch_log");
        back.output_count = 1;
        back.inputs = vec![(ItemKey::new("minecraft:oak_planks"), 8)];
        m.add_building(
            SAWMILL,
            &ProviderSpec {
                workers: vec![("minecolonies:sawmill".into(), true)],
                crafting_jobs: vec!["minecolonies:sawmill".into()],
                ..ProviderSpec::default()
            },
        );
        w.workers.push((SAWMILL, "minecolonies:sawmill"));
        let mut p = planks_recipe();
        p.inputs = vec![(ItemKey::new("minecraft:birch_log"), 1)];
        w.recipes.insert(SAWMILL, vec![p, back]);
        let t = m.create_and_assign(&w, Requester::Building(SMITH), planks(8));
        // planks → crafting → birch logs → (crafting would ask for planks again) → retry.
        let mut depth = 0;
        let mut cur = t;
        while let Some(c) = m.get(cur).unwrap().children.first().copied() {
            cur = c;
            depth += 1;
            assert!(depth < 10, "no crafting loop");
        }
        assert!(m.retrying.contains_key(&cur));
    }

    #[test]
    fn station_serves_its_miner() {
        let (mut m, mut w) = colony();
        let (mine, quarry) = ([0, 40, 50], [0, 64, 50]);
        m.add_building(
            mine,
            &ProviderSpec {
                workers: vec![("minecolonies:quarrier".into(), true)],
                ..ProviderSpec::default()
            },
        );
        m.add_building(
            quarry,
            &ProviderSpec {
                station: true,
                ..ProviderSpec::default()
            },
        );
        w.stations.push((quarry, mine));
        w.racks.insert(
            quarry,
            vec![(ItemKey::new("minecraft:stone"), 30, [1, 64, 50])],
        );
        let t = m.create_and_assign(&w, Requester::Building(mine), stone(12));
        let r = m.get(t).unwrap();
        assert_eq!(r.state, RequestState::Completed);
        assert_eq!(r.deliveries, vec![(ItemKey::new("minecraft:stone"), 30)]);
    }

    #[test]
    fn provider_specs_from_registry() {
        let reg = crate::buildings::BuildingRegistry::minecolonies();
        let saw = ProviderSpec::for_type(reg, "minecolonies:sawmill");
        assert!(
            saw.crafting_jobs
                .iter()
                .any(|j| j == "minecolonies:sawmill")
        );
        assert!(!saw.station && !saw.warehouse);
        assert!(ProviderSpec::for_type(reg, "minecolonies:simplequarry").station);
        assert!(ProviderSpec::for_type(reg, "minecolonies:warehouse").warehouse);
    }

    #[test]
    fn courier_ages_skipped_tasks() {
        let (mut m, w) = colony();
        let far = [400, 64, 0];
        let a = m.create(
            Requester::Resolver(1),
            Requestable::Delivery {
                start: WH,
                target: far,
                item: ItemKey::new("minecraft:stone"),
                count: 1,
                priority: 13,
            },
        );
        let b = m.create(
            Requester::Resolver(1),
            Requestable::Delivery {
                start: WH,
                target: SMITH,
                item: ItemKey::new("minecraft:stone"),
                count: 1,
                priority: 13,
            },
        );
        m.queues.insert(WH, vec![a, b]);
        // The near one wins despite waiting less: distance counts against the far one.
        assert_eq!(m.courier_tasks(&w, WH, 1), vec![b]);
        assert!(matches!(
            m.get(a).unwrap().request,
            Requestable::Delivery { priority: 14, .. }
        ));
        assert_eq!(m.queues[&WH], vec![a]);
        assert_eq!(RequestManager::max_parallel_deliveries(12), 3);
    }

    const WH: BlockPos = [0, 64, 0];
    const SMITH: BlockPos = [30, 64, 0];

    fn stone(n: u32) -> Requestable {
        Requestable::Stack {
            item: ItemKey::new("minecraft:stone"),
            match_nbt: false,
            count: n,
            min_count: n,
            building_ok: true,
            minimum: false,
        }
    }

    fn colony() -> (RequestManager, World) {
        let mut m = RequestManager::new([0, 64, 0]);
        m.add_provider(WH, &RequestManager::resolver_kinds(true, true));
        m.add_provider(SMITH, &RequestManager::resolver_kinds(true, false));
        let mut w = World {
            warehouses: vec![WH],
            couriers: true,
            ..World::default()
        };
        w.racks.insert(
            WH,
            vec![
                (ItemKey::new("minecraft:stone"), 10, [1, 64, 0]),
                (ItemKey::new("minecraft:stone"), 5, [2, 64, 0]),
                (ItemKey::new("minecraft:oak_log"), 20, [3, 64, 0]),
            ],
        );
        (m, w)
    }

    #[test]
    fn warehouse_delivers_with_couriers() {
        let (mut m, w) = colony();
        let t = m.create_and_assign(&w, Requester::Building(SMITH), stone(12));
        let r = m.get(t).unwrap();
        assert_eq!(r.state, RequestState::FollowupInProgress);
        assert_eq!(
            r.deliveries,
            vec![
                (ItemKey::new("minecraft:stone"), 10),
                (ItemKey::new("minecraft:stone"), 2)
            ]
        );
        assert_eq!(r.children.len(), 2);
        let queue = m.queues[&WH].clone();
        assert_eq!(queue, r.children);
        let Requestable::Delivery {
            start,
            target,
            count,
            ..
        } = &m.get(queue[0]).unwrap().request
        else {
            panic!()
        };
        assert_eq!((*start, *target, *count), ([1, 64, 0], SMITH, 10));

        // The courier takes both loads at once: they go to the same place.
        let tasks = m.courier_tasks(&w, WH, 1);
        assert_eq!(tasks, queue);
        for task in tasks {
            m.update_state(&w, task, RequestState::Resolved);
        }
        assert_eq!(m.get(t).unwrap().state, RequestState::Completed);
        assert!(m.events.contains(&RequestEvent::Completed {
            requester: Requester::Building(SMITH),
            token: t
        }));
        // The building takes the items: the request leaves the system.
        m.update_state(&w, t, RequestState::Received);
        assert!(m.requests.is_empty() && m.assignments.is_empty());
    }

    #[test]
    fn assignment_selects_matching_highest_priority_and_links_followups() {
        let (mut manager, world) = colony();
        let request = manager.create(Requester::Building(SMITH), stone(12));
        let chosen = manager.assign(&world, request, &[]).unwrap();
        let resolver = manager.resolver(chosen).unwrap();
        assert_eq!(resolver.kind, ResolverKind::WarehouseConcrete);
        assert_eq!(resolver.location, WH);
        let parent = manager.get(request).unwrap();
        assert_eq!(parent.state, RequestState::FollowupInProgress);
        assert_eq!(parent.children.len(), 2);
        for child in &parent.children {
            let child_request = manager.get(*child).unwrap();
            assert_eq!(child_request.parent, Some(request));
            assert_eq!(child_request.state, RequestState::InProgress);
            let child_resolver = manager.resolver(manager.resolver_for(*child).unwrap()).unwrap();
            assert_eq!(child_resolver.kind, ResolverKind::Delivery);
        }
    }

    #[test]
    fn completed_child_is_removed_and_parent_resumes_when_last_child_finishes() {
        let world = World::default();
        let mut manager = RequestManager::new([0, 0, 0]);
        let player = manager.player_resolver().unwrap();
        let parent = manager.create(Requester::Building([1, 0, 0]), stone(1));
        let child = manager.create(Requester::Resolver(player), stone(1));
        manager.requests.get_mut(&parent).unwrap().children.push(child);
        manager.requests.get_mut(&parent).unwrap().state = RequestState::InProgress;
        manager.requests.get_mut(&child).unwrap().parent = Some(parent);
        manager.assignments.insert(player, vec![parent, child]);
        manager.update_state(&world, child, RequestState::Resolved);
        assert!(manager.get(child).is_none());
        let root = manager.get(parent).unwrap();
        assert!(root.children.is_empty());
        assert_eq!(root.state, RequestState::InProgress);
        assert!(manager.player_requests.contains(&parent));
        assert!(manager.events.contains(&RequestEvent::Completed {
            requester: Requester::Resolver(player), token: child,
        }));
    }

    #[test]
    fn cancelling_root_removes_descendants_and_notifies_both_requesters() {
        let world = World::default();
        let mut manager = RequestManager::new([0, 0, 0]);
        let player = manager.player_resolver().unwrap();
        let requester = Requester::Building([1, 0, 0]);
        let parent = manager.create(requester, stone(1));
        let child = manager.create(Requester::Resolver(player), stone(1));
        manager.requests.get_mut(&parent).unwrap().children.push(child);
        manager.requests.get_mut(&child).unwrap().parent = Some(parent);
        manager.assignments.insert(player, vec![parent, child]);
        manager.player_requests.extend([parent, child]);
        manager.update_state(&world, parent, RequestState::Cancelled);
        assert!(manager.get(parent).is_none());
        assert!(manager.get(child).is_none());
        assert!(manager.get_resolver_requests(player).is_empty());
        assert!(manager.player_requests.is_empty());
        assert!(manager.events.contains(&RequestEvent::Cancelled { requester, token: parent }));
        assert!(manager.events.contains(&RequestEvent::Cancelled {
            requester: Requester::Resolver(player), token: child,
        }));
    }

    #[test]
    fn resolver_cancellation_hooks_clear_player_retry_and_delivery_tasks() {
        let world = World::default();
        let mut manager = RequestManager::new([0, 0, 0]);
        let player = manager.player_resolver().unwrap();
        let retry = manager.retrying_resolver().unwrap();
        let delivery = manager.add_resolver(ResolverKind::Delivery, WH);
        let requester = Requester::Building(SMITH);
        let a = manager.create(requester, stone(1));
        let b = manager.create(requester, stone(2));
        let c = manager.create(requester, stone(3));
        manager.assignments.insert(player, vec![a]);
        manager.assignments.insert(retry, vec![b]);
        manager.assignments.insert(delivery, vec![c]);
        manager.player_requests.push(a);
        manager.retrying.insert(b, (1, RETRY_DELAY));
        manager.queues.insert(WH, vec![c]);
        for token in [a, b, c] {
            manager.update_state(&world, token, RequestState::Cancelled);
            assert!(manager.get(token).is_none());
        }
        assert!(manager.player_requests.is_empty());
        assert!(manager.retrying.is_empty());
        assert!(manager.queues[&WH].is_empty());
        assert!(manager.assignments.is_empty());
    }

    #[test]
    fn tags_and_leftovers() {
        let (mut m, w) = colony();
        let logs = Requestable::Tag {
            tag: "minecraft:logs".into(),
            count: 16,
            min_count: 1,
        };
        let t = m.create_and_assign(&w, Requester::Building(SMITH), logs);
        assert_eq!(
            m.get(t).unwrap().deliveries,
            vec![(ItemKey::new("minecraft:oak_log"), 16)]
        );
        let list = Requestable::StackList {
            items: vec![ItemKey::new("minecraft:stone")],
            description: "stone".into(),
            count: 15,
            min_count: 1,
            leftover: 4,
        };
        let t = m.create_and_assign(&w, Requester::Building(SMITH), list);
        // Four stay in the warehouse and the other 11 go: enough, since one is the minimum.
        let r = m.get(t).unwrap();
        assert_eq!(
            r.deliveries,
            vec![
                (ItemKey::new("minecraft:stone"), 6),
                (ItemKey::new("minecraft:stone"), 5)
            ]
        );
    }

    #[test]
    fn player_takes_what_nobody_has() {
        let (mut m, w) = colony();
        let t = m.create_and_assign(&w, Requester::Building(SMITH), stone(40));
        // First the retrying resolver holds it and tries three times, a minute apart.
        assert_eq!(m.retrying.get(&t), Some(&(1, RETRY_DELAY)));
        for _ in 0..2 * RETRY_DELAY {
            m.tick(&w);
        }
        assert_eq!(m.retrying.get(&t).map(|x| x.0), Some(3));
        assert!(m.player_requests.is_empty());
        for _ in 0..RETRY_DELAY {
            m.tick(&w);
        }
        assert!(m.retrying.is_empty());
        assert_eq!(m.player_requests, vec![t]);
        assert_eq!(m.get(t).unwrap().state, RequestState::InProgress);
        m.overrule(&w, t, Some((ItemKey::new("minecraft:stone"), 40)));
        assert_eq!(m.get(t).unwrap().state, RequestState::Completed);
        assert!(m.player_requests.is_empty());

        // Food: the warehouse has none, so it waits for a retry.
        let f = m.create_and_assign(
            &w,
            Requester::Building(SMITH),
            Requestable::Food {
                count: 4,
                exclude: vec![],
                min_nutrition: 4,
            },
        );
        assert!(m.retrying.contains_key(&f));
        // A courier was hired somewhere: held requests matching the change look again at once.
        let mut w2 = World {
            warehouses: vec![WH],
            couriers: true,
            ..World::default()
        };
        w2.racks
            .insert(WH, vec![(ItemKey::new("minecraft:bread"), 10, [1, 64, 0])]);
        m.on_colony_update(&w2, &|r| matches!(r.request, Requestable::Food { .. }));
        assert!(!m.retrying.contains_key(&f));
        assert_eq!(m.get(f).unwrap().state, RequestState::FollowupInProgress);
    }

    #[test]
    fn own_racks_first() {
        let (mut m, mut w) = colony();
        w.racks.insert(
            SMITH,
            vec![(ItemKey::new("minecraft:stone"), 64, [31, 64, 0])],
        );
        let t = m.create_and_assign(&w, Requester::Building(SMITH), stone(12));
        let r = m.get(t).unwrap();
        assert_eq!(r.state, RequestState::Completed);
        assert_eq!(r.deliveries, vec![(ItemKey::new("minecraft:stone"), 64)]);
        assert!(m.queues.get(&WH).is_none_or(Vec::is_empty));
    }

    #[test]
    fn failed_delivery_and_no_couriers() {
        let (mut m, mut w) = colony();
        let t = m.create_and_assign(&w, Requester::Building(SMITH), stone(12));
        let first = m.courier_tasks(&w, WH, 1)[0];
        // The courier fails: the request starts over with its children cancelled.
        m.update_state(&w, first, RequestState::Failed);
        let r = m.get(t).unwrap();
        assert_eq!(r.state, RequestState::FollowupInProgress);
        assert_eq!(r.children.len(), 2);
        assert!(!r.children.contains(&first));

        // Without couriers the deliveries go to the player.
        w.couriers = false;
        let t2 = m.create_and_assign(&w, Requester::Building(SMITH), stone(3));
        let kids = m.get(t2).unwrap().children.clone();
        assert!(kids.iter().all(|k| m.player_requests.contains(k)));
    }

    #[test]
    fn warehouse_removed_and_saved() {
        let (mut m, mut w) = colony();
        let t = m.create_and_assign(&w, Requester::Building(SMITH), stone(12));
        let saved = m.to_json();
        assert_eq!(RequestManager::from_json(&saved).as_ref(), Some(&m));

        w.warehouses.clear();
        w.racks.remove(&WH);
        m.remove_provider(&w, WH).unwrap();
        assert!(m.queues.is_empty());
        assert!(m.retrying.contains_key(&t));
        // The building's own requests go when it does.
        m.remove_provider(&w, SMITH).unwrap();
        assert!(m.requests.is_empty());
        assert!(
            m.events
                .iter()
                .any(|e| matches!(e, RequestEvent::Cancelled { token, .. } if *token == t))
        );
    }

    #[test]
    fn removing_provider_reassigns_active_request_to_retrying_resolver() {
        let (mut m, mut w) = colony();
        let t = m.create_and_assign(&w, Requester::Building(SMITH), stone(12));
        let removed = m.get_provider_resolvers(WH);
        assert!(removed.contains(&m.resolver_for(t).unwrap()));
        w.warehouses.clear();
        w.racks.remove(&WH);
        m.remove_provider(&w, WH).unwrap();
        assert_eq!(m.resolver_for(t), m.retrying_resolver());
        assert!(m.retrying.contains_key(&t));
        assert!(removed.iter().all(|id| m.resolver(*id).is_none()));
    }

    #[test]
    fn generated_tokens_do_not_overlap_reserved_imported_tokens() {
        let mut manager = RequestManager::default();
        manager.reserve_imported_tokens_through(100);
        manager.reserve_imported_tokens_through(2);
        assert_eq!(manager.add_resolver(ResolverKind::Retrying, [0, 0, 0]), 101);
    }

    #[test]
    fn imported_resolver_is_indexed_and_opaque_requests_do_not_resolve() {
        let (mut manager, world) = colony();
        let resolver = Resolver { id: 500, kind: ResolverKind::Building, location: SMITH, job: None };
        manager.import_resolver(resolver.clone()).unwrap();
        assert!(manager.type_assignments[&ReqType::Deliverable].contains(&500));
        assert!(manager.import_resolver(resolver).is_err());
        let request = manager.create(Requester::Building(SMITH), Requestable::Opaque);
        assert!(request > 500);
        assert_eq!(manager.assign(&world, request, &[]), None);
    }

    #[test]
    fn imported_uuid_tokens_preserve_high_bits_and_reserve_generated_ids() {
        let mut imported = ImportedTokens::default();
        let a = 0x1234_5678_9abc_def0_0000_0000_0000_0001;
        let b = 0xfedc_ba98_7654_3210_0000_0000_0000_0001;
        let first = imported.intern(a).unwrap();
        let second = imported.intern(b).unwrap();
        assert_ne!(first, second);
        assert_eq!(imported.intern(a), Some(first));
        assert_eq!(imported.uuid(first), Some(a));
        assert_eq!(imported.uuid(second), Some(b));
        let mut manager = RequestManager::default();
        imported.reserve_in(&mut manager);
        let generated = manager.add_resolver(ResolverKind::Retrying, [0, 0, 0]);
        assert!(generated > second);
        assert!(imported.associate(generated, 3));
        assert!(!imported.associate(generated, 4));
        assert!(!imported.associate(generated + 1, a));
        assert_eq!(imported.uuid(generated), Some(3));
    }

    #[test]
    fn request_manager_keeps_imported_uuid_mapping_when_cloned() {
        let mut manager = RequestManager::default();
        let uuid = (1_u128 << 100) | 9;
        let token = manager.imported_tokens.intern(uuid).unwrap();
        let copy = manager.clone();
        assert_eq!(copy.imported_tokens.uuid(token), Some(uuid));
    }

    #[test]
    fn matching() {
        let i = Items;
        let tool = Requestable::Tool {
            class: "axe".into(),
            min_level: 1,
            max_level: 3,
        };
        assert!(tool.matches(&ItemKey::new("minecraft:iron_axe"), &i));
        let food = Requestable::Food {
            count: 1,
            exclude: vec![ItemKey::new("minecraft:bread")],
            min_nutrition: 4,
        };
        assert!(!food.matches(&ItemKey::new("minecraft:bread"), &i));
        assert!(
            food.matches(&ItemKey::new("minecraft:beef"), &i),
            "cookable counts"
        );
        assert!(Requestable::Burnable { count: 1 }.matches(&ItemKey::new("minecraft:coal"), &i));
        assert_eq!(stone(5).with_count(2).count(), 2);
    }
}
