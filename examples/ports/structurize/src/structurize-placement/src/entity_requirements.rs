//! Java `ItemStackUtils.getListOfStackForEntity` for known vanilla entity types.

use crate::ItemStack;
use fastnbt::Value;
use structurize_blueprint::Compound;

fn stack(value: &Value) -> Option<ItemStack> {
    let Value::Compound(item) = value else {
        return None;
    };
    let Some(Value::String(id)) = item.get("id") else {
        return None;
    };
    let count = match item.get("count").or_else(|| item.get("Count")) {
        Some(Value::Byte(n)) => u32::try_from(*n).unwrap_or(0),
        Some(Value::Int(n)) => u32::try_from(*n).unwrap_or(0),
        _ => 0,
    };
    let nbt = match item.get("tag") {
        Some(Value::Compound(tag)) => Some(tag.clone()),
        _ => None,
    };
    let components = match item.get("components") {
        Some(Value::Compound(c)) => Some(c.clone()),
        _ => None,
    };
    let result = ItemStack {
        id: id.clone(),
        count,
        nbt,
        components,
    };
    (!result.is_empty()).then_some(result)
}

fn append_inventory(result: &mut Vec<ItemStack>, entity: &Compound, key: &str) {
    if let Some(Value::List(items)) = entity.get(key) {
        result.extend(items.iter().filter_map(stack));
    }
}

/// Return `None` for an entity whose Java class/pick item is not known rather
/// than inventing a requirement from its registry name.
pub(crate) fn entity_items(entity: &Compound) -> Option<Vec<ItemStack>> {
    let Some(Value::String(id)) = entity.get("id") else {
        return None;
    };
    let mut result = Vec::new();
    match id.as_str() {
        "minecraft:item_frame" | "minecraft:glow_item_frame" => {
            if let Some(mut displayed) = entity.get("Item").and_then(stack) {
                displayed.count = 1;
                result.push(displayed);
            }
            result.push(ItemStack::of("minecraft:item_frame"));
        }
        "minecraft:armor_stand" => {
            result.push(ItemStack::of("minecraft:armor_stand"));
            append_inventory(&mut result, entity, "ArmorItems");
            append_inventory(&mut result, entity, "HandItems");
        }
        "minecraft:chest_minecart" | "minecraft:hopper_minecart" => {
            result.push(ItemStack::of(id));
            append_inventory(&mut result, entity, "Items");
        }
        "minecraft:chest_boat" => {
            // Boat.Type.byName defaults to OAK for absent or unrecognised legacy types.
            let item = match entity.get("Type") {
                Some(Value::String(wood)) => match wood.as_str() {
                    "spruce" => "minecraft:spruce_chest_boat",
                    "birch" => "minecraft:birch_chest_boat",
                    "jungle" => "minecraft:jungle_chest_boat",
                    "acacia" => "minecraft:acacia_chest_boat",
                    "dark_oak" => "minecraft:dark_oak_chest_boat",
                    "mangrove" => "minecraft:mangrove_chest_boat",
                    "cherry" => "minecraft:cherry_chest_boat",
                    "bamboo" => "minecraft:bamboo_chest_raft",
                    _ => "minecraft:oak_chest_boat",
                },
                _ => "minecraft:oak_chest_boat",
            };
            result.push(ItemStack::of(item));
            append_inventory(&mut result, entity, "Items");
        }
        "minecraft:oak_chest_boat"
        | "minecraft:spruce_chest_boat"
        | "minecraft:birch_chest_boat"
        | "minecraft:jungle_chest_boat"
        | "minecraft:acacia_chest_boat"
        | "minecraft:dark_oak_chest_boat"
        | "minecraft:mangrove_chest_boat"
        | "minecraft:cherry_chest_boat"
        | "minecraft:bamboo_chest_raft"
        | "minecraft:pale_oak_chest_boat" => {
            result.push(ItemStack::of(id));
            append_inventory(&mut result, entity, "Items");
        }
        "minecraft:painting" | "minecraft:minecart" | "minecraft:boat"
        | "minecraft:oak_boat" | "minecraft:spruce_boat" | "minecraft:birch_boat"
        | "minecraft:jungle_boat" | "minecraft:acacia_boat" | "minecraft:dark_oak_boat"
        | "minecraft:mangrove_boat" | "minecraft:cherry_boat" | "minecraft:pale_oak_boat"
        | "minecraft:bamboo_raft" => {}
        _ => return None,
    }
    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn item_frame_keeps_displayed_stack_tag_and_requests_normal_frame() {
        let item: Compound = [
            ("id".into(), Value::String("minecraft:diamond".into())),
            ("Count".into(), Value::Byte(8)),
            (
                "tag".into(),
                Value::Compound([("custom".into(), Value::Int(7))].into()),
            ),
        ]
        .into();
        let entity: Compound = [
            (
                "id".into(),
                Value::String("minecraft:glow_item_frame".into()),
            ),
            ("Item".into(), Value::Compound(item)),
        ]
        .into();
        let result = entity_items(&entity).unwrap();
        assert_eq!(result[0].id, "minecraft:diamond");
        assert_eq!(result[0].count, 1);
        assert_eq!(
            result[0].nbt.as_ref().unwrap().get("custom"),
            Some(&Value::Int(7))
        );
        assert_eq!(result[1], ItemStack::of("minecraft:item_frame"));
    }

    #[test]
    fn painting_requires_nothing_and_unknown_types_are_not_guessed() {
        let entity = |id: &str| [("id".into(), Value::String(id.into()))].into();
        assert_eq!(entity_items(&entity("minecraft:painting")), Some(vec![]));
        assert_eq!(entity_items(&entity("minecraft:spruce_boat")), Some(vec![]));
        assert_eq!(entity_items(&entity("example:unknown")), None);
    }

    #[test]
    fn chest_boat_requires_its_wood_variant_and_inventory() {
        let boat: Compound = [
            ("id".into(), Value::String("minecraft:chest_boat".into())),
            ("Type".into(), Value::String("spruce".into())),
            ("Items".into(), Value::List(vec![Value::Compound([
                ("id".into(), Value::String("minecraft:apple".into())),
                ("Count".into(), Value::Byte(3)),
            ].into())])),
        ].into();
        assert_eq!(entity_items(&boat), Some(vec![
            ItemStack::of("minecraft:spruce_chest_boat"),
            ItemStack::new("minecraft:apple", 3),
        ]));
        let mut bamboo = boat.clone();
        bamboo.insert("Type".into(), Value::String("bamboo".into()));
        assert_eq!(entity_items(&bamboo).unwrap()[0].id, "minecraft:bamboo_chest_raft");
        let mut unknown = boat;
        unknown.insert("Type".into(), Value::String("example_custom".into()));
        assert_eq!(entity_items(&unknown).unwrap()[0].id, "minecraft:oak_chest_boat");
    }

    #[test]
    fn armor_stand_and_container_keep_stack_counts_and_tags() {
        let armor = Value::Compound(
            [
                (
                    "id".into(),
                    Value::String("minecraft:diamond_helmet".into()),
                ),
                ("Count".into(), Value::Byte(1)),
                (
                    "tag".into(),
                    Value::Compound([("Damage".into(), Value::Int(3))].into()),
                ),
            ]
            .into(),
        );
        let hand = Value::Compound(
            [
                ("id".into(), Value::String("minecraft:torch".into())),
                ("Count".into(), Value::Byte(12)),
            ]
            .into(),
        );
        let stand: Compound = [
            ("id".into(), Value::String("minecraft:armor_stand".into())),
            ("ArmorItems".into(), Value::List(vec![armor])),
            ("HandItems".into(), Value::List(vec![hand.clone()])),
        ]
        .into();
        let items = entity_items(&stand).unwrap();
        assert_eq!(items[0], ItemStack::of("minecraft:armor_stand"));
        assert_eq!(
            items[1].nbt.as_ref().unwrap().get("Damage"),
            Some(&Value::Int(3))
        );
        assert_eq!(items[2].count, 12);
        let cart: Compound = [
            (
                "id".into(),
                Value::String("minecraft:chest_minecart".into()),
            ),
            ("Items".into(), Value::List(vec![hand])),
        ]
        .into();
        let items = entity_items(&cart).unwrap();
        assert_eq!(items[0], ItemStack::of("minecraft:chest_minecart"));
        assert_eq!(items[1].count, 12);
    }
}
