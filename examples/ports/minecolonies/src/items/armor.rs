//! Material attributes from MineColoniesArmorMaterial.
use mod_api::{Item, Tag};

#[derive(Debug, PartialEq)]
struct Armor {
    slot: &'static str,
    protection: i32,
    toughness: i32,
    enchantment: i32,
    sound: &'static str,
}

fn material(id: &str) -> Option<Armor> {
    let (slot, protection, toughness, enchantment, sound) = match id {
        "minecolonies:pirate_hat" => ("head", 2, 0, 5, "leather"),
        "minecolonies:pirate_top" => ("chest", 6, 0, 5, "leather"),
        "minecolonies:pirate_leggins" => ("legs", 5, 0, 5, "leather"),
        "minecolonies:pirate_boots" => ("feet", 2, 0, 5, "leather"),
        "minecolonies:pirate_cap" => ("head", 3, 2, 5, "leather"),
        "minecolonies:pirate_chest" => ("chest", 8, 2, 5, "leather"),
        "minecolonies:pirate_legs" => ("legs", 6, 2, 5, "leather"),
        "minecolonies:pirate_shoes" => ("feet", 3, 2, 5, "leather"),
        "minecolonies:plate_armor_helmet" => ("head", 3, 0, 9, "iron"),
        "minecolonies:plate_armor_chest" => ("chest", 8, 0, 9, "iron"),
        "minecolonies:plate_armor_legs" => ("legs", 6, 0, 9, "iron"),
        "minecolonies:plate_armor_boots" => ("feet", 3, 0, 9, "iron"),
        "minecolonies:santa_hat" => ("head", 0, 0, 5, "leather"),
        "minecolonies:build_goggles" => ("head", 0, 0, 20, "leather"),
        _ => return None,
    };
    Some(Armor { slot, protection, toughness, enchantment, sound })
}

fn modifier(attribute: &str, amount: i32, slot: &str) -> Tag {
    Tag::compound([
        ("type", Tag::String(format!("minecraft:{attribute}").as_str().into())),
        ("id", Tag::String(format!("minecolonies:{attribute}_{slot}").as_str().into())),
        ("amount", Tag::Double((amount as f64).to_bits())),
        ("operation", Tag::String("add_value".into())),
        ("slot", Tag::String(slot.into())),
    ])
}

pub(super) fn configure(item: &mut Item, id: &str) {
    let Some(a) = material(id) else { return };
    let asset = match id {
        "minecolonies:pirate_hat" | "minecolonies:pirate_top" | "minecolonies:pirate_leggins" | "minecolonies:pirate_boots" => "pirate",
        "minecolonies:pirate_cap" | "minecolonies:pirate_chest" | "minecolonies:pirate_legs" | "minecolonies:pirate_shoes" => "pirate2",
        "minecolonies:santa_hat" => "santa_hat",
        "minecolonies:build_goggles" => "build_goggles",
        _ => "plate_armor",
    };
    let mut modifiers = Vec::new();
    if a.protection != 0 { modifiers.push(modifier("armor", a.protection, a.slot)); }
    if a.toughness != 0 { modifiers.push(modifier("armor_toughness", a.toughness, a.slot)); }
    item.components.push(("minecraft:attribute_modifiers".into(), Some(Tag::List(modifiers))));
    item.components.push(("minecraft:enchantable".into(), Some(Tag::compound([
        ("value", Tag::Int(a.enchantment)),
    ]))));
    item.components.push(("minecraft:equippable".into(), Some(Tag::compound([
        ("slot", Tag::String(a.slot.into())),
        ("equip_sound", Tag::String(format!("minecraft:item.armor.equip_{}", a.sound).as_str().into())),
        ("asset_id", Tag::String(format!("minecolonies:{asset}").as_str().into())),
    ]))));
    if asset == "plate_armor" {
        item.components.push(("minecraft:repairable".into(), Some(Tag::compound([
            ("items", Tag::String("minecraft:iron_ingot".into())),
        ]))));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn java_materials_and_slot_specific_components() {
        assert_eq!(material("minecolonies:pirate_cap").unwrap(), Armor {
            slot: "head", protection: 3, toughness: 2, enchantment: 5, sound: "leather",
        });
        assert_eq!(material("minecolonies:plate_armor_chest").unwrap().protection, 8);
        assert_eq!(material("minecolonies:santa_hat").unwrap().protection, 0);
        assert_eq!(material("minecolonies:build_goggles").unwrap().enchantment, 20);
        assert_eq!(material("minecolonies:butter"), None);
        let mut item = Item::new("minecolonies:pirate_cap", "minecraft:iron_helmet");
        configure(&mut item, "minecolonies:pirate_cap");
        assert_eq!(item.components.len(), 3);
    }
}
