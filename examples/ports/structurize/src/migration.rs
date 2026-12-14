//! Upgrade old blueprint data with the server's own datafixers before any world write.
use mod_api::{Compound, ServerHost, Tag};
use structurize_blueprint::{BlockState, Blueprint};

pub(crate) const MULTIPISTON: &str = "multipiston:multipistonblock";

fn state_nbt(state: &BlockState) -> Compound {
    let mut nbt = Compound::new();
    nbt.insert("Name".into(), Tag::String(state.name.as_str().into()));
    if !state.properties.is_empty() {
        nbt.insert(
            "Properties".into(),
            Tag::Compound(
                state
                    .properties
                    .iter()
                    .map(|(k, v)| (k.as_str().into(), Tag::String(v.as_str().into())))
                    .collect(),
            ),
        );
    }
    nbt
}

fn state_from_nbt(mut nbt: Compound) -> Result<BlockState, String> {
    let name = nbt
        .remove(&"id".into())
        .or_else(|| nbt.remove(&"Name".into()));
    let Some(Tag::String(name)) = name else {
        return Err("datafix returned a block without an id".into());
    };
    let name = name.to_string().map_err(|_| "invalid UTF-16 block id")?;
    let mut state = BlockState::new(name);
    let props = nbt
        .remove(&"properties".into())
        .or_else(|| nbt.remove(&"Properties".into()));
    if let Some(props) = props {
        let Tag::Compound(props) = props else {
            return Err("invalid block properties after datafix".into());
        };
        for (key, value) in props {
            let Tag::String(value) = value else {
                return Err("non-string block property after datafix".into());
            };
            state.properties.insert(
                key.to_string()
                    .map_err(|_| "invalid UTF-16 property name")?,
                value
                    .to_string()
                    .map_err(|_| "invalid UTF-16 property value")?,
            );
        }
    }
    Ok(state)
}

fn legacy_item_present(tag: &Tag) -> bool {
    match tag {
        Tag::Compound(c) => {
            (c.contains_key(&"id".into())
                && (c.contains_key(&"Count".into()) || c.contains_key(&"tag".into())))
                || c.values().any(legacy_item_present)
        }
        Tag::List(list) => list.iter().any(legacy_item_present),
        _ => false,
    }
}

fn is_empty_legacy_stack(item: &Compound) -> bool {
    let empty_flag = matches!(item.get(&"empty".into()), Some(Tag::Byte(v)) if *v != 0);
    let air = matches!(item.get(&"id".into()), Some(Tag::String(id)) if id.to_string().ok().as_deref() == Some("minecraft:air"));
    let zero = matches!(
        item.get(&"Count".into()),
        Some(Tag::Byte(0)) | Some(Tag::Int(0))
    );
    ((empty_flag && !item.contains_key(&"id".into()) && !item.contains_key(&"Count".into()))
        || (air && zero))
        && item.keys().all(|key| {
            ["empty", "id", "Count"]
                .iter()
                .any(|name| key == &(*name).into())
        })
}

/// Rack saves indexed `inventory`; the engine stores nonempty stacks as slotted `Items`.
fn upgrade_rack_inventory(
    host: &dyn ServerHost,
    version: i32,
    tag: &mut Compound,
    id: &str,
) -> Result<bool, String> {
    let Some(inventory) = tag.remove(&"inventory".into()) else {
        return Ok(false);
    };
    let Tag::List(entries) = inventory else {
        return Err("rack inventory is not a list".into());
    };
    if entries.len() > 256 {
        return Err(format!(
            "rack inventory has {} slots, maximum is 256",
            entries.len()
        ));
    }
    if tag.contains_key(&"Items".into()) {
        return Err("both legacy inventory and Items present".into());
    }
    let mut old = Vec::new();
    for (slot, item) in entries.into_iter().enumerate() {
        let Tag::Compound(mut item) = item else {
            return Err(format!("rack slot {slot} is not a compound"));
        };
        if is_empty_legacy_stack(&item) {
            continue;
        }
        if item.contains_key(&"empty".into()) {
            return Err(format!("rack slot {slot} has an ambiguous empty marker"));
        }
        if !item.contains_key(&"id".into()) {
            return Err(format!("rack slot {slot} has no item id"));
        }
        if id == "minecolonies:scarecrow" {
            return Err("nonempty legacy scarecrow inventory has no matching container".into());
        }
        if slot >= 27 {
            return Err(format!(
                "rack slot {slot} exceeds the port's 27-slot container"
            ));
        }
        item.insert("Slot".into(), Tag::Byte(slot as u8 as i8));
        old.push(Tag::Compound(item));
    }
    // The SDK exposes block-entity DFU, but not ITEM_STACK directly. Chest's schema
    // visits each Items entry as ITEM_STACK; no chest state is copied back.
    if old.is_empty() {
        return Ok(false);
    }
    let chest = [
        ("id".into(), Tag::String("minecraft:chest".into())),
        ("Items".into(), Tag::List(old.clone())),
    ]
    .into();
    let mut fixed = host
        .upgrade_block_entity_nbt(version, chest)
        .map_err(|e| format!("item datafix failed: {e}"))?;
    let Some(Tag::List(items)) = fixed.remove(&"Items".into()) else {
        return Err("item datafix removed inventory".into());
    };
    if items.len() != old.len() {
        return Err("item datafix changed inventory length".into());
    }
    for (before, item) in old.iter().zip(&items) {
        let Tag::Compound(stack) = item else {
            return Err("item datafix returned invalid stack".into());
        };
        let Tag::Compound(before) = before else {
            return Err("invalid original stack".into());
        };
        if stack.get(&"Slot".into()) != before.get(&"Slot".into()) {
            return Err("item datafix changed inventory slot".into());
        }
        if legacy_item_present(item) || mod_api::ItemStack::from_nbt(host, stack).is_none() {
            return Err(format!(
                "unresolved or invalid item after datafix: {stack:?}"
            ));
        }
    }
    tag.insert("Items".into(), Tag::List(items));
    Ok(true)
}

fn validate_items(host: &dyn ServerHost, id: &str, tag: &Compound) -> Result<(), String> {
    let Some(items) = tag.get(&"Items".into()) else {
        return Ok(());
    };
    let Tag::List(items) = items else {
        return Err(format!("{id}: Items is not a list"));
    };
    let mut slots = std::collections::HashSet::new();
    for item in items {
        let Tag::Compound(stack) = item else {
            return Err(format!("{id}: invalid item"));
        };
        let Some(Tag::Byte(slot)) = stack.get(&"Slot".into()) else {
            return Err(format!("{id}: item has no byte Slot"));
        };
        if !slots.insert(*slot) {
            return Err(format!("{id}: duplicate item Slot {}", *slot as u8));
        }
        if mod_api::ItemStack::from_nbt(host, stack).is_none() {
            return Err(format!("{id}: unresolvable item {stack:?}"));
        }
    }
    Ok(())
}

pub(crate) fn upgrade(host: &dyn ServerHost, blueprint: &mut Blueprint) -> Result<(), String> {
    let version = blueprint.effective_data_version();
    let current = host.server_data_version();
    if version < 0 || version > current {
        return Err(format!("unsupported blueprint data version {version}"));
    }
    // Stage the whole result: a refusal never changes either the caller's blueprint or the world.
    let mut next = blueprint.clone();
    let skip_multi = !host.is_loaded("multipiston");
    for state in &mut next.palette {
        if skip_multi && state.name == MULTIPISTON {
            continue;
        }
        let before = state.to_string();
        let fixed = host
            .upgrade_block_state_nbt(version, state_nbt(state))
            .map_err(|e| format!("datafix block {before}: {e}"))?;
        *state = state_from_nbt(fixed)?;
        if host.block_state_id(&state.to_string()).is_none() {
            return Err(format!(
                "unresolved block after datafix: {before} -> {state}"
            ));
        }
    }
    let te_blocks: Vec<Option<String>> = next
        .tile_entities
        .iter()
        .map(|te| {
            let pos = structurize_blueprint::te_pos(te)?;
            let (x, y, z) = (
                u16::try_from(pos.x).ok()?,
                u16::try_from(pos.y).ok()?,
                u16::try_from(pos.z).ok()?,
            );
            next.block_at(x, y, z).map(|state| state.name.clone())
        })
        .collect();
    for (te, block) in next.tile_entities.iter_mut().zip(te_blocks) {
        if skip_multi && block.as_deref() == Some(MULTIPISTON) {
            continue;
        }
        let original = crate::placement::to_compound(std::mem::take(te));
        let id = match original.get(&"id".into()) {
            Some(Tag::String(id)) => id.to_string().map_err(|_| "invalid block entity id")?,
            _ => return Err("block entity has no id".into()),
        };
        let mut fixed = host
            .upgrade_block_entity_nbt(version, original)
            .map_err(|e| format!("datafix block entity {id}: {e}"))?;
        if fixed.contains_key(&"inventory".into()) {
            match id.as_str() {
                "minecolonies:rack"
                | "minecolonies:colonybuilding"
                | "minecolonies:enchanter"
                | "minecolonies:stash"
                | "minecolonies:warehouse"
                | "minecolonies:grave"
                | "minecolonies:scarecrow" => {
                    let nonempty = upgrade_rack_inventory(host, version, &mut fixed, &id)?;
                    if nonempty
                        && !matches!(
                            block.as_deref(),
                            Some(
                                "minecolonies:blockminecoloniesrack"
                                    | "minecolonies:blockstash"
                                    | "minecolonies:blockpostbox"
                                    | "minecolonies:blockhutwarehouse"
                            )
                        )
                    {
                        return Err(format!(
                            "{id}: no registered container for {}",
                            block.as_deref().unwrap_or("<missing block>")
                        ));
                    }
                }
                _ => return Err(format!("unsupported legacy inventory in block entity {id}")),
            }
        }
        if legacy_item_present(&Tag::Compound(fixed.clone())) {
            return Err(format!("unconverted legacy item in block entity {id}"));
        }
        validate_items(host, &id, &fixed)?;
        *te = crate::placement::from_compound(fixed)
            .ok_or_else(|| format!("invalid datafix NBT for {id}"))?;
    }
    next.data_version = Some(current);
    *blueprint = next;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn accepts_both_state_schemas_and_rejects_bad_properties() {
        let old = state_nbt(&BlockState::new("minecraft:grass").with("snowy", "true"));
        assert_eq!(state_from_nbt(old).unwrap().properties["snowy"], "true");
        let new = [
            ("id".into(), Tag::String("minecraft:short_grass".into())),
            (
                "properties".into(),
                Tag::Compound([("waterlogged".into(), Tag::String("false".into()))].into()),
            ),
        ]
        .into();
        assert_eq!(state_from_nbt(new).unwrap().name, "minecraft:short_grass");
        let bad = [
            ("id".into(), Tag::String("minecraft:stone".into())),
            ("properties".into(), Tag::Int(1)),
        ]
        .into();
        assert!(state_from_nbt(bad).is_err());
    }

    #[test]
    fn finds_nested_legacy_stacks() {
        let legacy = Tag::compound([(
            "nested",
            Tag::List(vec![Tag::compound([
                ("id", Tag::String("minecraft:stone".into())),
                ("Count", Tag::Byte(1)),
            ])]),
        )]);
        assert!(legacy_item_present(&legacy));
        assert!(!legacy_item_present(&Tag::compound([
            ("id", Tag::String("minecraft:stone".into())),
            ("count", Tag::Int(1)),
        ])));
    }

    #[test]
    fn recognizes_only_unambiguous_empty_legacy_slots() {
        let empty = [("empty".into(), Tag::Byte(1))].into();
        assert!(is_empty_legacy_stack(&empty));
        let air = [
            ("id".into(), Tag::String("minecraft:air".into())),
            ("Count".into(), Tag::Byte(0)),
        ]
        .into();
        assert!(is_empty_legacy_stack(&air));
        let not_empty = [
            ("id".into(), Tag::String("minecraft:stone".into())),
            ("Count".into(), Tag::Byte(0)),
        ]
        .into();
        assert!(!is_empty_legacy_stack(&not_empty));
        let conflicting = [
            ("empty".into(), Tag::Byte(1)),
            ("id".into(), Tag::String("minecraft:diamond".into())),
            ("Count".into(), Tag::Byte(3)),
        ]
        .into();
        assert!(!is_empty_legacy_stack(&conflicting));
    }
}
