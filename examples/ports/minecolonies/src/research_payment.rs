//! Atomic allocation for overlapping research cost alternatives.
use std::collections::VecDeque;
use minecolonies_research::Cost;
use mod_api::{ComponentId, Identifier, ItemResource, ResourceHandler, ServerHost, Tag};

fn enchanted(value: Option<Tag>) -> bool {
    match value {
        None => false,
        Some(Tag::Compound(data)) => match data.get(&"levels".into()) {
            Some(Tag::Compound(levels)) => !levels.is_empty(),
            None => !data.is_empty(),
            _ => true,
        },
        _ => true,
    }
}

/// Snapshot and reserve matching slots. No inventory is changed by this call.
pub(crate) fn plan(
    host: &mut dyn ServerHost,
    inventory: &dyn ResourceHandler<ItemResource>,
    costs: &[Cost],
) -> Result<Option<Vec<(usize, ItemResource, u32)>>, String> {
    let custom_name = ComponentId::new("minecraft:custom_name").ok_or("invalid custom name component")?;
    let enchantments = ComponentId::new("minecraft:enchantments").ok_or("invalid enchantments component")?;
    let mut slots = Vec::new();
    for index in 0..inventory.size(host) {
        if let Some(resource) = inventory.resource(host, index) {
            let amount = inventory.amount(host, index);
            if amount > 0
                && resource.value(host, &custom_name).is_none()
                && !enchanted(resource.value(host, &enchantments))
            {
                slots.push((index, resource, amount));
            }
        }
    }
    let mut matches = Vec::new();
    for cost in costs {
        let mut row = Vec::new();
        for (_, resource, _) in &slots {
            let matched = match cost {
                Cost::Item { item, .. } => {
                    let id = Identifier::parse(item).map_err(|e| e.to_string())?;
                    host.item_key(&id) == Some(resource.item())
                }
                Cost::List { items, .. } => {
                    let mut found = false;
                    for item in items {
                        let id = Identifier::parse(item).map_err(|e| e.to_string())?;
                        if host.item_key(&id) == Some(resource.item()) { found = true; break; }
                    }
                    found
                }
                Cost::Tag { tag, .. } => {
                    let id = Identifier::parse(tag).map_err(|e| e.to_string())?;
                    let tags = host.tags();
                    let key = tags.key(&id).ok_or("item tag unavailable")?;
                    tags.is_in_tag(resource.item(), key).ok_or("item tag membership unavailable")?
                }
            };
            row.push(matched);
        }
        matches.push(row);
    }
    let supply: Vec<_> = slots.iter().map(|(_, _, n)| *n).collect();
    let counts: Vec<_> = costs.iter().map(Cost::count).collect();
    let Some(allocation) = allocate(&supply, &counts, &matches) else { return Ok(None) };
    Ok(Some(slots.into_iter().zip(allocation).filter_map(|((slot, resource, _), count)| {
        (count > 0).then_some((slot, resource, count))
    }).collect()))
}

/// Returns the count to take from each inventory slot, or None when no complete
/// allocation exists. Residual edges allow broad tags and narrow items to overlap.
pub(crate) fn allocate(supply: &[u32], costs: &[u32], matches: &[Vec<bool>]) -> Option<Vec<u32>> {
    if matches.len() != costs.len() || matches.iter().any(|row| row.len() != supply.len()) {
        return None;
    }
    let source = 0;
    let slot_start = 1;
    let cost_start = slot_start + supply.len();
    let sink = cost_start + costs.len();
    let mut capacity = vec![vec![0_u64; sink + 1]; sink + 1];
    for (slot, amount) in supply.iter().enumerate() {
        capacity[source][slot_start + slot] = u64::from(*amount);
    }
    for (cost, amount) in costs.iter().enumerate() {
        capacity[cost_start + cost][sink] = u64::from(*amount);
        for slot in 0..supply.len() {
            if matches[cost][slot] {
                capacity[slot_start + slot][cost_start + cost] = u64::from(*amount);
            }
        }
    }
    let required: u64 = costs.iter().map(|v| u64::from(*v)).sum();
    let mut total = 0;
    loop {
        let mut parent = vec![usize::MAX; sink + 1];
        parent[source] = source;
        let mut queue = VecDeque::from([source]);
        while let Some(node) = queue.pop_front() {
            for next in 0..=sink {
                if parent[next] == usize::MAX && capacity[node][next] > 0 {
                    parent[next] = node;
                    queue.push_back(next);
                }
            }
        }
        if parent[sink] == usize::MAX { break; }
        let mut amount = u64::MAX;
        let mut current = sink;
        while current != source {
            let from = parent[current];
            amount = amount.min(capacity[from][current]);
            current = from;
        }
        current = sink;
        while current != source {
            let from = parent[current];
            capacity[from][current] -= amount;
            capacity[current][from] += amount;
            current = from;
        }
        total += amount;
    }
    if total != required { return None; }
    Some((0..supply.len()).map(|slot| capacity[slot_start + slot][source] as u32).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reserves_narrow_items_for_later_costs() {
        assert_eq!(allocate(&[1, 1], &[1, 1], &[vec![true, true], vec![true, false]]), Some(vec![1, 1]));
    }
    #[test]
    fn refuses_shortages_and_invalid_shapes_without_partial_payment() {
        assert_eq!(allocate(&[1], &[2], &[vec![true]]), None);
        assert_eq!(allocate(&[1], &[1], &[vec![]]), None);
    }
    #[test]
    fn empty_enchantments_are_not_treated_as_enchanted() {
        assert!(!enchanted(None));
        assert!(!enchanted(Some(Tag::Compound([("levels".into(), Tag::Compound(Default::default()))].into()))));
        assert!(enchanted(Some(Tag::Compound([("levels".into(), Tag::Compound([("minecraft:sharpness".into(), Tag::Int(1))].into()))].into()))));
    }
}
