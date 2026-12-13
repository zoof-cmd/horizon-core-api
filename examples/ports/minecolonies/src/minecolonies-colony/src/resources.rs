//! What a builder (or miner) needs for its work order: `BuildingResourcesModule`,
//! `BuilderBucket`, `BuildingBuilderResource` and the material parts of
//! `AbstractBuildingStructureBuilder` / `AbstractEntityAIStructureWithWorkOrder`.
//!
//! The list of needed items is split into buckets that fit the worker's inventory; the builder
//! asks for one bucket at a time and works it off while it builds.

use std::collections::VecDeque;

use serde_json::{Value, json};

use crate::buildings::BlockPos;
use crate::requests::{RequestManager, RequestState, RequestWorld, Requestable, Requester};
use crate::storage::ItemKey;
use crate::workorders::{ProgressStage, WorkOrder, WorkOrderType};

/// `BuildingBuilderResource.RessourceAvailability`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Availability {
    NotNeeded,
    InDelivery,
    DontHave,
    NeedMore,
    HaveEnough,
}

/// One needed item (`BuildingBuilderResource`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuilderResource {
    pub item: ItemKey,
    /// Still needed for the whole order.
    pub amount: u32,
    /// In the builder's inventory, hut and work stations.
    pub available: u32,
    /// In the player's inventory (for the window).
    pub player: u32,
    pub in_delivery: u32,
}

impl BuilderResource {
    pub fn new(item: ItemKey, amount: u32) -> Self {
        Self {
            item,
            amount,
            available: 0,
            player: 0,
            in_delivery: 0,
        }
    }

    /// `getAvailabilityStatus`.
    pub fn availability(&self) -> Availability {
        if self.amount > self.available {
            if self.player == 0 {
                if self.in_delivery > 0 {
                    return Availability::InDelivery;
                }
                return Availability::DontHave;
            }
            if self.player < self.amount - self.available {
                if self.in_delivery > 0 {
                    return Availability::InDelivery;
                }
                return Availability::NeedMore;
            }
            return Availability::HaveEnough;
        }
        Availability::NotNeeded
    }

    /// `getMissingFromPlayer`.
    pub fn missing_from_player(&self) -> i64 {
        i64::from(self.player) + i64::from(self.available) - i64::from(self.amount)
    }
}

/// `BuilderBucket`: items that fit into one trip.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Bucket {
    pub resources: Vec<(ItemKey, u32)>,
    pub total_stacks: u32,
}

impl Bucket {
    pub fn get(&self, item: &ItemKey) -> Option<u32> {
        self.resources.iter().find(|(k, _)| k == item).map(|x| x.1)
    }

    fn set(&mut self, item: &ItemKey, qty: u32) {
        match self.resources.iter_mut().find(|(k, _)| k == item) {
            Some(x) => x.1 = qty,
            None => self.resources.push((item.clone(), qty)),
        }
    }

    fn remove(&mut self, item: &ItemKey) {
        self.resources.retain(|(k, _)| k != item);
    }
}

/// `BuildingResourcesModule`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BuildingResources {
    /// In the order they were added (`LinkedHashMap`).
    pub needed: Vec<BuilderResource>,
    pub buckets: VecDeque<Bucket>,
    pub total_stages: i32,
    pub current_stage: i32,
}

fn stacks(amount: u32, max_stack: u32) -> u32 {
    amount.div_ceil(max_stack.max(1))
}

impl BuildingResources {
    pub fn get(&self, item: &ItemKey) -> Option<&BuilderResource> {
        self.needed.iter().find(|r| &r.item == item)
    }

    /// `addNeededResource`. `worker_slots` is the size of the worker's inventory; 9 slots stay
    /// free for tools and the like.
    pub fn add_needed(&mut self, item: &ItemKey, amount: u32, max_stack: u32, worker_slots: u32) {
        if amount == 0 {
            return;
        }
        match self.needed.iter_mut().find(|r| &r.item == item) {
            Some(r) => r.amount += amount,
            None => self.needed.push(BuilderResource::new(item.clone(), amount)),
        }
        let new_stacks = stacks(amount, max_stack);
        let max = worker_slots.saturating_sub(9);
        let last = self.buckets.pop_back();
        match last {
            Some(mut last) if last.total_stacks < max && last.total_stacks + new_stacks < max => {
                let current = last.get(item).unwrap_or(0);
                let before = stacks(current, max_stack);
                let after = stacks(current + amount, max_stack);
                last.total_stacks = last.total_stacks + after - before;
                last.set(item, current + amount);
                self.buckets.push_back(last);
            }
            last => {
                if let Some(last) = last {
                    self.buckets.push_back(last);
                }
                let mut b = Bucket {
                    total_stacks: new_stacks,
                    ..Bucket::default()
                };
                b.set(item, amount);
                self.buckets.push_back(b);
            }
        }
    }

    /// `getRequiredResources`: the bucket being worked on; none while clearing the site or
    /// before the builder started.
    pub fn required_bucket(&self, progress: Option<ProgressStage>) -> Option<&Bucket> {
        match progress {
            None | Some(ProgressStage::Clear) => None,
            Some(_) => self.buckets.front(),
        }
    }

    /// `reduceNeededResource`: the builder used `amount` of the item.
    pub fn reduce(&mut self, item: &ItemKey, amount: u32, progress: Option<ProgressStage>) {
        if self.required_bucket(progress).is_some() {
            let first = self.buckets.front_mut().expect("bucket");
            if let Some(q) = first.get(item) {
                if q > amount {
                    first.set(item, q - amount);
                } else {
                    first.remove(item);
                }
            }
            if first.resources.is_empty() {
                self.buckets.pop_front();
            }
        }
        if let Some(i) = self.needed.iter().position(|r| &r.item == item) {
            if self.needed[i].amount <= amount {
                self.needed.remove(i);
            } else {
                self.needed[i].amount -= amount;
            }
        }
    }

    /// `resetNeededResources`.
    pub fn reset(&mut self) {
        self.needed.clear();
        self.buckets.clear();
    }

    /// `requiresResourceForBuilding`.
    pub fn requires(&self, item: &ItemKey) -> bool {
        self.get(item).is_some()
    }

    /// `getNextBucket`: the one after the current, to fetch ahead.
    pub fn next_bucket(&self) -> Option<&Bucket> {
        self.buckets.get(1)
    }

    /// `nextStage`.
    pub fn next_stage(&mut self) {
        if self.current_stage + 1 > self.total_stages {
            self.total_stages += 1;
        }
        self.current_stage += 1;
    }

    /// `setTotalStages`.
    pub fn set_total_stages(&mut self, total: i32) {
        self.total_stages = total;
        self.current_stage = 0;
    }

    /// Sum of all needed items (`requestMaterialsState`).
    pub fn total_needed(&self) -> u32 {
        self.needed.iter().map(|r| r.amount).sum()
    }

    /// `checkOrRequestBucket`, without the request system: what to ask for. `in_building` and
    /// `in_worker` count an item in the hut and the worker's inventory; `requested` are items
    /// with an open request already. Each request is multiplied by `batch`
    /// (`getResourceBatchMultiplier`).
    pub fn missing(
        &self,
        bucket: &Bucket,
        in_building: &dyn Fn(&ItemKey) -> u32,
        in_worker: &dyn Fn(&ItemKey) -> u32,
        requested: &[ItemKey],
        batch: u32,
    ) -> Vec<(ItemKey, u32)> {
        let mut out = Vec::new();
        for (key, need) in &bucket.resources {
            if self.get(key).is_none() {
                continue;
            }
            let mut count = in_building(key);
            if count >= *need {
                continue;
            }
            count += in_worker(key);
            if count >= *need {
                continue;
            }
            if requested.contains(key) {
                continue;
            }
            out.push((key.clone(), (need - count) * batch));
        }
        out
    }

    /// `checkOrRequestBucket`: creates `Stack` requests (at least one item each) from the
    /// building `pos` for what the bucket still lacks. Returns the new request tokens.
    #[allow(clippy::too_many_arguments)]
    pub fn check_or_request_bucket(
        &self,
        bucket: Option<&Bucket>,
        rm: &mut RequestManager,
        w: &dyn RequestWorld,
        pos: BlockPos,
        in_building: &dyn Fn(&ItemKey) -> u32,
        in_worker: &dyn Fn(&ItemKey) -> u32,
        batch: u32,
    ) -> Vec<u64> {
        let Some(bucket) = bucket else {
            return Vec::new();
        };
        let requested: Vec<ItemKey> = rm
            .requests_of(pos)
            .filter(|r| r.state < RequestState::Completed)
            .filter_map(|r| match &r.request {
                Requestable::Stack { item, .. } => Some(item.clone()),
                _ => None,
            })
            .collect();
        self.missing(bucket, in_building, in_worker, &requested, batch)
            .into_iter()
            .map(|(item, count)| {
                rm.create_and_assign(
                    w,
                    Requester::Building(pos),
                    Requestable::Stack {
                        item,
                        match_nbt: true,
                        count,
                        min_count: 1,
                        building_ok: true,
                        minimum: false,
                    },
                )
            })
            .collect()
    }

    /// `buildingRequiresCertainAmountOfItem` for bucket items in the worker's inventory: how many
    /// of `count` items may be dumped, given what was already kept (`kept`, updated).
    pub fn dumpable(
        &self,
        bucket: Option<&Bucket>,
        item: &ItemKey,
        count: u32,
        kept: &mut Vec<(ItemKey, u32)>,
    ) -> Option<u32> {
        let keep = bucket?.get(item)?;
        if let Some(k) = kept.iter_mut().find(|(i, _)| i == item) {
            if k.1 >= keep {
                return Some(count);
            }
            let already = k.1;
            if keep >= already + count {
                k.1 = already + count;
                return Some(0);
            }
            k.1 = keep;
            // Java returns `qtyToKeep - kept - count` here, which is negative; the caller treats
            // a negative amount as "keep everything".
            return Some(0);
        }
        if keep >= count {
            kept.push((item.clone(), count));
            Some(0)
        } else {
            kept.push((item.clone(), keep));
            Some(count - keep)
        }
    }

    /// `serializeNBT` (the needed items themselves are recounted after loading).
    pub fn to_json(&self) -> Value {
        json!({"totalStages": self.total_stages, "currStage": self.current_stage})
    }

    pub fn read_json(&mut self, v: &Value) {
        let i = |k: &str| v.get(k).and_then(Value::as_i64).unwrap_or(0) as i32;
        self.current_stage = i("currStage");
        self.total_stages = i("totalStages");
    }
}

/// `BuildingMiner.getResourceBatchMultiplier`: a miner without a quarrier asks for four times as
/// much; every other builder asks for one bucket's worth.
pub fn batch_multiplier(is_miner: bool, has_quarrier: bool) -> u32 {
    if is_miner && !has_quarrier { 4 } else { 1 }
}

/// `requestMaterialsState`: once the count over the blueprint is complete (`items`, merged), the
/// needed items are set and the order remembers the largest total for its progress bar.
/// Removals need nothing; an already counted order is left alone.
pub fn request_materials(
    order: &mut WorkOrder,
    res: &mut BuildingResources,
    items: &[(ItemKey, u32)],
    max_stack: &dyn Fn(&ItemKey) -> u32,
    worker_slots: u32,
) {
    if order.requested || order.order_type == WorkOrderType::Remove {
        return;
    }
    res.reset();
    for (item, n) in items {
        res.add_needed(item, *n, max_stack(item), worker_slots);
    }
    order.requested = true;
    order.changed = true;
    let total = res.total_needed() as i32;
    if order.amount_of_resources == 0 || total > order.amount_of_resources {
        order.amount_of_resources = total;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn k(id: &str) -> ItemKey {
        ItemKey::new(id)
    }

    #[test]
    fn buckets_fit_the_inventory() {
        let mut r = BuildingResources::default();
        // 27 slots → 18 for materials. 10 stacks of planks, then 7 of stone: 17 < 18, same bucket.
        r.add_needed(&k("planks"), 640, 64, 27);
        r.add_needed(&k("stone"), 448, 64, 27);
        assert_eq!(r.buckets.len(), 1);
        assert_eq!(r.buckets[0].total_stacks, 17);
        // One more stack would reach 18: a new bucket.
        r.add_needed(&k("glass"), 10, 64, 27);
        assert_eq!(r.buckets.len(), 2);
        // Adding to an item in the last bucket counts only the extra stacks.
        r.add_needed(&k("glass"), 60, 64, 27);
        assert_eq!(r.buckets[1].get(&k("glass")), Some(70));
        assert_eq!(r.buckets[1].total_stacks, 2);
        // Doors stack to 16.
        r.add_needed(&k("door"), 17, 16, 27);
        assert_eq!(r.buckets[1].total_stacks, 4);
        assert_eq!(r.get(&k("glass")).unwrap().amount, 70);
        assert_eq!(r.total_needed(), 640 + 448 + 70 + 17);
        assert_eq!(r.next_bucket(), Some(&r.buckets[1]));
    }

    #[test]
    fn using_up_a_bucket() {
        let mut r = BuildingResources::default();
        r.add_needed(&k("planks"), 10, 64, 27);
        r.add_needed(&k("stone"), 5, 64, 27);
        // While clearing nothing is required yet.
        assert!(r.required_bucket(Some(ProgressStage::Clear)).is_none());
        let solid = Some(ProgressStage::BuildSolid);
        r.reduce(&k("planks"), 4, solid);
        assert_eq!(r.required_bucket(solid).unwrap().get(&k("planks")), Some(6));
        r.reduce(&k("planks"), 6, solid);
        assert!(!r.requires(&k("planks")));
        r.reduce(&k("stone"), 5, solid);
        assert!(r.buckets.is_empty() && r.needed.is_empty());
    }

    #[test]
    fn availability() {
        let mut x = BuilderResource::new(k("a"), 10);
        assert_eq!(x.availability(), Availability::DontHave);
        x.in_delivery = 3;
        assert_eq!(x.availability(), Availability::InDelivery);
        x.player = 4;
        x.available = 2;
        assert_eq!(x.availability(), Availability::InDelivery);
        x.in_delivery = 0;
        assert_eq!(x.availability(), Availability::NeedMore);
        x.player = 8;
        assert_eq!(x.availability(), Availability::HaveEnough);
        x.available = 10;
        assert_eq!(x.availability(), Availability::NotNeeded);
        assert_eq!(x.missing_from_player(), 8);
        let mut st = BuildingResources::default();
        st.next_stage();
        assert_eq!((st.current_stage, st.total_stages), (1, 1));
        st.set_total_stages(5);
        st.next_stage();
        assert_eq!((st.current_stage, st.total_stages), (1, 5));
        let mut back = BuildingResources::default();
        back.read_json(&st.to_json());
        assert_eq!(back, st);
    }

    #[test]
    fn requests_what_is_missing() {
        let mut r = BuildingResources::default();
        r.add_needed(&k("planks"), 40, 64, 27);
        r.add_needed(&k("stone"), 20, 64, 27);
        r.add_needed(&k("glass"), 8, 64, 27);
        let b = r.buckets[0].clone();
        let hut = |i: &ItemKey| if i.id == "planks" { 40 } else { 0 };
        let inv = |i: &ItemKey| if i.id == "stone" { 5 } else { 0 };
        // Planks are there, glass is already asked for; stone: 15 more, times 4 for a miner.
        let m = r.missing(&b, &hut, &inv, &[k("glass")], batch_multiplier(true, false));
        assert_eq!(m, vec![(k("stone"), 60)]);

        struct W;
        impl crate::requests::ItemInfo for W {
            fn in_tag(&self, _: &ItemKey, _: &str) -> bool {
                false
            }
            fn is_fuel(&self, _: &ItemKey) -> bool {
                false
            }
            fn nutrition(&self, _: &ItemKey) -> Option<i32> {
                None
            }
            fn is_cookable(&self, _: &ItemKey) -> bool {
                false
            }
            fn tool_level(&self, _: &ItemKey, _: &str) -> Option<i32> {
                None
            }
        }
        impl RequestWorld for W {
            fn items(&self) -> &dyn crate::requests::ItemInfo {
                self
            }
            fn building_stacks(&self, _: BlockPos) -> Vec<(ItemKey, u32)> {
                Vec::new()
            }
            fn warehouse_stacks(&self, _: BlockPos) -> Vec<(ItemKey, u32, BlockPos)> {
                Vec::new()
            }
            fn is_warehouse(&self, _: BlockPos) -> bool {
                false
            }
            fn has_couriers(&self, _: BlockPos) -> bool {
                false
            }
        }
        let mut rm = RequestManager::new([0, 64, 0]);
        let pos = [5, 64, 5];
        let t = r.check_or_request_bucket(Some(&b), &mut rm, &W, pos, &hut, &inv, 1);
        assert_eq!(t.len(), 2);
        assert!(matches!(
            rm.get(t[0]).unwrap().request,
            Requestable::Stack {
                count: 15,
                min_count: 1,
                ..
            }
        ));
        // Asked once: the next check does not ask again.
        assert!(
            r.check_or_request_bucket(Some(&b), &mut rm, &W, pos, &hut, &inv, 1)
                .is_empty()
        );
    }

    #[test]
    fn keeps_bucket_items_in_the_inventory() {
        let mut r = BuildingResources::default();
        r.add_needed(&k("planks"), 100, 64, 27);
        let b = r.buckets[0].clone();
        let mut kept = Vec::new();
        assert_eq!(r.dumpable(Some(&b), &k("planks"), 64, &mut kept), Some(0));
        assert_eq!(r.dumpable(Some(&b), &k("planks"), 64, &mut kept), Some(0));
        assert_eq!(r.dumpable(Some(&b), &k("planks"), 64, &mut kept), Some(64));
        assert_eq!(r.dumpable(Some(&b), &k("dirt"), 64, &mut kept), None);
    }

    #[test]
    fn materials_set_once() {
        use crate::buildings::{Building, BuildingManager};
        let b = Building::new(
            "minecolonies:residence",
            [1, 64, 1],
            "P",
            "x/residence1.blueprint",
        );
        let mut o = WorkOrder::for_building(WorkOrderType::Build, &b, &BuildingManager::default());
        let mut r = BuildingResources::default();
        let items = vec![(k("planks"), 100), (k("door"), 2)];
        request_materials(
            &mut o,
            &mut r,
            &items,
            &|i| if i.id == "door" { 16 } else { 64 },
            27,
        );
        assert!(o.requested);
        assert_eq!(o.amount_of_resources, 102);
        r.reduce(&k("planks"), 50, Some(ProgressStage::BuildSolid));
        request_materials(&mut o, &mut r, &items, &|_| 64, 27);
        assert_eq!(r.total_needed(), 52);
    }
}
