//! Work orders (`colony/workorders`): what builders build, upgrade, repair and take down.
//!
//! `AbstractWorkOrder` and its four kinds (`WorkOrderBuilding`, `WorkOrderDecoration`,
//! `WorkOrderPlantationField`, `WorkOrderMiner`), the colony's `WorkManager` (adding, removing,
//! assigning to builders every colony tick) and the building side (`AbstractBuilding.requestUpgrade`,
//! `requestRepair`, `requestRemoval`, `requestWorkOrder`; `AbstractBuildingStructureBuilder`'s
//! current work order).

use crate::buildings::{BlockPos, Building, BuildingManager, BuildingRegistry};
use serde_json::{Value, json};

const ZERO: BlockPos = [0, 0, 0];
/// `BuildingBuilder.MAX_BUILDING_LEVEL` (`AbstractBuildingStructureBuilder`).
pub const BUILDER_MAX_LEVEL: i32 = 5;
/// `WorkOrderBuilding.MAX_DISTANCE_SQ`: a builder only takes building orders within 100 blocks.
pub const MAX_DISTANCE_SQ: f64 = 100.0 * 100.0;

const BUILDER: &str = "minecolonies:builder";
const MINER: &str = "minecolonies:miner";
const BARRACKS_TOWER: &str = "minecolonies:barrackstower";

/// `WorkOrderType`, saved as its ordinal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkOrderType {
    Build,
    Upgrade,
    Repair,
    Remove,
}

impl WorkOrderType {
    pub const ALL: [Self; 4] = [Self::Build, Self::Upgrade, Self::Repair, Self::Remove];

    /// The message shown when the builder finishes.
    pub fn completion_message(self) -> &'static str {
        match self {
            Self::Build | Self::Upgrade => "com.minecolonies.coremod.entity.builder.buildcomplete",
            Self::Repair => "com.minecolonies.coremod.entity.builder.repairingcomplete",
            Self::Remove => "com.minecolonies.coremod.entity.builder.deconstructioncomplete",
        }
    }

    /// The level a building order aims at (`WorkOrderBuilding.create`, `WorkOrderDecoration.create`).
    fn target_level(self, current: i32) -> i32 {
        match self {
            Self::Build => 1,
            Self::Upgrade => current + 1,
            Self::Repair => current,
            Self::Remove => 0,
        }
    }
}

/// `BuildingProgressStage`, saved as its ordinal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProgressStage {
    Clear,
    BuildFrame,
    BuildSolid,
    ClearWater,
    ClearNonSolids,
    Decorate,
    Spawn,
    Remove,
    RemoveWater,
    WeakSolid,
}

impl ProgressStage {
    pub const ALL: [Self; 10] = [
        Self::Clear,
        Self::BuildFrame,
        Self::BuildSolid,
        Self::ClearWater,
        Self::ClearNonSolids,
        Self::Decorate,
        Self::Spawn,
        Self::Remove,
        Self::RemoveWater,
        Self::WeakSolid,
    ];
}

/// What the order is about; the Java subclass.
#[derive(Debug, Clone, PartialEq)]
pub enum WorkOrderKind {
    /// A colony building (hut); names are kept for the order list.
    Building {
        custom_name: String,
        custom_parent_name: String,
        parent_translation_key: String,
    },
    Decoration,
    PlantationField,
    /// A mine shaft or node, built by the miner of `miner_building` itself.
    Miner {
        miner_building: BlockPos,
    },
}

impl WorkOrderKind {
    /// The `type` key in saves (`AbstractWorkOrder.addMapping`).
    pub fn mapping_name(&self) -> &'static str {
        match self {
            Self::Building { .. } => "building",
            Self::Decoration => "decoration",
            Self::PlantationField => "plantation_field",
            Self::Miner { .. } => "miner",
        }
    }
}

/// One work order (`AbstractWorkOrder`).
#[derive(Debug, Clone, PartialEq)]
pub struct WorkOrder {
    pub id: i32,
    pub priority: i32,
    /// The builder's hut, or `[0, 0, 0]` when nobody took it.
    pub claimed_by: BlockPos,
    pub pack: String,
    pub path: String,
    pub translation_key: String,
    pub order_type: WorkOrderType,
    pub location: BlockPos,
    pub rotation: i32,
    pub mirrored: bool,
    pub current_level: i32,
    pub target_level: i32,
    /// Total of all resources at the start (progress bar in the builder's window).
    pub amount_of_resources: i32,
    pub iterator_type: String,
    pub cleared: bool,
    pub requested: bool,
    pub stage: Option<ProgressStage>,
    /// Corners of the blueprint in the world, once known.
    pub bbox: Option<(BlockPos, BlockPos)>,
    pub kind: WorkOrderKind,
    /// `changed`: needs to be sent to the clients.
    pub changed: bool,
}

fn dist_sq(a: BlockPos, b: BlockPos) -> f64 {
    let d = |i: usize| f64::from(a[i]) - f64::from(b[i]);
    d(0) * d(0) + d(1) * d(1) + d(2) * d(2)
}

/// `BuildingEntry.getTranslationKey`.
pub fn building_translation_key(type_id: &str) -> String {
    let (ns, path) = type_id.split_once(':').unwrap_or(("minecraft", type_id));
    format!("com.{ns}.building.{path}")
}

impl WorkOrder {
    /// Load an order's blueprint. A miner retries the same path in Java's
    /// storage style and remembers that pack only when the retry succeeds.
    /// Caching and asynchronous scheduling belong to the runtime loader.
    pub fn load_blueprint_with<T, E>(
        &mut self,
        mut load: impl FnMut(&str, &str) -> Result<T, E>,
    ) -> Result<T, E> {
        match load(&self.pack, &self.path) {
            Ok(blueprint) => Ok(blueprint),
            Err(error) if !matches!(self.kind, WorkOrderKind::Miner { .. }) => Err(error),
            Err(_) => {
                let blueprint = load("Minecolonies Original", &self.path)?;
                self.pack = "Minecolonies Original".to_owned();
                Ok(blueprint)
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn base(
        kind: WorkOrderKind,
        pack: &str,
        path: &str,
        translation_key: &str,
        order_type: WorkOrderType,
        location: BlockPos,
        rotation: i32,
        mirrored: bool,
        current_level: i32,
        target_level: i32,
    ) -> Self {
        Self {
            id: 0,
            priority: 0,
            claimed_by: ZERO,
            pack: pack.to_owned(),
            path: path.to_owned(),
            translation_key: translation_key.to_owned(),
            order_type,
            location,
            rotation,
            mirrored,
            current_level,
            target_level,
            amount_of_resources: 0,
            iterator_type: String::new(),
            cleared: false,
            requested: false,
            stage: None,
            bbox: None,
            kind,
            changed: false,
        }
    }

    /// `WorkOrderBuilding.create`. The blueprint is the one of the target level (the current one
    /// when taking down); Java swaps only the last character before `.blueprint`.
    pub fn for_building(ty: WorkOrderType, b: &Building, buildings: &BuildingManager) -> Self {
        let target = ty.target_level(b.level);
        let schem_level = if ty == WorkOrderType::Remove {
            b.level
        } else {
            target
        };
        let stem = b.path.replace(".blueprint", "");
        let mut chars = stem.chars();
        chars.next_back();
        let path = format!("{}{schem_level}.blueprint", chars.as_str());
        let (mut custom_parent_name, mut parent_translation_key) = (String::new(), String::new());
        if b.parent != ZERO
            && let Some(p) = buildings.get(b.parent)
        {
            custom_parent_name = p.custom_name.clone();
            parent_translation_key = building_translation_key(&p.type_id);
        }
        Self::base(
            WorkOrderKind::Building {
                custom_name: b.custom_name.clone(),
                custom_parent_name,
                parent_translation_key,
            },
            &b.pack,
            &path,
            &building_translation_key(&b.type_id),
            ty,
            b.pos,
            b.rotation,
            b.mirrored,
            b.level,
            target,
        )
    }

    /// `WorkOrderDecoration.create`.
    #[allow(clippy::too_many_arguments)]
    pub fn decoration(
        ty: WorkOrderType,
        pack: &str,
        path: &str,
        translation_key: &str,
        location: BlockPos,
        rotation: i32,
        mirrored: bool,
        current_level: i32,
    ) -> Self {
        Self::base(
            WorkOrderKind::Decoration,
            pack,
            path,
            translation_key,
            ty,
            location,
            rotation,
            mirrored,
            current_level,
            ty.target_level(current_level),
        )
    }

    /// `WorkOrderPlantationField.create`: the target is 1, or 0 when taking it down.
    #[allow(clippy::too_many_arguments)]
    pub fn plantation_field(
        ty: WorkOrderType,
        pack: &str,
        path: &str,
        translation_key: &str,
        location: BlockPos,
        rotation: i32,
        mirrored: bool,
        current_level: i32,
    ) -> Self {
        let target = if ty == WorkOrderType::Remove { 0 } else { 1 };
        Self::base(
            WorkOrderKind::PlantationField,
            pack,
            path,
            translation_key,
            ty,
            location,
            rotation,
            mirrored,
            current_level,
            target,
        )
    }

    /// `new WorkOrderMiner(...)`: always a build from level 0 to 1.
    pub fn miner(
        pack: &str,
        path: &str,
        name: &str,
        rotation: i32,
        location: BlockPos,
        mirrored: bool,
        miner_building: BlockPos,
    ) -> Self {
        Self::base(
            WorkOrderKind::Miner { miner_building },
            pack,
            path,
            name,
            WorkOrderType::Build,
            location,
            rotation,
            mirrored,
            0,
            1,
        )
    }

    pub fn is_claimed(&self) -> bool {
        self.claimed_by != ZERO
    }

    /// Refresh the building and parent names as in `WorkOrderBuilding.setCustomName`.
    pub fn set_custom_name(&mut self, building: &Building, buildings: &BuildingManager) {
        let WorkOrderKind::Building {
            custom_name,
            custom_parent_name,
            parent_translation_key,
        } = &mut self.kind
        else {
            return;
        };
        *custom_name = building.custom_name.clone();
        custom_parent_name.clear();
        parent_translation_key.clear();
        if building.parent != ZERO
            && let Some(parent) = buildings.get(building.parent)
        {
            *custom_parent_name = parent.custom_name.clone();
            *parent_translation_key = building_translation_key(&parent.type_id);
        }
    }

    pub fn set_claimed_by(&mut self, pos: Option<BlockPos>) {
        self.changed = true;
        self.claimed_by = pos.unwrap_or(ZERO);
    }

    pub fn set_priority(&mut self, priority: i32) {
        if self.priority != priority {
            self.priority = priority;
            self.changed = true;
        }
    }

    pub fn set_stage(&mut self, stage: Option<ProgressStage>) {
        if stage != self.stage {
            self.changed = true;
            self.stage = stage;
        }
    }

    pub fn set_amount_of_resources(&mut self, amount: i32) {
        self.changed = true;
        self.amount_of_resources = amount;
    }

    pub fn set_iterator_type(&mut self, iterator_type: String) {
        self.changed = true;
        self.iterator_type = iterator_type;
    }

    pub fn set_cleared(&mut self, cleared: bool) {
        self.changed = true;
        self.cleared = cleared;
    }

    pub fn set_requested(&mut self, requested: bool) {
        self.changed = true;
        self.requested = requested;
    }

    /// The file name of the blueprint (`getFileName`).
    pub fn file_name(&self) -> String {
        let separator = if self.path.contains('\\') { '\\' } else { '/' };
        let name = self.path.trim_end_matches(separator).rsplit(separator).next().unwrap_or("");
        name.replace(".blueprint", "")
    }

    /// `canBuildIgnoringDistance`, for a builder at `builder_pos` of `builder_level`.
    pub fn can_build_ignoring_distance(
        &self,
        builder: &Building,
        builder_pos: BlockPos,
        builder_level: i32,
    ) -> bool {
        match &self.kind {
            WorkOrderKind::Building { .. } => {
                builder_level >= self.target_level
                    || builder_level == BUILDER_MAX_LEVEL
                    || builder_pos == self.location
            }
            WorkOrderKind::Decoration => builder_level > 0,
            WorkOrderKind::PlantationField | WorkOrderKind::Miner { .. } => self.can_build(builder),
        }
    }

    /// `canBuild`: whether this builder (or miner) may take the order on its own.
    pub fn can_build(&self, builder: &Building) -> bool {
        match &self.kind {
            WorkOrderKind::Building { .. } => {
                builder.type_id == BUILDER
                    && self.can_build_ignoring_distance(builder, builder.pos, builder.level)
                    && dist_sq(builder.pos, self.location) <= MAX_DISTANCE_SQ
            }
            WorkOrderKind::Decoration => builder.type_id == BUILDER && builder.level > 0,
            WorkOrderKind::PlantationField => builder.type_id == BUILDER,
            WorkOrderKind::Miner { miner_building } => {
                builder.type_id == MINER && *miner_building == builder.pos
            }
        }
    }

    /// `isValid`: orders whose building (or miner) is gone, or without a blueprint, are dropped.
    pub fn is_valid(&self, buildings: &BuildingManager) -> bool {
        match &self.kind {
            WorkOrderKind::Building { .. } => buildings.get(self.location).is_some(),
            WorkOrderKind::Decoration | WorkOrderKind::PlantationField => !self.path.is_empty(),
            WorkOrderKind::Miner { miner_building } => buildings.get(*miner_building).is_some(),
        }
    }

    /// `canBeResolved`: some builder with a worker is at least at `level`.
    pub fn can_be_resolved(
        &self,
        buildings: &BuildingManager,
        reg: &BuildingRegistry,
        level: i32,
    ) -> bool {
        buildings
            .of_type(BUILDER)
            .any(|b| has_worker(reg, b) && b.level >= level)
    }

    /// `tooFarFromAnyBuilder`: only building orders care about distance.
    pub fn too_far_from_any_builder(
        &self,
        buildings: &BuildingManager,
        reg: &BuildingRegistry,
    ) -> bool {
        match self.kind {
            WorkOrderKind::Building { .. } => !buildings
                .of_type(BUILDER)
                .any(|b| has_worker(reg, b) && dist_sq(b.pos, self.location) <= MAX_DISTANCE_SQ),
            _ => false,
        }
    }

    /// `write`, with Java's key names.
    pub fn to_json(&self) -> Value {
        let pos = |p: &BlockPos| json!({"x": p[0], "y": p[1], "z": p[2]});
        let mut o = json!({
            "priority": self.priority,
            "type": self.kind.mapping_name(),
            "id": self.id,
            "claimedByBuilding": pos(&self.claimed_by),
            "structurePack": self.pack,
            "structurePath": self.path,
            "translationKey": self.translation_key,
            "workOrderType": self.order_type as u32,
            "location": pos(&self.location),
            "rotation": self.rotation,
            "isMirrored": self.mirrored,
            "currentLevel": self.current_level,
            "targetLevel": self.target_level,
            "amountOfResources": self.amount_of_resources,
            "iterator": self.iterator_type,
            "cleared": self.cleared,
            "requested": self.requested,
            "stage": self.stage.map_or(0, |s| s as u32),
        });
        if let Some((a, b)) = &self.bbox {
            o["bb"] = json!({"minx": a[0], "miny": a[1], "minz": a[2], "maxx": b[0], "maxy": b[1], "maxz": b[2]});
        }
        match &self.kind {
            WorkOrderKind::Building {
                custom_name,
                custom_parent_name,
                parent_translation_key,
            } => {
                o["customName"] = json!(custom_name);
                o["customParentName"] = json!(custom_parent_name);
                o["parentTranslationKey"] = json!(parent_translation_key);
            }
            WorkOrderKind::Miner { miner_building } => o["pos"] = pos(miner_building),
            _ => {}
        }
        o
    }

    /// `createFromNBT` + `read`. The old `removal` type loads as a building order. A `claimedBy`
    /// citizen id (old saves) is turned into that citizen's workplace by `citizen_workplace`.
    pub fn from_json(
        v: &Value,
        citizen_workplace: &dyn Fn(i32) -> Option<BlockPos>,
    ) -> Option<Self> {
        let s = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").to_owned();
        let i = |k: &str| v.get(k).and_then(Value::as_i64).unwrap_or(0) as i32;
        let bo = |k: &str| v.get(k).and_then(Value::as_bool).unwrap_or(false);
        let pos = |k: &str| -> Option<BlockPos> {
            let p = v.get(k)?;
            let c = |a: &str| p.get(a).and_then(Value::as_i64).unwrap_or(0) as i32;
            Some([c("x"), c("y"), c("z")])
        };
        let kind = match s("type").as_str() {
            "building" | "removal" => WorkOrderKind::Building {
                custom_name: s("customName"),
                custom_parent_name: s("customParentName"),
                parent_translation_key: s("parentTranslationKey"),
            },
            "decoration" => WorkOrderKind::Decoration,
            "plantation_field" => WorkOrderKind::PlantationField,
            "miner" => WorkOrderKind::Miner {
                miner_building: pos("pos").unwrap_or(ZERO),
            },
            _ => return None,
        };
        let order_type = *WorkOrderType::ALL.get(usize::try_from(i("workOrderType")).ok()?)?;
        let mut o = Self::base(
            kind,
            &s("structurePack"),
            &s("structurePath"),
            &s("translationKey"),
            order_type,
            pos("location").unwrap_or(ZERO),
            i("rotation"),
            bo("isMirrored"),
            i("currentLevel"),
            i("targetLevel"),
        );
        o.id = i("id");
        o.priority = i("priority");
        if v.get("claimedBy").is_some() {
            o.claimed_by = citizen_workplace(i("claimedBy")).unwrap_or(ZERO);
        } else if let Some(p) = pos("claimedByBuilding") {
            o.claimed_by = p;
        }
        o.amount_of_resources = i("amountOfResources");
        o.iterator_type = s("iterator");
        o.cleared = bo("cleared");
        o.requested = bo("requested");
        if v.get("stage").is_some() {
            o.stage = Some(*ProgressStage::ALL.get(usize::try_from(i("stage")).ok()?)?);
        }
        if let Some(bb) = v.get("bb") {
            let c = |k: &str| bb.get(k).and_then(Value::as_i64).unwrap_or(0) as i32;
            o.bbox = Some((
                [c("minx"), c("miny"), c("minz")],
                [c("maxx"), c("maxy"), c("maxz")],
            ));
        }
        Some(o)
    }
}

/// The first worker module's citizens (`getModule(WorkerBuildingModule.class).getFirstCitizen()`).
fn first_worker(reg: &BuildingRegistry, b: &Building) -> Option<i32> {
    let (m, _) = reg.workers(&b.type_id).next()?;
    b.assigned.get(&m.key)?.first().copied()
}

fn has_worker(reg: &BuildingRegistry, b: &Building) -> bool {
    reg.workers(&b.type_id)
        .any(|(m, _)| b.assigned.get(&m.key).is_some_and(|c| !c.is_empty()))
}

/// `instanceof AbstractBuildingStructureBuilder`.
pub fn is_structure_builder(type_id: &str) -> bool {
    type_id == BUILDER || type_id == MINER
}

/// What the colony around the work manager tells it.
pub trait WorkWorld {
    /// `isWorkOrderWithinColony`: every chunk of the blueprint belongs to this colony.
    fn within_colony(&self, _order: &WorkOrder) -> bool {
        true
    }
    /// The builder's `mode` setting is manual: it only takes orders given to it.
    fn builder_manual(&self, _builder: BlockPos) -> bool {
        false
    }
    /// Strength of a hut's research effect (`minecolonies:effects/blockhuthome` and so on), or
    /// `None` when the research tree has no such effect.
    fn hut_research(&self, _effect: &str) -> Option<f64> {
        None
    }
    /// The world's lowest and highest build height.
    fn build_height(&self) -> (i32, i32) {
        (-64, 320)
    }
}

/// The default world: everything is in the colony, no manual builders, no hut research.
pub struct OpenWorld;
impl WorkWorld for OpenWorld {}

/// What happened, for the platform (messages, construction tape, AI resets).
#[derive(Debug, Clone, PartialEq)]
pub enum WorkEvent {
    /// A new order (`WORK_ORDER_CREATED` to all players; tape for buildings and decorations).
    Created { id: i32 },
    /// A same-place order replaced (`Avoiding adding duplicate workOrder`).
    Duplicate { id: i32 },
    /// `OUT_OF_COLONY`: the blueprint reaches outside the colony.
    OutOfColony { location: BlockPos },
    /// `onWorkOrderCancellation`: the builder drops its structure, resources and requests.
    BuilderCancelled { builder: BlockPos, id: i32 },
    /// The order is gone (`removeWorkOrderInView`, tape removed).
    Removed { id: i32 },
    /// The builder finished (`onCompleted`): blueprint data written to its block entities.
    Completed { id: i32, builder: BlockPos },
    /// A builder took the order.
    Claimed { id: i32, builder: BlockPos },
}

/// Why a building's request did not make an order (the warning shown to the player).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RequestError {
    /// `WARNING_BUILDING_REQUIRES_RESEARCH_UNLOCK`.
    ResearchUnlock,
    /// `WARNING_BUILDING_REQUIRES_RESEARCH_UPGRADE`.
    ResearchUpgrade,
    /// `WARNING_NO_UPGRADE` (or `WARNING_UPGRADE_BARRACKS` for a barracks tower).
    NoUpgrade,
    /// The building already has an order (silently ignored in Java).
    AlreadyRequested,
    /// `BUILDER_CANNOT_DECONSTRUCT`.
    CannotDeconstruct,
    /// `BUILDER_NECESSARY`: no builder of this level.
    BuilderNecessary(i32),
    /// `BUILDER_TOO_FAR_AWAY`.
    TooFarAway,
    /// `BUILDER_BUILDING_TOO_HIGH`.
    TooHigh(i32),
    /// `BUILDER_BUILDING_TOO_LOW`.
    TooLow(i32),
    /// `OUT_OF_COLONY`.
    OutOfColony,
    /// Taking down a deconstructed building is picking it up (`pickUp`), done by the platform.
    PickUp,
    NotFound,
    /// Repairing a level-0 building does nothing.
    NothingToRepair,
}

/// The colony's work orders (`WorkManager`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WorkManager {
    /// In insertion order (`LinkedHashMap`).
    pub orders: Vec<WorkOrder>,
    pub top_id: i32,
    pub dirty: bool,
    pub events: Vec<WorkEvent>,
}

impl WorkManager {
    pub fn get(&self, id: i32) -> Option<&WorkOrder> {
        self.orders.iter().find(|o| o.id == id)
    }

    pub fn get_mut(&mut self, id: i32) -> Option<&mut WorkOrder> {
        self.orders.iter_mut().find(|o| o.id == id)
    }

    /// `removeWorkOrder`: the claiming builder drops it first.
    pub fn remove(&mut self, buildings: &mut BuildingManager, id: i32) -> Option<WorkOrder> {
        let idx = self.orders.iter().position(|o| o.id == id)?;
        let claimed = self.orders[idx].claimed_by;
        if self.orders[idx].is_claimed()
            && let Some(b) = buildings.get_mut(claimed)
            && is_structure_builder(&b.type_id)
            && b.work_order == id
        {
            b.work_order = 0;
            self.events.push(WorkEvent::BuilderCancelled {
                builder: claimed,
                id,
            });
        }
        self.dirty = true;
        self.events.push(WorkEvent::Removed { id });
        Some(self.orders.remove(idx))
    }

    /// `addWorkOrder`. Returns the order's id, or `None` when it reaches outside the colony.
    pub fn add(
        &mut self,
        buildings: &mut BuildingManager,
        w: &dyn WorkWorld,
        mut order: WorkOrder,
        reading: bool,
    ) -> Option<i32> {
        self.dirty = true;
        if !matches!(order.kind, WorkOrderKind::Miner { .. }) {
            if let Some(old) = self
                .orders
                .iter()
                .find(|o| {
                    o.location == order.location && o.path == order.path && o.pack == order.pack
                })
                .map(|o| o.id)
            {
                self.events.push(WorkEvent::Duplicate { id: old });
                self.remove(buildings, old);
            }
            if !reading && !w.within_colony(&order) {
                self.events.push(WorkEvent::OutOfColony {
                    location: order.location,
                });
                return None;
            }
        }
        if order.id == 0 {
            self.top_id += 1;
            order.id = self.top_id;
        }
        let id = order.id;
        if let Some(existing) = self.orders.iter_mut().find(|existing| existing.id == id) {
            *existing = order;
        } else {
            self.orders.push(order);
        }
        if !reading {
            self.events.push(WorkEvent::Created { id });
        }
        Some(id)
    }

    /// `getWorkOrdersOfType` for building orders at a place.
    pub fn building_order_at(&self, pos: BlockPos) -> Option<&WorkOrder> {
        self.orders
            .iter()
            .find(|o| matches!(o.kind, WorkOrderKind::Building { .. }) && o.location == pos)
    }

    /// `getUnassignedWorkOrder`.
    pub fn unassigned(&self, pred: impl Fn(&WorkOrder) -> bool) -> Option<&WorkOrder> {
        self.orders.iter().find(|o| !o.is_claimed() && pred(o))
    }

    /// `clearWorkForCitizen`: the builder at `builder` lost its worker.
    pub fn clear_work_for(&mut self, builder: BlockPos) {
        self.dirty = true;
        for o in &mut self.orders {
            if o.claimed_by == builder {
                o.set_claimed_by(None);
            }
        }
    }

    /// `WORK_ORDER_COMPARATOR`: higher priority first, then older.
    fn order_key(o: &WorkOrder) -> (i64, i32) {
        (-i64::from(o.priority), o.id)
    }

    /// `getOrderedList`: orders free or held by `builder` that match, in working order.
    pub fn ordered_list(
        &self,
        pred: impl Fn(&WorkOrder) -> bool,
        builder: BlockPos,
    ) -> Vec<&WorkOrder> {
        let mut v: Vec<&WorkOrder> = self
            .orders
            .iter()
            .filter(|o| !o.is_claimed() || o.claimed_by == builder)
            .filter(|o| pred(o))
            .collect();
        v.sort_by_key(|o| Self::order_key(o));
        v
    }

    /// `AbstractBuildingStructureBuilder.getWorkOrder` / `hasWorkOrder`: the builder's order, if it
    /// still exists and is still claimed by it; otherwise the builder forgets it.
    pub fn builder_order(&self, buildings: &mut BuildingManager, builder: BlockPos) -> Option<i32> {
        let b = buildings.get_mut(builder)?;
        if b.work_order == 0 {
            return None;
        }
        match self.get(b.work_order) {
            Some(o) if o.claimed_by == builder => Some(o.id),
            _ => {
                b.work_order = 0;
                None
            }
        }
    }

    /// `onColonyTick`: drops invalid orders, frees orders of vanished builders, then offers each
    /// order (claimed ones first, then by priority and age) to the builders.
    pub fn tick(
        &mut self,
        buildings: &mut BuildingManager,
        reg: &BuildingRegistry,
        w: &dyn WorkWorld,
    ) {
        let before = self.orders.len();
        self.orders.retain(|o| o.is_valid(buildings));
        if self.orders.len() != before {
            self.dirty = true;
        }
        for o in &mut self.orders {
            if o.changed {
                self.dirty = true;
                o.changed = false;
            }
            if o.is_claimed() && buildings.get(o.claimed_by).is_none() {
                o.claimed_by = ZERO;
            }
        }
        let mut ids: Vec<(bool, (i64, i32), i32)> = self
            .orders
            .iter()
            .map(|o| (!o.is_claimed(), Self::order_key(o), o.id))
            .collect();
        ids.sort();
        for (_, _, id) in ids {
            self.try_assign(buildings, reg, w, id);
        }
    }

    /// `tryAssignWorkOrder`. Builders are tried in position order (Java: hash-map order).
    fn try_assign(
        &mut self,
        buildings: &mut BuildingManager,
        reg: &BuildingRegistry,
        w: &dyn WorkWorld,
        id: i32,
    ) {
        let builders: Vec<BlockPos> = buildings
            .buildings
            .values()
            .filter(|b| is_structure_builder(&b.type_id))
            .map(|b| b.pos)
            .collect();
        for pos in builders {
            if first_worker(reg, &buildings.buildings[&pos]).is_none() {
                continue;
            }
            if self.builder_order(buildings, pos).is_some() {
                continue;
            }
            let order = self.get(id).expect("known order");
            let take = if order.is_claimed() {
                if order.claimed_by != pos {
                    continue;
                }
                true
            } else {
                if w.builder_manual(pos) {
                    continue;
                }
                order.can_build(&buildings.buildings[&pos])
            };
            if take {
                buildings.get_mut(pos).expect("builder").work_order = id;
                self.get_mut(id).expect("known").set_claimed_by(Some(pos));
                self.events.push(WorkEvent::Claimed { id, builder: pos });
                return;
            }
        }
    }

    /// `AbstractBuildingStructureBuilder.complete`: the builder finished its order. The order is
    /// removed and returned so the caller can apply it (e.g. `complete_upgrade`).
    pub fn complete(
        &mut self,
        buildings: &mut BuildingManager,
        builder: BlockPos,
    ) -> Option<WorkOrder> {
        let id = self.builder_order(buildings, builder)?;
        self.events.push(WorkEvent::Completed { id, builder });
        let order = self.remove(buildings, id);
        if let Some(b) = buildings.get_mut(builder) {
            b.work_order = 0;
        }
        order
    }

    /// `WorkOrderChangeMessage`: the player changed the priority or deleted an order.
    pub fn change(
        &mut self,
        buildings: &mut BuildingManager,
        id: i32,
        priority: i32,
        delete: bool,
    ) {
        if delete {
            self.remove(buildings, id);
        } else if let Some(o) = self.get_mut(id) {
            o.set_priority(priority);
        }
    }

    /// `requestWorkOrder`: the checks of `AbstractBuilding` before an order is added.
    /// `builder` is the hut the player picked, or `[0, 0, 0]` for any builder.
    pub fn request_work_order(
        &mut self,
        buildings: &mut BuildingManager,
        reg: &BuildingRegistry,
        w: &dyn WorkWorld,
        ty: WorkOrderType,
        pos: BlockPos,
        builder: BlockPos,
    ) -> Result<i32, RequestError> {
        if self.building_order_at(pos).is_some() {
            return Err(RequestError::AlreadyRequested);
        }
        let b = buildings.get(pos).ok_or(RequestError::NotFound)?;
        let mut order = WorkOrder::for_building(ty, b, buildings);
        if ty == WorkOrderType::Remove && b.type_id == BARRACKS_TOWER {
            return Err(RequestError::CannotDeconstruct);
        }
        // `canBeBuiltByBuilder`: a builder's own hut, one level at a time.
        let self_built = |b: &Building, level: i32| b.type_id == BUILDER && b.level + 1 == level;
        if ty != WorkOrderType::Remove
            && !self_built(b, order.target_level)
            && !order.can_be_resolved(buildings, reg, order.target_level)
        {
            return Err(RequestError::BuilderNecessary(order.target_level));
        }
        if order.too_far_from_any_builder(buildings, reg) && builder == ZERO {
            return Err(RequestError::TooFarAway);
        }
        let (min, max) = w.build_height();
        if let Some((a, c)) = b.corners
            && (a[1] >= max || c[1] >= max)
        {
            return Err(RequestError::TooHigh(max));
        }
        if b.pos[1] <= min {
            return Err(RequestError::TooLow(min));
        }
        if builder != ZERO {
            match buildings.get(builder) {
                Some(h)
                    if is_structure_builder(&h.type_id)
                        && (h.level >= order.target_level || self_built(b, order.target_level)) =>
                {
                    order.claimed_by = builder;
                }
                _ => return Err(RequestError::BuilderNecessary(order.target_level)),
            }
        }
        self.add(buildings, w, order, false)
            .ok_or(RequestError::OutOfColony)
    }

    /// `requestUpgrade`: build a level-0 building, or upgrade it. Research may lock huts, and a
    /// child building (e.g. inside the town hall) cannot outgrow its parent.
    pub fn request_upgrade(
        &mut self,
        buildings: &mut BuildingManager,
        reg: &BuildingRegistry,
        w: &dyn WorkWorld,
        pos: BlockPos,
        builder: BlockPos,
    ) -> Result<i32, RequestError> {
        let b = buildings.get(pos).ok_or(RequestError::NotFound)?;
        let t = reg.get(&b.type_id).ok_or(RequestError::NotFound)?;
        let max_level = t.max_level;
        if let Some(strength) =
            w.hut_research(&format!("minecolonies:effects/{}", t.block.to_lowercase()))
        {
            if strength < 1.0 {
                return Err(RequestError::ResearchUnlock);
            }
            if strength <= f64::from(b.level) {
                return Err(RequestError::ResearchUpgrade);
            }
        }
        let parent = buildings.get(b.parent).map(|p| {
            let pmax = reg.get(&p.type_id).map_or(0, |t| t.max_level);
            (p.level, pmax)
        });
        let ty = if b.type_id == BARRACKS_TOWER {
            // `BuildingBarracksTower.requestUpgrade`: only below the barracks' level.
            match parent {
                Some((pl, _)) if b.level < max_level && b.level < pl => {
                    if b.level == 0 {
                        WorkOrderType::Build
                    } else {
                        WorkOrderType::Upgrade
                    }
                }
                _ => return Err(RequestError::NoUpgrade),
            }
        } else if b.level == 0 && parent.is_none_or(|(pl, _)| pl > 0) {
            WorkOrderType::Build
        } else if b.level < max_level && parent.is_none_or(|(pl, pmax)| b.level < pl || pl >= pmax)
        {
            WorkOrderType::Upgrade
        } else {
            return Err(RequestError::NoUpgrade);
        };
        self.request_work_order(buildings, reg, w, ty, pos, builder)
    }

    /// `requestRepair`: only built buildings.
    pub fn request_repair(
        &mut self,
        buildings: &mut BuildingManager,
        reg: &BuildingRegistry,
        w: &dyn WorkWorld,
        pos: BlockPos,
        builder: BlockPos,
    ) -> Result<i32, RequestError> {
        let b = buildings.get(pos).ok_or(RequestError::NotFound)?;
        if b.level <= 0 {
            return Err(RequestError::NothingToRepair);
        }
        self.request_work_order(buildings, reg, w, WorkOrderType::Repair, pos, builder)
    }

    /// `requestRemoval`: a deconstructed building is picked up instead.
    pub fn request_removal(
        &mut self,
        buildings: &mut BuildingManager,
        reg: &BuildingRegistry,
        w: &dyn WorkWorld,
        pos: BlockPos,
        builder: BlockPos,
    ) -> Result<i32, RequestError> {
        let b = buildings.get(pos).ok_or(RequestError::NotFound)?;
        if b.deconstructed {
            return Err(RequestError::PickUp);
        }
        self.request_work_order(buildings, reg, w, WorkOrderType::Remove, pos, builder)
    }

    /// `write`.
    pub fn to_json(&self) -> Value {
        json!({
            "workOrders": self.orders.iter().map(WorkOrder::to_json).collect::<Vec<_>>(),
            "newsystem": true,
        })
    }

    /// `read`: saves from before the new system are dropped; orders claimed by a missing
    /// building are freed.
    pub fn read_json(
        &mut self,
        v: &Value,
        buildings: &mut BuildingManager,
        citizen_workplace: &dyn Fn(i32) -> Option<BlockPos>,
    ) {
        self.orders.clear();
        if v.get("newsystem").is_none() {
            return;
        }
        for o in v
            .get("workOrders")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let Some(mut o) = WorkOrder::from_json(o, citizen_workplace) else {
                continue;
            };
            if o.is_claimed() && buildings.get(o.claimed_by).is_none() {
                o.set_claimed_by(None);
            }
            self.top_id = self.top_id.max(o.id);
            self.add(buildings, &OpenWorld, o, true);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HALL: BlockPos = [0, 64, 0];
    const BUILDER_HUT: BlockPos = [10, 64, 0];
    const HOUSE: BlockPos = [20, 64, 0];

    #[test]
    fn refresh_building_order_names_clears_stale_parent() {
        let (mut buildings, _) = colony();
        buildings.get_mut(BUILDER_HUT).unwrap().custom_name = "Parent".into();
        let child = buildings.get_mut(HOUSE).unwrap();
        child.custom_name = "Child".into();
        child.parent = BUILDER_HUT;
        let mut order = WorkOrder::for_building(
            WorkOrderType::Build,
            buildings.get(HOUSE).unwrap(),
            &buildings,
        );
        order.set_custom_name(buildings.get(HOUSE).unwrap(), &buildings);
        assert!(matches!(&order.kind, WorkOrderKind::Building {
            custom_name, custom_parent_name, parent_translation_key
        } if custom_name == "Child" && custom_parent_name == "Parent"
            && parent_translation_key == "com.minecolonies.building.builder"));
        buildings.get_mut(HOUSE).unwrap().parent = [999, 64, 0];
        buildings.get_mut(HOUSE).unwrap().custom_name = "Renamed".into();
        order.set_custom_name(buildings.get(HOUSE).unwrap(), &buildings);
        assert!(matches!(&order.kind, WorkOrderKind::Building {
            custom_name, custom_parent_name, parent_translation_key
        } if custom_name == "Renamed" && custom_parent_name.is_empty() && parent_translation_key.is_empty()));
    }

    #[test]
    fn java_progress_setters_mark_even_unchanged_values_dirty() {
        let mut order = WorkOrder::decoration(
            WorkOrderType::Build,
            "pack",
            "path",
            "key",
            HOUSE,
            0,
            false,
            0,
        );
        order.set_amount_of_resources(0);
        assert!(order.changed);
        order.changed = false;
        order.set_iterator_type(String::new());
        assert!(order.changed);
        order.changed = false;
        order.set_cleared(false);
        assert!(order.changed);
        order.changed = false;
        order.set_requested(false);
        assert!(order.changed);
    }

    #[test]
    fn extreme_coordinates_and_priorities_do_not_overflow() {
        assert!(dist_sq([i32::MIN, 0, 0], [i32::MAX, 0, 0]) > MAX_DISTANCE_SQ);
        let mut manager = WorkManager::default();
        for (id, priority) in [(1, i32::MIN), (2, i32::MAX), (3, 0)] {
            let mut order = WorkOrder::decoration(
                WorkOrderType::Build,
                "pack",
                "path",
                "key",
                [id, 64, 0],
                0,
                false,
                0,
            );
            order.id = id;
            order.priority = priority;
            manager.orders.push(order);
        }
        assert_eq!(
            manager
                .ordered_list(|_| true, BUILDER_HUT)
                .iter()
                .map(|o| o.id)
                .collect::<Vec<_>>(),
            vec![2, 3, 1]
        );
    }

    fn colony() -> (BuildingManager, &'static BuildingRegistry) {
        let reg = BuildingRegistry::minecolonies();
        let mut m = BuildingManager::default();
        m.add(
            reg,
            "minecolonies:townhall",
            HALL,
            "Medieval Oak",
            "fundamentals/townhall1.blueprint",
        )
        .unwrap()
        .level = 1;
        let b = m
            .add(
                reg,
                BUILDER,
                BUILDER_HUT,
                "Medieval Oak",
                "fundamentals/builder1.blueprint",
            )
            .unwrap();
        b.level = 1;
        b.assigned.insert("builder_work".into(), vec![1]);
        m.add(
            reg,
            "minecolonies:residence",
            HOUSE,
            "Medieval Oak",
            "fundamentals/residence1.blueprint",
        )
        .unwrap();
        (m, reg)
    }

    #[test]
    fn build_order_lifecycle() {
        let (mut b, reg) = colony();
        let mut wm = WorkManager::default();
        let id = wm
            .request_upgrade(&mut b, reg, &OpenWorld, HOUSE, ZERO)
            .unwrap();
        let o = wm.get(id).unwrap();
        assert_eq!(o.order_type, WorkOrderType::Build);
        assert_eq!((o.current_level, o.target_level), (0, 1));
        assert_eq!(o.path, "fundamentals/residence1.blueprint");
        assert_eq!(o.translation_key, "com.minecolonies.building.residence");
        // Only one order per building.
        assert_eq!(
            wm.request_upgrade(&mut b, reg, &OpenWorld, HOUSE, ZERO),
            Err(RequestError::AlreadyRequested)
        );
        // The colony tick hands it to the builder.
        wm.tick(&mut b, reg, &OpenWorld);
        assert_eq!(wm.get(id).unwrap().claimed_by, BUILDER_HUT);
        assert_eq!(wm.builder_order(&mut b, BUILDER_HUT), Some(id));
        let done = wm.complete(&mut b, BUILDER_HUT).unwrap();
        b.complete_upgrade(reg, done.location, done.target_level)
            .unwrap();
        assert!(wm.orders.is_empty());
        assert_eq!(b.get(HOUSE).unwrap().level, 1);
        assert!(wm.events.contains(&WorkEvent::Completed {
            id,
            builder: BUILDER_HUT
        }));

        // Level 2 needs a level-2 builder.
        assert_eq!(
            wm.request_upgrade(&mut b, reg, &OpenWorld, HOUSE, ZERO),
            Err(RequestError::BuilderNecessary(2))
        );
        // But a builder upgrades its own hut one level at a time.
        let own = wm
            .request_upgrade(&mut b, reg, &OpenWorld, BUILDER_HUT, ZERO)
            .unwrap();
        assert_eq!(wm.get(own).unwrap().path, "fundamentals/builder2.blueprint");
        wm.tick(&mut b, reg, &OpenWorld);
        assert_eq!(wm.get(own).unwrap().claimed_by, BUILDER_HUT);
    }

    #[test]
    fn repair_removal_and_priorities() {
        let (mut b, reg) = colony();
        let mut wm = WorkManager::default();
        assert_eq!(
            wm.request_repair(&mut b, reg, &OpenWorld, HOUSE, ZERO),
            Err(RequestError::NothingToRepair)
        );
        let r = wm
            .request_repair(&mut b, reg, &OpenWorld, HALL, ZERO)
            .unwrap();
        let o = wm.get(r).unwrap();
        assert_eq!((o.order_type, o.target_level), (WorkOrderType::Repair, 1));
        let d = WorkOrder::decoration(
            WorkOrderType::Build,
            "Medieval Oak",
            "decorations/well.blueprint",
            "well",
            [5, 64, 5],
            0,
            false,
            0,
        );
        let d = wm.add(&mut b, &OpenWorld, d, false).unwrap();
        wm.change(&mut b, d, 5, false);
        // The builder takes the decoration first: it has the higher priority.
        wm.tick(&mut b, reg, &OpenWorld);
        assert_eq!(wm.get(d).unwrap().claimed_by, BUILDER_HUT);
        assert!(!wm.get(r).unwrap().is_claimed());
        assert_eq!(
            wm.ordered_list(|_| true, BUILDER_HUT)
                .iter()
                .map(|o| o.id)
                .collect::<Vec<_>>(),
            vec![d, r]
        );
        // Deleting it frees the builder, which then takes the repair.
        wm.change(&mut b, d, 0, true);
        assert!(wm.events.contains(&WorkEvent::BuilderCancelled {
            builder: BUILDER_HUT,
            id: d
        }));
        assert_eq!(b.get(BUILDER_HUT).unwrap().work_order, 0);
        wm.tick(&mut b, reg, &OpenWorld);
        assert_eq!(wm.builder_order(&mut b, BUILDER_HUT), Some(r));

        b.get_mut(HOUSE).unwrap().deconstructed = true;
        assert_eq!(
            wm.request_removal(&mut b, reg, &OpenWorld, HOUSE, ZERO),
            Err(RequestError::PickUp)
        );
        b.get_mut(HOUSE).unwrap().deconstructed = false;
        b.get_mut(HOUSE).unwrap().level = 1;
        b.get_mut(HOUSE).unwrap().path = "fundamentals/residence1.blueprint".into();
        let rm = wm
            .request_removal(&mut b, reg, &OpenWorld, HOUSE, ZERO)
            .unwrap();
        let o = wm.get(rm).unwrap();
        assert_eq!(
            (o.target_level, o.path.as_str()),
            (0, "fundamentals/residence1.blueprint")
        );
    }

    #[test]
    fn checks_before_ordering() {
        let (mut b, reg) = colony();
        let mut wm = WorkManager::default();
        struct Locked;
        impl WorkWorld for Locked {
            fn hut_research(&self, block: &str) -> Option<f64> {
                (block == "minecolonies:effects/blockhuthome").then_some(0.0)
            }
            fn within_colony(&self, _: &WorkOrder) -> bool {
                false
            }
        }
        assert_eq!(
            wm.request_upgrade(&mut b, reg, &Locked, HOUSE, ZERO),
            Err(RequestError::ResearchUnlock)
        );
        assert_eq!(
            wm.request_repair(&mut b, reg, &Locked, HALL, ZERO),
            Err(RequestError::OutOfColony)
        );
        // Far from every builder: only with a builder picked by hand.
        let far = [500, 64, 0];
        b.add(
            reg,
            "minecolonies:residence",
            far,
            "Medieval Oak",
            "fundamentals/residence1.blueprint",
        )
        .unwrap();
        assert_eq!(
            wm.request_upgrade(&mut b, reg, &OpenWorld, far, ZERO),
            Err(RequestError::TooFarAway)
        );
        let id = wm
            .request_upgrade(&mut b, reg, &OpenWorld, far, BUILDER_HUT)
            .unwrap();
        wm.tick(&mut b, reg, &OpenWorld);
        assert_eq!(wm.builder_order(&mut b, BUILDER_HUT), Some(id));
        // Too low (the builder is picked, as it is too far too).
        let deep = [30, -64, 0];
        b.add(
            reg,
            "minecolonies:residence",
            deep,
            "Medieval Oak",
            "fundamentals/residence1.blueprint",
        )
        .unwrap();
        assert_eq!(
            wm.request_upgrade(&mut b, reg, &OpenWorld, deep, BUILDER_HUT),
            Err(RequestError::TooLow(-64))
        );
    }

    #[test]
    fn manual_builder_and_lost_builder() {
        let (mut b, reg) = colony();
        let mut wm = WorkManager::default();
        struct Manual;
        impl WorkWorld for Manual {
            fn builder_manual(&self, _: BlockPos) -> bool {
                true
            }
        }
        let id = wm.request_repair(&mut b, reg, &Manual, HALL, ZERO).unwrap();
        wm.tick(&mut b, reg, &Manual);
        assert!(!wm.get(id).unwrap().is_claimed());
        wm.get_mut(id).unwrap().set_claimed_by(Some(BUILDER_HUT));
        wm.tick(&mut b, reg, &Manual);
        assert_eq!(wm.builder_order(&mut b, BUILDER_HUT), Some(id));
        // The builder's hut is removed: the order is free again.
        b.remove(BUILDER_HUT);
        wm.tick(&mut b, reg, &Manual);
        assert!(!wm.get(id).unwrap().is_claimed());
        // The building itself is gone: the order is dropped.
        b.remove(HALL);
        wm.tick(&mut b, reg, &Manual);
        assert!(wm.orders.is_empty());
    }

    #[test]
    fn miner_orders_and_saves() {
        let (mut b, reg) = colony();
        let mine = [40, 64, 0];
        b.add(
            reg,
            MINER,
            mine,
            "Medieval Oak",
            "fundamentals/miner1.blueprint",
        )
        .unwrap()
        .assigned
        .insert("miner_work".into(), vec![2]);
        let mut wm = WorkManager::default();
        let shaft = |y| {
            WorkOrder::miner(
                "Medieval Oak",
                "miner/simple/x.blueprint",
                "shaft",
                0,
                [40, y, 5],
                false,
                mine,
            )
        };
        // Miner orders at the same place are not merged.
        let a = wm.add(&mut b, &OpenWorld, shaft(30), false).unwrap();
        wm.add(&mut b, &OpenWorld, shaft(30), false).unwrap();
        assert_eq!(wm.orders.len(), 2);
        wm.tick(&mut b, reg, &OpenWorld);
        assert_eq!(wm.get(a).unwrap().claimed_by, mine);
        // A second decoration at the same place replaces the first.
        let deco = || {
            WorkOrder::decoration(
                WorkOrderType::Build,
                "P",
                "d/x.blueprint",
                "x",
                [1, 64, 1],
                1,
                true,
                0,
            )
        };
        let d1 = wm.add(&mut b, &OpenWorld, deco(), false).unwrap();
        let d2 = wm.add(&mut b, &OpenWorld, deco(), false).unwrap();
        assert!(wm.get(d1).is_none() && wm.get(d2).is_some());
        wm.get_mut(d2).unwrap().bbox = Some(([0, 60, 0], [5, 70, 5]));
        wm.get_mut(d2).unwrap().stage = Some(ProgressStage::Decorate);

        let saved = wm.to_json();
        let mut loaded = WorkManager::default();
        loaded.read_json(&saved, &mut b, &|_| None);
        assert_eq!(loaded.orders.len(), wm.orders.len());
        for (x, y) in loaded.orders.iter().zip(&wm.orders) {
            assert_eq!(x.to_json(), y.to_json());
        }
        assert_eq!(loaded.top_id, wm.top_id);
        // Old saves without the new system are dropped.
        loaded.read_json(&json!({"workOrders": saved["workOrders"]}), &mut b, &|_| {
            None
        });
        assert!(loaded.orders.is_empty());
        // Old `removal` orders load as building orders; `claimedBy` names a citizen.
        let old = json!({"type": "removal", "id": 9, "claimedBy": 1, "workOrderType": 3,
            "location": {"x": 20, "y": 64, "z": 0}, "structurePath": "a1.blueprint"});
        let o = WorkOrder::from_json(&old, &|c| (c == 1).then_some(BUILDER_HUT)).unwrap();
        assert_eq!(
            (o.claimed_by, o.order_type),
            (BUILDER_HUT, WorkOrderType::Remove)
        );
        assert!(matches!(o.kind, WorkOrderKind::Building { .. }));
    }

    #[test]
    fn miner_order_with_existing_id_replaces_entry_without_reordering() {
        let mut buildings = BuildingManager::default();
        let mut manager = WorkManager::default();
        let mut first = WorkOrder::miner("P", "old.blueprint", "old", 0, [0, 1, 0], false, [1, 1, 1]);
        first.id = 10;
        let mut other = WorkOrder::miner("P", "other.blueprint", "other", 0, [0, 2, 0], false, [1, 1, 1]);
        other.id = 20;
        let mut replacement = WorkOrder::miner("P", "new.blueprint", "new", 0, [0, 3, 0], false, [1, 1, 1]);
        replacement.id = 10;
        manager.add(&mut buildings, &OpenWorld, first, true);
        manager.add(&mut buildings, &OpenWorld, other, true);
        manager.add(&mut buildings, &OpenWorld, replacement, true);
        assert_eq!(manager.orders.len(), 2);
        assert_eq!(manager.orders[0].path, "new.blueprint");
        assert_eq!(manager.orders[1].id, 20);
    }

    #[test]
    fn decoration_file_name_matches_java_for_windows_paths() {
        let order = WorkOrder::decoration(
            WorkOrderType::Build, "P", r"styles\deco.blueprint.copy.blueprint",
            "deco", [0, 64, 0], 0, false, 0,
        );
        assert_eq!(order.file_name(), "deco.copy");
    }

    #[test]
    fn child_buildings_follow_the_parent() {
        let (mut b, reg) = colony();
        let mut wm = WorkManager::default();
        let barracks = [60, 64, 0];
        let tower = [65, 64, 0];
        b.add(
            reg,
            "minecolonies:barracks",
            barracks,
            "P",
            "x/barracks1.blueprint",
        )
        .unwrap();
        b.add(
            reg,
            BARRACKS_TOWER,
            tower,
            "P",
            "x/barrackstower1.blueprint",
        )
        .unwrap()
        .parent = barracks;
        // The barracks is level 0: its tower may not be built.
        assert_eq!(
            wm.request_upgrade(&mut b, reg, &OpenWorld, tower, ZERO),
            Err(RequestError::NoUpgrade)
        );
        b.get_mut(barracks).unwrap().level = 1;
        b.get_mut(barracks).unwrap().custom_name = "Fort".into();
        let id = wm
            .request_upgrade(&mut b, reg, &OpenWorld, tower, ZERO)
            .unwrap();
        let WorkOrderKind::Building {
            custom_parent_name,
            parent_translation_key,
            ..
        } = &wm.get(id).unwrap().kind
        else {
            panic!()
        };
        assert_eq!(custom_parent_name, "Fort");
        assert_eq!(parent_translation_key, "com.minecolonies.building.barracks");
        b.get_mut(tower).unwrap().level = 1;
        assert_eq!(
            wm.request_removal(&mut b, reg, &OpenWorld, tower, ZERO),
            Err(RequestError::AlreadyRequested)
        );
        wm.orders.clear();
        assert_eq!(
            wm.request_removal(&mut b, reg, &OpenWorld, tower, ZERO),
            Err(RequestError::CannotDeconstruct)
        );
    }
}
    #[test]
    fn decoration_and_plantation_cover_each_java_order_type() {
        let pos = [4, 70, -2];
        for (mode, decoration_target, plantation_target) in [
            (WorkOrderType::Build, 1, 1),
            (WorkOrderType::Upgrade, 4, 1),
            (WorkOrderType::Repair, 3, 1),
            (WorkOrderType::Remove, 0, 0),
        ] {
            let decoration = WorkOrder::decoration(mode, "Oak", "deco3.blueprint", "deco", pos, 1, true, 3);
            let field = WorkOrder::plantation_field(mode, "Oak", "field1.blueprint", "field", pos, 1, true, 3);
            assert_eq!(decoration.target_level, decoration_target);
            assert_eq!(field.target_level, plantation_target);
            for order in [decoration, field] {
                let restored = WorkOrder::from_json(&order.to_json(), &|_| None).unwrap();
                assert_eq!(restored.kind, order.kind);
                assert_eq!(restored.order_type, mode);
                assert_eq!(restored.target_level, order.target_level);
                assert_eq!(restored.location, pos);
                assert!(restored.mirrored);
            }
        }
    }

    #[test]
    fn invalid_stage_ordinal_rejects_all_work_order_types() {
        let building = Building::new("minecolonies:builder", [1, 64, 1], "Oak", "builder1.blueprint");
        let manager = BuildingManager::default();
        let pos = [1, 64, 1];
        let orders = [
            WorkOrder::for_building(WorkOrderType::Build, &building, &manager),
            WorkOrder::decoration(WorkOrderType::Build, "Oak", "deco1.blueprint", "deco", pos, 0, false, 0),
            WorkOrder::plantation_field(WorkOrderType::Build, "Oak", "field1.blueprint", "field", pos, 0, false, 0),
            WorkOrder::miner("Oak", "mine1.blueprint", "mine", 0, pos, false, pos),
        ];
        for order in orders {
            for stage in [-1, ProgressStage::ALL.len() as i32] {
                let mut data = order.to_json();
                data["stage"] = json!(stage);
                assert!(WorkOrder::from_json(&data, &|_| None).is_none());
            }
        }
    }
    #[test]
    fn miner_blueprint_fallback_changes_pack_only_after_success() {
        let mut miner = WorkOrder::miner("Custom", "miner/shaft.blueprint", "shaft", 0,
            [1, 32, 2], false, [1, 64, 2]);
        let mut attempts = Vec::new();
        let result = miner.load_blueprint_with(|pack, path| {
            attempts.push((pack.to_owned(), path.to_owned()));
            if pack == "Minecolonies Original" { Ok(7) } else { Err("missing") }
        });
        assert_eq!(result, Ok(7));
        assert_eq!(miner.pack, "Minecolonies Original");
        assert_eq!(attempts, vec![
            ("Custom".into(), "miner/shaft.blueprint".into()),
            ("Minecolonies Original".into(), "miner/shaft.blueprint".into()),
        ]);

        let mut missing = WorkOrder::miner("Custom", "miner/missing.blueprint", "shaft", 0,
            [1, 32, 2], false, [1, 64, 2]);
        assert!(missing.load_blueprint_with::<(), _>(|_, _| Err("missing")).is_err());
        assert_eq!(missing.pack, "Custom");

        let mut ordinary = WorkOrder::decoration(WorkOrderType::Build, "Custom",
            "deco1.blueprint", "deco", [1, 64, 2], 0, false, 0);
        let mut calls = 0;
        assert!(ordinary.load_blueprint_with::<(), _>(|_, _| { calls += 1; Err("missing") }).is_err());
        assert_eq!(calls, 1);
    }
