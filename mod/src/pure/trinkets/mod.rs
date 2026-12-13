//! Game-free slot definitions for an eventual Horizon mod-inventory adapter.
//!
//! Rules are independently implemented from Trinkets `data/SlotLoader.java`
//! (`SlotLoader.SlotData`, `GroupData`), `data/EntitySlotLoader.java`, and Curios
//! `impl/CuriosCodecs.java`, `common/slot/SlotType.java` (`SlotType.Builder`),
//! `common/data/CuriosSlotResources.java`. Inputs are applied in caller-supplied
//! pack order; unlike the upstream loaders, arbitrary input namespaces are accepted.
//! This module does not invoke predicates, resolve registries or modify inventories.
//! Trinkets `SlotLoader.SlotData.read`: scalar overrides, maximum amount unless
//! replaced, predicate-set union (replace clears only a nonempty supplied list).
//! Curios `SlotType.Builder.apply`: minimum order; maximum set size plus additive
//! and subtractive modifiers; replace resets the affected fields. Entity assignment
//! uses `EntitySlotLoader.prepare` and `CuriosSlotResources.populateData`.
//!
//! Not implemented: predicate evaluation, per-item drop overrides/enchantments,
//! entity registry and tag lookup, Curios inline entity slot objects and conditions,
//! config, GUI/cosmetic fields, Trinkets tooltip predicates and group slot_id.
//! Curios inline objects and conditions are rejected rather than silently applied.
//! Icon strings are retained as supplied; the future adapter must translate them to
//! host sprite identifiers. Ordering within equal upstream priorities is deterministic
//! here and need not match upstream hash-map iteration.
//!
//! IDs are `group/slot`; the future host adapter must add a namespace. Curios slots
//! live under the synthetic `curios/` group, avoiding collisions with Trinkets.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use super::bedrock::json::{self, Value};

/// Source format; affects merging and tag interpretation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Format { Trinkets, Curios }

/// Namespaced attachment key; public slot IDs remain unchanged.
pub fn storage_key(format: Format, slot: &str, index: usize) -> String {
    match format {
        Format::Curios => format!("{slot}:{index}"),
        Format::Trinkets => format!("trinkets/{slot}:{index}"),
    }
}

/// Death removal is not vetoable; publish only after the storage write succeeds.
pub fn death_change<H, E>(host: &mut H, commit: impl FnOnce(&mut H) -> Result<(), E>,
    unequip: impl FnOnce(&mut H), changed: impl FnOnce(&mut H)) -> Result<(), E> {
    commit(host)?;
    unequip(host);
    changed(host);
    Ok(())
}

/// Slot drop policy; KEEP/DROP/DESTROY correspond to explicit policy decisions.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DropRule { Keep, Drop, Destroy, #[default] Default }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DropAction { Keep, Drop, Destroy }

/// Keep validation outside the transaction and publish only after a successful commit.
pub fn change<H, E>(host: &mut H, allow: impl FnOnce(&mut H) -> bool,
    commit: impl FnOnce(&mut H) -> Result<(), E>, publish: impl FnOnce(&mut H)) -> Result<bool, E> {
    if !allow(host) { return Ok(false); }
    commit(host)?;
    publish(host);
    Ok(true)
}
impl DropRule {
    /// The simple slot-level decision. Curios `CuriosCommonEvents.handleDrops`
    /// and Trinkets `TrinketEnums.DropRule`: explicit rules override keepInventory;
    /// enchantments and item-level overrides are intentionally outside this model.
    pub fn resolve(self, keep_inventory: bool) -> DropAction {
        match self {
            Self::Keep => DropAction::Keep,
            Self::Drop => DropAction::Drop,
            Self::Destroy => DropAction::Destroy,
            Self::Default if keep_inventory => DropAction::Keep,
            Self::Default => DropAction::Drop,
        }
    }
}

/// A host-independent `ModInventorySlot`-like value plus retained policy metadata.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Slot {
    pub id: String,
    pub format: Format,
    pub count: u32,
    pub order: i32,
    pub icon: Option<String>,
    pub quick_move: Vec<String>,
    pub validators: Vec<String>,
    pub drop_rule: DropRule,
}

#[derive(Clone, Debug, Default)]
struct Builder {
    amount: Option<i32>, amount_mod: i32, order: Option<i32>, icon: Option<String>,
    quick: BTreeSet<String>, validators: BTreeSet<String>, drop: DropRule,
}

/// Parsed data, merged in the order `load` is called (low-priority packs first).
#[derive(Clone, Debug, Default)]
pub struct Definitions {
    slots: BTreeMap<(Format, String), Builder>,
    groups: BTreeMap<String, i32>,
    entities: BTreeMap<(Format, String), BTreeSet<String>>,
}

/// An invalid or unsupported resource, including the original input path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error { pub path: String, pub message: String }
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "{}: {}", self.path, self.message) }
}
impl std::error::Error for Error {}

type Fields = Vec<(String, Value)>;
fn field<'a>(o: &'a Fields, name: &str) -> Option<&'a Value> { o.iter().rev().find(|(k, _)| k == name).map(|(_, v)| v) }
fn boolean(o: &Fields, k: &str) -> Result<bool, String> {
    match field(o, k) { None => Ok(false), Some(Value::Bool(v)) => Ok(*v), _ => Err(format!("{k}: expected boolean")) }
}
fn number(o: &Fields, k: &str) -> Result<Option<i32>, String> {
    match field(o, k) {
        None => Ok(None), Some(Value::Number(v)) if v.is_finite() && v.fract() == 0.0 && *v >= i32::MIN as f64 && *v <= i32::MAX as f64 => Ok(Some(*v as i32)),
        _ => Err(format!("{k}: expected 32-bit integer")),
    }
}
fn string<'a>(o: &'a Fields, k: &str) -> Result<Option<&'a str>, String> {
    match field(o, k) { None => Ok(None), Some(Value::String(s)) => Ok(Some(s)), _ => Err(format!("{k}: expected string")) }
}
fn strings(o: &Fields, k: &str) -> Result<Option<Vec<String>>, String> {
    match field(o, k) {
        None => Ok(None), Some(Value::Array(v)) => v.iter().map(|v| match v { Value::String(s) => Ok(s.clone()), _ => Err(format!("{k}: expected string array")) }).collect::<Result<Vec<_>, _>>().map(Some),
        _ => Err(format!("{k}: expected array")),
    }
}
fn valid_component(s: &str) -> bool { !s.is_empty() && s.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || b"_.-".contains(&c)) }
fn slot_id(s: &str) -> bool { let mut parts = s.split('/'); matches!((parts.next(), parts.next(), parts.next()), (Some(a), Some(b), None) if valid_component(a) && valid_component(b)) }
fn merge_set(target: &mut BTreeSet<String>, list: Option<Vec<String>>, clear: bool) {
    if let Some(list) = list { if clear { target.clear(); } target.extend(list); }
}

impl Definitions {
    /// Apply one JSON file atomically. Resource path includes `data/<namespace>/`.
    /// Unknown paths and unsupported entities' inline objects return a path-bearing error.
    pub fn load(&mut self, path: &str, text: &str) -> Result<(), Error> {
        let mut next = self.clone();
        next.load_inner(path, text).map_err(|message| Error { path: path.to_owned(), message })?;
        *self = next;
        Ok(())
    }
    fn load_inner(&mut self, path: &str, text: &str) -> Result<(), String> {
        let parts: Vec<_> = path.split('/').collect();
        if parts.len() < 4 || parts[0] != "data" || !valid_component(parts[1]) || !path.ends_with(".json") { return Err("unknown resource path".into()); }
        let Value::Object(o) = json::parse(text).map_err(|e| e.to_string())? else { return Err("expected JSON object".into()); };
        let rest = parts[2..].strip_prefix(&["trinkets"]).unwrap_or(&parts[2..]);
        match rest {
            ["slots", group, file] if valid_component(group) => {
                let name = file.strip_suffix(".json").ok_or("expected .json")?;
                if !valid_component(name) { return Err("invalid slot name".into()); }
                if name == "group" { if let Some(order) = number(&o, "order")? { self.groups.insert((*group).to_owned(), order); } return Ok(()); }
                self.read_slot(Format::Trinkets, format!("{group}/{name}"), &o)
            }
            ["curios", "slots", file] => {
                let name = file.strip_suffix(".json").ok_or("expected .json")?;
                if !valid_component(name) { return Err("invalid slot name".into()); }
                self.read_slot(Format::Curios, format!("curios/{name}"), &o)
            }
            ["entities", file] if valid_component(file.strip_suffix(".json").unwrap_or("")) => self.read_entities(Format::Trinkets, &o),
            ["curios", "entities", file] if valid_component(file.strip_suffix(".json").unwrap_or("")) => self.read_entities(Format::Curios, &o),
            _ => Err("unknown resource path".into()),
        }
    }
    fn read_slot(&mut self, format: Format, id: String, o: &Fields) -> Result<(), String> {
        if field(o, "neoforge:conditions").is_some() { return Err("conditional Curios data needs a game condition evaluator".into()); }
        let replace = boolean(o, "replace")?;
        let order = number(o, "order")?;
        let amount = number(o, if format == Format::Trinkets { "amount" } else { "size" })?;
        if amount.is_some_and(|n| n < 0) { return Err("negative slot count".into()); }
        let icon = string(o, "icon")?.map(str::to_owned);
        let operation = string(o, "operation")?.unwrap_or("set").to_ascii_lowercase();
        let quick = strings(o, "quick_move_predicates")?;
        let validators = strings(o, if format == Format::Trinkets { "validator_predicates" } else { "validators" })?;
        let drop = string(o, "drop_rule")?.map(parse_drop).transpose()?;
        let assigned = if format == Format::Curios { strings(o, "entities")? } else { None };
        let b = self.slots.entry((format, id.clone())).or_default();
        if let Some(order) = order { b.order = Some(if format == Format::Curios && !replace { b.order.map_or(order, |v| v.min(order)) } else { order }); }
        if format == Format::Trinkets {
            if let Some(n) = amount { b.amount = Some(if replace { n } else { b.amount.map_or(n, |v| v.max(n)) }); }
            let clear_quick = replace && quick.as_ref().is_some_and(|v| !v.is_empty());
            let clear_validators = replace && validators.as_ref().is_some_and(|v| !v.is_empty());
            merge_set(&mut b.quick, quick, clear_quick);
            merge_set(&mut b.validators, validators, clear_validators);
        } else {
            let n = amount.unwrap_or(1);
            match operation.as_str() {
                "set" => { b.amount = Some(if replace { n } else { b.amount.map_or(n, |v| v.max(n)) }); if replace { b.amount_mod = 0; } },
                "add" | "remove" => { let delta = if operation == "add" { n } else { -n }; b.amount_mod = if replace { delta } else { b.amount_mod.checked_add(delta).ok_or("slot count overflow")? }; },
                _ => return Err("unknown Curios size operation".into()),
            }
            if validators.is_none() && !replace { b.validators.insert("curios:tag".into()); }
            merge_set(&mut b.validators, validators, replace);
        }
        if let Some(icon) = icon { b.icon = Some(icon); }
        if let Some(drop) = drop { b.drop = drop; }
        if let Some(entities) = assigned { for entity in entities { self.entities.entry((format, entity)).or_default().insert(id.clone()); } }
        Ok(())
    }
    fn read_entities(&mut self, format: Format, o: &Fields) -> Result<(), String> {
        if field(o, "neoforge:conditions").is_some() { return Err("conditional Curios data needs a game condition evaluator".into()); }
        let replace = boolean(o, "replace")?;
        let entities = strings(o, "entities")?.unwrap_or_default();
        let slots = strings(o, "slots")?.unwrap_or_default();
        let mut ids = BTreeSet::new();
        for slot in slots {
            let id = if format == Format::Curios && valid_component(&slot) { format!("curios/{slot}") } else { slot };
            if !slot_id(&id) { return Err(format!("invalid slot assignment {id}")); }
            ids.insert(id);
        }
        // Curios entity entries naming a missing slot create its default builder.
        if format == Format::Curios {
            for id in &ids { self.slots.entry((format, id.clone())).or_insert_with(|| Builder { validators: BTreeSet::from(["curios:tag".into()]), ..Builder::default() }); }
        }
        // Trinkets ignores an assignment with no slots, including replace.
        if format == Format::Trinkets && ids.is_empty() { return Ok(()); }
        for entity in entities {
            let assigned = self.entities.entry((format, entity)).or_default();
            if replace { assigned.clear(); }
            assigned.extend(ids.iter().cloned());
        }
        Ok(())
    }
    /// Resolve direct entity IDs. Unknown entity tags are deliberately not guessed;
    /// use `slots_for_with_tags` when the caller has resolved them.
    pub fn slots_for(&self, entity: &str) -> Vec<Slot> { self.slots_for_with_tags(entity, &[]) }
    pub fn entity_tags(&self) -> impl Iterator<Item = &str> {
        self.entities.keys().filter_map(|(_, id)| id.strip_prefix('#'))
    }
    /// Include resolved entity-type tags, supplied without a leading `#`.
    pub fn slots_for_with_tags(&self, entity: &str, tags: &[&str]) -> Vec<Slot> {
        let mut result = Vec::new();
        for ((format, id), b) in &self.slots {
            let assigned = self.entities.get(&(*format, entity.to_owned())).is_some_and(|s| s.contains(id)) || tags.iter().any(|tag| self.entities.get(&(*format, format!("#{tag}"))).is_some_and(|s| s.contains(id)));
            if !assigned { continue; }
            let count = i64::from(b.amount.unwrap_or(1)) + i64::from(b.amount_mod);
            let mut validators = b.validators.iter().cloned().collect::<Vec<_>>();
            if validators.is_empty() && *format == Format::Trinkets { validators.push("trinkets:tag".into()); }
            let mut quick_move = b.quick.iter().cloned().collect::<Vec<_>>();
            if quick_move.is_empty() && *format == Format::Trinkets { quick_move.push("trinkets:all".into()); }
            result.push(Slot { id: id.clone(), format: *format, count: count.clamp(0, i64::from(u32::MAX)) as u32, order: b.order.unwrap_or(if *format == Format::Curios { 1000 } else { 0 }), icon: b.icon.clone(), quick_move, validators, drop_rule: b.drop });
        }
        result.sort_by(|a, b| {
            let ga = a.id.split('/').next().unwrap_or(""); let gb = b.id.split('/').next().unwrap_or("");
            self.groups.get(ga).copied().unwrap_or(0).cmp(&self.groups.get(gb).copied().unwrap_or(0)).then_with(|| ga.cmp(gb)).then_with(|| a.order.cmp(&b.order)).then_with(|| a.id.cmp(&b.id)).then_with(|| a.format.cmp(&b.format))
        });
        result
    }
}
fn parse_drop(s: &str) -> Result<DropRule, String> {
    match s.to_ascii_uppercase().as_str() {
        "KEEP" | "ALWAYS_KEEP" => Ok(DropRule::Keep), "DROP" | "ALWAYS_DROP" => Ok(DropRule::Drop),
        "DESTROY" => Ok(DropRule::Destroy), "DEFAULT" => Ok(DropRule::Default), _ => Err(format!("unknown drop rule {s}")),
    }
}

/// Built-in tag-only check, not a replacement for custom validator predicates.
/// Trinkets `api/TrinketsApi.java` registers `trinkets:tag`; Curios
/// `api/common/slot/SlotTypePredicate.java` supplies its tag predicate.
/// The generic `curios:curio` tag is accepted as an explicit compatibility extension.
pub fn may_place(slot: &str, tags: &[&str]) -> bool {
    let Some((group, name)) = slot.split_once('/') else { return false; };
    if !valid_component(group) || !valid_component(name) { return false; }
    if group == "curios" { tags.iter().any(|tag| *tag == format!("curios:{name}") || *tag == "curios:curio") }
    else { tags.iter().any(|tag| *tag == format!("trinkets:{slot}")) }
}
