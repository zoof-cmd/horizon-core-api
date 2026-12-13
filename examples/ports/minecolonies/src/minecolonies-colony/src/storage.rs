//! Storage and per-building module state: racks (`TileEntityRack`), the warehouse's storage
//! upgrade (`WarehouseModule`), minimum stock (`MinimumStockModule`), item lists
//! (`ItemListModule`) and settings (`SettingsModule` with its setting types).

use std::collections::BTreeMap;

use serde_json::{Value, json};

use crate::buildings::BuildingRegistry;

/// An item kind: id plus optional NBT/components text (`ItemStorage` without count).
#[derive(
    Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub struct ItemKey {
    pub id: String,
    pub nbt: Option<String>,
}

impl ItemKey {
    pub fn new(id: &str) -> Self {
        Self {
            id: id.to_owned(),
            nbt: None,
        }
    }

    fn to_json(&self) -> Value {
        match &self.nbt {
            Some(n) => json!({"id": self.id, "tag": n}),
            None => json!({"id": self.id}),
        }
    }

    fn from_json(v: &Value) -> Option<Self> {
        Some(Self {
            id: v.get("id")?.as_str()?.to_owned(),
            nbt: v.get("tag").and_then(Value::as_str).map(str::to_owned),
        })
    }
}

/// `Constants.DEFAULT_SIZE` and `SLOT_PER_LINE`: a rack has 27 slots plus 9 per upgrade.
pub const RACK_DEFAULT_SIZE: usize = 27;
pub const SLOT_PER_LINE: usize = 9;
/// `BuildingWareHouse.MAX_STORAGE_UPGRADE`.
pub const MAX_STORAGE_UPGRADE: u32 = 3;

/// A container of item slots (a rack, a chest).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Container {
    pub slots: Vec<Option<(ItemKey, u32)>>,
}

impl Container {
    pub fn new(size: usize) -> Self {
        Self {
            slots: vec![None; size],
        }
    }

    pub fn rack(upgrades: u32) -> Self {
        Self::new(RACK_DEFAULT_SIZE + upgrades as usize * SLOT_PER_LINE)
    }

    /// `upgradeRackSize`: one more line, contents kept.
    pub fn upgrade(&mut self) {
        self.slots.resize(self.slots.len() + SLOT_PER_LINE, None);
    }

    pub fn count(&self, pred: &dyn Fn(&ItemKey) -> bool) -> u32 {
        self.slots
            .iter()
            .flatten()
            .filter(|(k, _)| pred(k))
            .map(|(_, n)| n)
            .sum()
    }

    /// Contents by item (`getAllContent`).
    pub fn content(&self) -> BTreeMap<ItemKey, u32> {
        let mut m = BTreeMap::new();
        for (k, n) in self.slots.iter().flatten() {
            *m.entry(k.clone()).or_default() += n;
        }
        m
    }

    pub fn free_slots(&self) -> usize {
        self.slots.iter().filter(|s| s.is_none()).count()
    }

    /// Inserts like `InventoryUtils.addItemStackToItemHandlerWithResult`: tops up matching
    /// stacks first, then fills empty slots. Returns what did not fit.
    pub fn insert(&mut self, key: &ItemKey, mut count: u32, max_stack: u32) -> u32 {
        for (k, n) in self.slots.iter_mut().flatten() {
            if count == 0 {
                return 0;
            }
            if k == key && *n < max_stack {
                let add = (max_stack - *n).min(count);
                *n += add;
                count -= add;
            }
        }
        for s in self.slots.iter_mut().filter(|s| s.is_none()) {
            if count == 0 {
                break;
            }
            let add = max_stack.min(count);
            *s = Some((key.clone(), add));
            count -= add;
        }
        count
    }

    /// Takes up to `count` matching items, from the first slots on.
    pub fn extract(
        &mut self,
        pred: &dyn Fn(&ItemKey) -> bool,
        mut count: u32,
    ) -> Vec<(ItemKey, u32)> {
        let mut out: Vec<(ItemKey, u32)> = Vec::new();
        for s in &mut self.slots {
            if count == 0 {
                break;
            }
            let Some((k, n)) = s else { continue };
            if !pred(k) {
                continue;
            }
            let take = (*n).min(count);
            *n -= take;
            count -= take;
            match out.iter_mut().find(|(o, _)| o == k) {
                Some((_, m)) => *m += take,
                None => out.push((k.clone(), take)),
            }
            if *n == 0 {
                *s = None;
            }
        }
        out
    }

    pub fn to_json(&self) -> Value {
        let items: Vec<Value> = self
            .slots
            .iter()
            .enumerate()
            .filter_map(|(i, s)| {
                s.as_ref()
                    .map(|(k, n)| json!({"Slot": i, "item": k.to_json(), "Count": n}))
            })
            .collect();
        json!({"size": self.slots.len(), "items": items})
    }

    pub fn from_json(v: &Value) -> Self {
        let size = v
            .get("size")
            .and_then(Value::as_u64)
            .unwrap_or(RACK_DEFAULT_SIZE as u64) as usize;
        let mut c = Self::new(size);
        for e in v
            .get("items")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let slot = e.get("Slot").and_then(Value::as_u64).unwrap_or(u64::MAX) as usize;
            let (Some(k), Some(n)) = (
                e.get("item").and_then(ItemKey::from_json),
                e.get("Count").and_then(Value::as_u64),
            ) else {
                continue;
            };
            if slot < size && n > 0 {
                c.slots[slot] = Some((k, n as u32));
            }
        }
        c
    }
}

/// `MinimumStockModule.STOCK_PER_LEVEL`.
pub const STOCK_PER_LEVEL: u32 = 5;

/// What a minimum-stock entry needs this colony tick.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StockAction {
    /// Ask for this many (at most one stack).
    Request(u32),
    /// The open request is no longer needed.
    Cancel,
    None,
}

/// `MinimumStockModule`: items the building keeps in stacks.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MinimumStock {
    /// Item → number of stacks.
    pub stock: BTreeMap<ItemKey, u32>,
}

impl MinimumStock {
    /// `minimumStockSize`: 5 entries per building level, raised by the `MINIMUM_STOCK` effect.
    pub fn capacity(level: i32, research: f64) -> usize {
        (f64::from(level) * f64::from(STOCK_PER_LEVEL) * (1.0 + research)) as usize
    }

    /// `addMinimumStock`: a new entry only while there is room; existing entries update.
    pub fn add(&mut self, key: ItemKey, stacks: u32, level: i32, research: f64) -> bool {
        if self.stock.contains_key(&key) || self.stock.len() < Self::capacity(level, research) {
            self.stock.insert(key, stacks);
            true
        } else {
            false
        }
    }

    /// `removeMinimumStock` (the caller cancels a matching open request).
    pub fn remove(&mut self, key: &ItemKey) {
        self.stock.remove(key);
    }

    /// `onColonyTick` for one entry: `count` is what the building holds (`hasBuildingEnoughElseCount`),
    /// `has_request` whether a matching request is open. With the `MIN_ORDER` effect requests
    /// wait until a quarter of the target is missing.
    pub fn action(
        stacks: u32,
        max_stack: u32,
        count: u32,
        has_request: bool,
        min_order: bool,
    ) -> StockAction {
        let target = (stacks * max_stack) as i64;
        let delta = target - i64::from(count);
        let threshold = if min_order { target / 4 } else { 0 };
        if delta > threshold {
            if has_request {
                StockAction::None
            } else {
                StockAction::Request(delta.min(i64::from(max_stack)) as u32)
            }
        } else if has_request && delta <= 0 {
            StockAction::Cancel
        } else {
            StockAction::None
        }
    }
}

/// `ItemListModule`: an allow-list of items (fuel, compostables, saplings, ...).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemList {
    pub id: String,
    pub items: Vec<ItemKey>,
    pub defaults: Vec<ItemKey>,
}

impl ItemList {
    pub fn add(&mut self, k: ItemKey) {
        if !self.items.contains(&k) {
            self.items.push(k);
        }
    }

    pub fn remove(&mut self, k: &ItemKey) {
        self.items.retain(|x| x != k);
    }

    pub fn contains(&self, k: &ItemKey) -> bool {
        self.items.contains(k)
    }

    pub fn reset(&mut self) {
        self.items = self.defaults.clone();
    }
}

/// A building setting (`ISetting` implementations).
#[derive(Debug, Clone, PartialEq)]
pub enum Setting {
    Bool(bool),
    Int(i64),
    /// A choice from a list (`StringSetting` and its subclasses).
    Choice {
        options: Vec<String>,
        current: usize,
    },
    Block(String),
}

impl Setting {
    fn from_def(v: &Value) -> Option<Self> {
        if let Some(b) = v.get("bool").and_then(Value::as_bool) {
            return Some(Self::Bool(b));
        }
        if let Some(i) = v.get("int").and_then(Value::as_i64) {
            return Some(Self::Int(i));
        }
        if let Some(b) = v.get("block").and_then(Value::as_str) {
            return Some(Self::Block(b.to_owned()));
        }
        let options = v
            .get("options")?
            .as_array()?
            .iter()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect();
        Some(Self::Choice {
            options,
            current: v.get("current").and_then(Value::as_u64).unwrap_or(0) as usize,
        })
    }

    /// The chosen option of a choice setting.
    pub fn choice(&self) -> Option<&str> {
        match self {
            Self::Choice { options, current } => options.get(*current).map(String::as_str),
            _ => None,
        }
    }

    /// `StringSetting.trigger`: next option, wrapping around.
    pub fn next_choice(&mut self) {
        if let Self::Choice { options, current } = self
            && !options.is_empty()
        {
            *current = (*current + 1) % options.len();
        }
    }

    fn to_json(&self) -> Value {
        match self {
            Self::Bool(b) => json!({"bool": b}),
            Self::Int(i) => json!({"int": i}),
            Self::Block(b) => json!({"block": b}),
            Self::Choice { options, current } => json!({"options": options, "current": current}),
        }
    }
}

/// The state of a building's modules that persists.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ModuleStates {
    /// Setting key (e.g. `minecolonies:recipemode`) → value, across all settings modules.
    pub settings: BTreeMap<String, Setting>,
    /// List id (e.g. `fuel`) → list.
    pub item_lists: BTreeMap<String, ItemList>,
    pub minimum_stock: Option<MinimumStock>,
    /// Warehouse storage upgrade, when the building has the warehouse module.
    pub storage_upgrade: Option<u32>,
}

impl ModuleStates {
    /// Default state for a building type's modules.
    pub fn for_type(reg: &BuildingRegistry, type_id: &str, raw: &Value) -> Self {
        let mut s = Self::default();
        let Some(t) = reg.get(type_id) else { return s };
        for key in &t.modules {
            if key == "min_stock" {
                s.minimum_stock = Some(MinimumStock::default());
            }
            if key == "warehouse_options" {
                s.storage_upgrade = Some(0);
            }
            let Some(def) = raw_module(raw, key) else {
                continue;
            };
            for st in def
                .get("settings")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                if let (Some(k), Some(v)) =
                    (st.get("key").and_then(Value::as_str), Setting::from_def(st))
                {
                    s.settings.insert(k.to_owned(), v);
                }
            }
            if let Some(id) = def.get("list_id").and_then(Value::as_str) {
                let defaults: Vec<ItemKey> = def
                    .get("list_default")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                    .map(ItemKey::new)
                    .collect();
                s.item_lists.insert(
                    id.to_owned(),
                    ItemList {
                        id: id.to_owned(),
                        items: defaults.clone(),
                        defaults,
                    },
                );
            }
        }
        s
    }

    pub fn setting(&self, key: &str) -> Option<&Setting> {
        self.settings.get(key)
    }

    pub fn to_json(&self) -> Value {
        let mut o = json!({
            "settings": self.settings.iter().map(|(k, v)| (k.clone(), v.to_json())).collect::<serde_json::Map<_, _>>(),
            "itemlists": self.item_lists.iter().map(|(k, l)| (k.clone(), Value::Array(l.items.iter().map(ItemKey::to_json).collect()))).collect::<serde_json::Map<_, _>>(),
        });
        if let Some(m) = &self.minimum_stock {
            o["minstock"] = m
                .stock
                .iter()
                .map(|(k, n)| json!({"item": k.to_json(), "quantity": n}))
                .collect();
        }
        if let Some(u) = self.storage_upgrade {
            o["tagStorage"] = json!(u);
        }
        o
    }

    /// Restores saved values over the defaults; settings keep their type and option list from
    /// the defaults when the saved value matches it.
    pub fn read_json(&mut self, v: &Value) {
        for (k, sv) in v
            .get("settings")
            .and_then(Value::as_object)
            .into_iter()
            .flatten()
        {
            let Some(saved) = Setting::from_def(sv) else {
                continue;
            };
            match (self.settings.get_mut(k), saved) {
                (
                    Some(Setting::Choice { options, current }),
                    Setting::Choice {
                        options: o2,
                        current: c2,
                    },
                ) => {
                    if let Some(i) = o2
                        .get(c2)
                        .and_then(|name| options.iter().position(|x| x == name))
                    {
                        *current = i;
                    }
                }
                (Some(cur), saved)
                    if std::mem::discriminant(cur) == std::mem::discriminant(&saved) =>
                {
                    *cur = saved
                }
                _ => {}
            }
        }
        for (k, items) in v
            .get("itemlists")
            .and_then(Value::as_object)
            .into_iter()
            .flatten()
        {
            if let Some(l) = self.item_lists.get_mut(k) {
                l.items = items
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(ItemKey::from_json)
                    .collect();
            }
        }
        if let (Some(m), Some(list)) = (
            &mut self.minimum_stock,
            v.get("minstock").and_then(Value::as_array),
        ) {
            m.stock = list
                .iter()
                .filter_map(|e| {
                    Some((
                        ItemKey::from_json(e.get("item")?)?,
                        e.get("quantity")?.as_u64()? as u32,
                    ))
                })
                .collect();
        }
        if let (Some(u), Some(saved)) = (
            &mut self.storage_upgrade,
            v.get("tagStorage").and_then(Value::as_u64),
        ) {
            *u = saved as u32;
        }
    }
}

fn raw_module<'a>(raw: &'a Value, key: &str) -> Option<&'a Value> {
    raw.get("modules")?
        .as_array()?
        .iter()
        .find(|m| m.get("key").and_then(Value::as_str) == Some(key))
}

/// The raw registry JSON, for module defaults.
pub fn minecolonies_raw() -> &'static Value {
    static R: std::sync::OnceLock<Value> = std::sync::OnceLock::new();
    R.get_or_init(|| {
        serde_json::from_str(crate::buildings_json::BUILDINGS).expect("buildings.json")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rack() {
        let mut r = Container::rack(0);
        assert_eq!(r.slots.len(), 27);
        let stone = ItemKey::new("minecraft:stone");
        assert_eq!(r.insert(&stone, 100, 64), 0);
        assert_eq!(r.free_slots(), 25);
        assert_eq!(r.insert(&stone, 30, 64), 0);
        assert_eq!(r.count(&|k| k == &stone), 130);
        assert_eq!(r.extract(&|k| k == &stone, 70), vec![(stone.clone(), 70)]);
        assert_eq!(r.count(&|_| true), 60);
        r.upgrade();
        assert_eq!(r.slots.len(), 36);
        let full = r.insert(&ItemKey::new("minecraft:dirt"), 64 * 40, 64);
        assert_eq!(full, 64 * 40 - 64 * 34);
        assert_eq!(Container::from_json(&r.to_json()), r);
    }

    #[test]
    fn minimum_stock() {
        let mut m = MinimumStock::default();
        for i in 0..5 {
            assert!(m.add(ItemKey::new(&format!("minecraft:i{i}")), 2, 1, 0.0));
        }
        assert!(!m.add(ItemKey::new("minecraft:extra"), 1, 1, 0.0));
        assert!(m.add(ItemKey::new("minecraft:i0"), 3, 1, 0.0));
        assert_eq!(MinimumStock::capacity(2, 0.5), 15);
        assert_eq!(
            MinimumStock::action(2, 64, 0, false, false),
            StockAction::Request(64)
        );
        assert_eq!(
            MinimumStock::action(2, 64, 100, false, false),
            StockAction::Request(28)
        );
        assert_eq!(
            MinimumStock::action(2, 64, 100, false, true),
            StockAction::None
        );
        assert_eq!(
            MinimumStock::action(2, 64, 128, true, false),
            StockAction::Cancel
        );
        assert_eq!(
            MinimumStock::action(2, 64, 10, true, false),
            StockAction::None
        );
    }

    #[test]
    fn module_defaults_and_save() {
        let reg = BuildingRegistry::minecolonies();
        let raw = minecolonies_raw();
        let mut b = ModuleStates::for_type(reg, "minecolonies:builder", raw);
        assert_eq!(
            b.setting("minecolonies:useshears"),
            Some(&Setting::Bool(false))
        );
        assert_eq!(
            b.setting("minecolonies:fillblock"),
            Some(&Setting::Block("minecraft:dirt".into()))
        );
        assert_eq!(
            b.setting("minecolonies:buildmode").unwrap().choice(),
            Some("default")
        );
        assert!(b.minimum_stock.is_some());
        b.settings
            .get_mut("minecolonies:mode")
            .unwrap()
            .next_choice();
        b.minimum_stock
            .as_mut()
            .unwrap()
            .add(ItemKey::new("minecraft:torch"), 1, 1, 0.0);
        let mut loaded = ModuleStates::for_type(reg, "minecolonies:builder", raw);
        loaded.read_json(&b.to_json());
        assert_eq!(loaded, b);

        let cook = ModuleStates::for_type(reg, "minecolonies:cook", raw);
        assert!(cook.item_lists["fuel"].contains(&ItemKey::new("minecraft:coal")));
        let wh = ModuleStates::for_type(reg, "minecolonies:warehouse", raw);
        assert_eq!(wh.storage_upgrade, Some(0));
    }
}
