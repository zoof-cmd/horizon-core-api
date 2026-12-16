//! MineColonies block-entity registrations. Item slots use the 26.3 `Items`
//! representation; non-item payloads remain raw NBT compounds.

use mod_api::{Compound, Tag};

/// TileEntityBarrel.saveAdditional: the MineColonies barrel is a composter,
/// not a vanilla barrel inventory.
fn new_compost_barrel() -> Compound {
    [
        ("items".into(), Tag::Int(0)),
        ("timer".into(), Tag::Int(0)),
        ("done".into(), Tag::Byte(0)),
    ].into()
}

/// TileEntityRack.saveAdditional on a newly constructed, unassigned rack.
fn new_rack() -> Compound {
    let pos = Tag::Compound([
        ("x".into(), Tag::Int(0)),
        ("y".into(), Tag::Int(0)),
        ("z".into(), Tag::Int(0)),
    ].into());
    [
        ("tagSIze".into(), Tag::Int(0)),
        ("inWarehouse".into(), Tag::Byte(0)),
        ("pos".into(), pos),
        ("version".into(), Tag::Byte(0)),
    ].into()
}

fn zero_pos() -> Tag {
    Tag::Compound([("x".into(), Tag::Int(0)), ("y".into(), Tag::Int(0)), ("z".into(), Tag::Int(0))].into())
}

fn empty_blueprint() -> Tag {
    Tag::Compound([
        ("schematicName".into(), Tag::String("".into())),
        ("corner1".into(), zero_pos()),
        ("corner2".into(), zero_pos()),
        ("posTagMap".into(), Tag::List(vec![])),
        ("pack".into(), Tag::String("".into())),
        ("path".into(), Tag::String("".into())),
    ].into())
}

/// Rack -> AbstractTileEntityColonyBuilding -> TileEntityColonyBuilding.
fn new_building(block: &str) -> Compound {
    let mut data = new_rack();
    data.insert("inWarehouse".into(), Tag::Byte(i8::from(block == "minecolonies:blockhutwarehouse")));
    // The subclass writes an int under the same key as Rack's byte.
    data.insert("version".into(), Tag::Int(0));
    data.insert("blueprintDataProvider".into(), empty_blueprint());
    data.insert("colony".into(), Tag::Int(0));
    data.insert("mirror".into(), Tag::Byte(0));
    data.insert("pack".into(), Tag::String("".into()));
    data.insert("path".into(), Tag::String("".into()));
    let building_type = match block {
        "minecolonies:blockhutenchanter" => Some("minecolonies:enchanter"),
        "minecolonies:blockhutwarehouse" => Some("minecolonies:warehouse"),
        "minecolonies:blockpostbox" => Some("minecolonies:postbox"),
        "minecolonies:blockstash" => Some("minecolonies:stash"),
        _ => None,
    };
    if let Some(building_type) = building_type {
        data.insert("type".into(), Tag::String(building_type.into()));
    }
    data
}

struct CompostBarrel;
struct Rack;
struct SimpleDefaults;
struct Building;

/// Insert missing Java defaults without replacing existing or unknown data.
fn missing_defaults(saved: &Compound, defaults: Compound) -> Compound {
    defaults.into_iter().filter(|(key, _)| !saved.contains_key(key)).collect()
}

fn load_defaults(
    host: mod_api::HostSide<'_>,
    event: &mut mod_api::BlockEntityOnLoadEvent,
    defaults: impl FnOnce(&str) -> Option<Compound>,
) {
    let mod_api::HostSide::Server(host) = host else { return };
    let Some(level) = event.entity.level(host) else { return };
    let Some(pos) = event.entity.position(host) else { return };
    let Some(state) = level.block_state(host, pos) else { return };
    let Some(block) = host.block_state_string(state) else { return };
    let Some(defaults) = defaults(block.split('[').next().unwrap_or(&block)) else { return };
    let Some(saved) = event.entity.data(host) else { return };
    // Preserve malformed fields rather than silently replacing potentially recoverable data.
    for (key, expected) in &defaults {
        if let Some(actual) = saved.get(key) {
            if std::mem::discriminant(actual) != std::mem::discriminant(expected) {
                eprintln!("minecolonies: invalid block entity field {key:?} at {pos:?}");
            }
        }
    }
    let missing = missing_defaults(&saved, defaults);
    if !missing.is_empty() {
        if let Err(error) = crate::rack::merge_data(host, event.entity, missing) {
            eprintln!("minecolonies: failed to migrate block entity at {pos:?}: {error:?}");
        }
    }
}

/// Each warehouse upgrade adds a row; the warehouse permits three upgrades.
fn active_slots(nbt: &Compound) -> u32 {
    let upgrades = match nbt.get(&"tagSIze".into()) {
        Some(Tag::Int(size)) => (*size).clamp(0, 3) as u32,
        _ => 0,
    };
    27 + upgrades * 9
}

#[mod_api::horizon_part]
impl mod_api::BlockPart for CompostBarrel {}
#[mod_api::horizon_part]
impl mod_api::BlockPart for Rack {}
#[mod_api::horizon_part]
impl mod_api::BlockPart for SimpleDefaults {}
#[mod_api::horizon_part]
impl mod_api::BlockPart for Building {}

#[mod_api::horizon_part]
impl mod_api::BlockEntityPart for Building {
    fn block_entity_on_load(&self, host: mod_api::HostSide<'_>, event: &mut mod_api::BlockEntityOnLoadEvent) {
        load_defaults(host, event, |block| Some(new_building(block)));
    }
    fn block_entity(&self, _: mod_api::LevelSide<'_>, event: &mut mod_api::BlockEntityEvent<'_>) -> Option<Compound> {
        Some(new_building(event.block))
    }

    fn can_place_item(&self, event: &mut mod_api::CanPlaceItemEvent<'_>) -> Option<bool> {
        (event.slot >= active_slots(&event.entity.nbt)).then_some(false)
    }

    fn block_entity_update_tag(&self, event: &mut mod_api::BlockEntityUpdateTagEvent<'_>) -> Option<Compound> {
        Some(event.entity.nbt.clone())
    }
}

fn simple_defaults(block: &str) -> Option<Compound> {
    match block {
        "minecolonies:composted_dirt" => Some(Compound::new()),
        "minecolonies:colony_banner" | "minecolonies:colony_wall_banner" => Some([
            ("Patterns".into(), Tag::List(vec![])),
            ("colony".into(), Tag::Int(-1)),
        ].into()),
        "minecolonies:blockminecoloniesnamedgrave" => Some([
            ("content".into(), Tag::List(vec![Tag::String("Unknown Citizen".into())])),
        ].into()),
        "minecolonies:blockhutfield" => Some([
            ("radius".into(), Tag::IntArray(vec![5; 4])),
        ].into()),
        "minecolonies:colonysign" => Some([
            ("colony".into(), Tag::Int(-1)),
            ("name".into(), Tag::String("".into())),
            ("rotation".into(), Tag::Float(0.0f32.to_bits())),
            ("targetcolony".into(), Tag::Int(-1)),
            ("targetname".into(), Tag::String("".into())),
            ("distance".into(), Tag::Int(0)),
            ("targetdistance".into(), Tag::Int(0)),
            ("cachedabove".into(), Tag::Int(-1)),
            ("nextpos".into(), zero_pos()),
            ("prevpos".into(), zero_pos()),
        ].into()),
        "minecolonies:decorationcontroller" => Some([
            ("blueprintDataProvider".into(), empty_blueprint()),
            ("mirror".into(), Tag::Byte(0)),
        ].into()),
        "minecolonies:blockhutplantationfield" => Some([
            ("blueprintDataProvider".into(), empty_blueprint()),
            ("rotation".into(), Tag::Int(0)),
            ("mirror".into(), Tag::Byte(0)),
            ("name".into(), Tag::String("".into())),
            ("path".into(), Tag::String("".into())),
            ("pack".into(), Tag::String("".into())),
        ].into()),
        "minecolonies:blockminecoloniesgrave" => {
            let mut data = new_rack();
            let empty = Tag::Compound([("empty".into(), Tag::Byte(1))].into());
            data.insert("inventory".into(), Tag::List(vec![empty; 54]));
            data.insert("tagSIze".into(), Tag::Int(3));
            data.insert("decaytimer".into(), Tag::Int(12000));
            data.insert("decayed".into(), Tag::Byte(0));
            Some(data)
        },
        _ => None,
    }
}

#[mod_api::horizon_part]
impl mod_api::BlockEntityPart for SimpleDefaults {
    fn block_entity_on_load(&self, host: mod_api::HostSide<'_>, event: &mut mod_api::BlockEntityOnLoadEvent) {
        load_defaults(host, event, simple_defaults);
    }
    fn block_entity(&self, _: mod_api::LevelSide<'_>, event: &mut mod_api::BlockEntityEvent<'_>) -> Option<Compound> {
        simple_defaults(event.block)
    }

    fn block_entity_update_tag(&self, event: &mut mod_api::BlockEntityUpdateTagEvent<'_>) -> Option<Compound> {
        Some(event.entity.nbt.clone())
    }
}

#[mod_api::horizon_part]
impl mod_api::BlockEntityPart for Rack {
    fn block_entity_on_load(&self, host: mod_api::HostSide<'_>, event: &mut mod_api::BlockEntityOnLoadEvent) {
        load_defaults(host, event, |_| Some(new_rack()));
    }
    fn block_entity(
        &self,
        _: mod_api::LevelSide<'_>,
        event: &mut mod_api::BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        (event.block == "minecolonies:blockminecoloniesrack").then(new_rack)
    }

    fn can_place_item(&self, event: &mut mod_api::CanPlaceItemEvent<'_>) -> Option<bool> {
        (event.slot >= active_slots(&event.entity.nbt)).then_some(false)
    }

    fn block_entity_update_tag(&self, event: &mut mod_api::BlockEntityUpdateTagEvent<'_>) -> Option<Compound> {
        Some(event.entity.nbt.clone())
    }
}

#[mod_api::horizon_part]
impl mod_api::BlockEntityPart for CompostBarrel {
    fn block_entity_on_load(&self, host: mod_api::HostSide<'_>, event: &mut mod_api::BlockEntityOnLoadEvent) {
        load_defaults(host, event, |_| Some(new_compost_barrel()));
    }
    fn block_entity(
        &self,
        _: mod_api::LevelSide<'_>,
        event: &mut mod_api::BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        (event.block == "minecolonies:barrel_block").then(new_compost_barrel)
    }

    fn block_entity_update_tag(&self, event: &mut mod_api::BlockEntityUpdateTagEvent<'_>) -> Option<Compound> {
        Some(event.entity.nbt.clone())
    }
}

const HUTS: &[&str] = &[
    "blockhutalchemist", "blockhutarchery", "blockhutbaker", "blockhutbarracks",
    "blockhutbarrackstower", "blockhutbeekeeper", "blockhutblacksmith", "blockhutbuilder",
    "blockhutchickenherder", "blockhutcitizen", "blockhutcombatacademy", "blockhutcomposter",
    "blockhutconcretemixer", "blockhutcook", "blockhutcowboy", "blockhutcrusher",
    "blockhutdeliveryman", "blockhutdyer", "blockhutfarmer", "blockhutfisherman",
    "blockhutfletcher", "blockhutflorist", "blockhutgatehouse", "blockhutglassblower",
    "blockhutgraveyard", "blockhutguardtower", "blockhuthospital", "blockhutkitchen",
    "blockhutlibrary", "blockhutlumberjack", "blockhutmechanic", "blockhutminer",
    "blockhutmysticalsite", "blockhutnetherworker", "blockhutplantation", "blockhutrabbithutch",
    "blockhutsawmill", "blockhutschool", "blockhutshepherd", "blockhutsifter",
    "blockhutsmeltery", "blockhutstable", "blockhutstonemason", "blockhutstonesmeltery",
    "blockhutswineherder", "blockhuttavern", "blockhuttownhall", "blockhutuniversity",
    "mediumquarry", "simplequarry", "blockpostbox",
];

pub(crate) struct AdditionalValidity {
    pub colonybuilding: mod_api::BlockEntityTypeKey,
    pub specialized: [mod_api::BlockKey; 3],
}

pub(crate) fn register(r: &mut dyn mod_api::Registrar) -> AdditionalValidity {
    let colonybuilding = r.block_entity_type("colonybuilding").blocks(HUTS).build();
    r.block_entity_part(&colonybuilding, Building).expect("building part registration");
    let barrel = r.block_entity_type("barrel").blocks(&["barrel_block"]).build();
    r.block_entity_part(&barrel, CompostBarrel).expect("barrel part registration");
    let particle = r.particle_key("minecraft:happy_villager");
    r.block_entity_part(&barrel, crate::blocks::barrel_be::BarrelRuntime(particle)).expect("barrel runtime registration");
    let rack = r.block_entity_type("rack").blocks(&["blockminecoloniesrack"]).build();
    r.block_entity_part(&rack, Rack).expect("rack part registration");
    for (block, menu) in [
        ("minecolonies:blockminecoloniesrack", Some("minecraft:generic_9x3")),
        ("minecolonies:blockstash", Some("minecraft:generic_9x3")),
        ("minecolonies:blockpostbox", None),
        ("minecolonies:blockhutwarehouse", None),
    ] {
        let key = r.block_key(block);
        r.block_container(&key, rack_container(menu));
    }
    for (id, block) in [
        ("enchanter", "blockhutenchanter"),
        ("stash", "blockstash"),
        ("warehouse", "blockhutwarehouse"),
    ] {
        let kind = r.block_entity_type(id).blocks(&[block]).build();
        r.block_entity_part(&kind, Building).expect("building part registration");
    }
    for (id, blocks) in [
        ("colony_flag", &["colony_banner", "colony_wall_banner"][..]),
        ("namedgrave", &["blockminecoloniesnamedgrave"][..]),
        ("scarecrow", &["blockhutfield"][..]),
        ("colonysign", &["colonysign"][..]),
        ("decorationcontroller", &["decorationcontroller"][..]),
        ("plantationfield", &["blockhutplantationfield"][..]),
        ("grave", &["blockminecoloniesgrave"][..]),
        ("composteddirt", &["composted_dirt"][..]),
    ] {
        let kind = r.block_entity_type(id).blocks(blocks).build();
        r.block_entity_part(&kind, SimpleDefaults).expect("default part registration");
    }
    // Java getHuts includes the three specialized blocks. Native factories must
    // be disjoint; add their colonybuilding validity separately without changing
    // the factories selected by the specialized types.
    AdditionalValidity {
        colonybuilding,
        specialized: [
            r.block_key("minecolonies:blockhutenchanter"),
            r.block_key("minecolonies:blockhutwarehouse"),
            r.block_key("minecolonies:blockstash"),
        ],
    }
}

/// Java RackInventory's unfiltered 27 default slots, accessible from all faces.
fn rack_container(menu: Option<&str>) -> mod_api::ModContainer {
    let slots: Vec<usize> = (0..27).collect();
    mod_api::ModContainer {
        slots: 27,
        faces: std::array::from_fn(|_| slots.clone()),
        inputs: slots.clone(),
        outputs: slots,
        menu: menu.map(str::to_owned),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enchanter_factory_sets_java_building_entry() {
        let data = new_building("minecolonies:blockhutenchanter");
        assert_eq!(data.get(&"type".into()), Some(&Tag::String("minecolonies:enchanter".into())));
    }

    #[test]
    fn load_migration_preserves_existing_fields_and_only_adds_missing_defaults() {
        let saved: Compound = [
            ("items".into(), Tag::Int(7)),
            ("timer".into(), Tag::String("invalid-but-preserved".into())),
            ("other_mod".into(), Tag::Int(9)),
        ].into();
        let patch = missing_defaults(&saved, new_compost_barrel());
        assert_eq!(patch, [("done".into(), Tag::Byte(0))].into());
        assert!(missing_defaults(&new_compost_barrel(), new_compost_barrel()).is_empty());
    }

    // A test-only subset of named, uncompressed Java NBT. Fixtures use ASCII
    // strings and homogeneous lists; this is not the engine's save/load path.
    mod fixture_nbt {
        use super::{Compound, Tag};
        use std::io::{Cursor, Read};

        fn string(out: &mut Vec<u8>, s: &str) {
            assert!(s.is_ascii());
            out.extend_from_slice(&(s.len() as u16).to_be_bytes());
            out.extend_from_slice(s.as_bytes());
        }
        fn payload(out: &mut Vec<u8>, tag: &Tag) {
            match tag {
                Tag::Byte(v) => out.push(*v as u8),
                Tag::Int(v) => out.extend_from_slice(&v.to_be_bytes()),
                Tag::Float(v) => out.extend_from_slice(&v.to_be_bytes()),
                Tag::String(v) => string(out, &v.to_string().unwrap()),
                Tag::List(values) => {
                    let id = values.first().map_or(0, Tag::id);
                    out.push(id);
                    out.extend_from_slice(&(values.len() as i32).to_be_bytes());
                    for value in values {
                        assert_eq!(value.id(), id);
                        payload(out, value);
                    }
                }
                Tag::Compound(values) => {
                    for (key, value) in values {
                        out.push(value.id());
                        string(out, &key.to_string().unwrap());
                        payload(out, value);
                    }
                    out.push(0);
                }
                Tag::IntArray(values) => {
                    out.extend_from_slice(&(values.len() as i32).to_be_bytes());
                    for value in values {
                        out.extend_from_slice(&value.to_be_bytes());
                    }
                }
                _ => panic!("unsupported fixture tag"),
            }
        }
        pub fn write(tag: &Tag) -> Vec<u8> {
            assert_eq!(tag.id(), 10);
            let mut out = vec![10, 0, 0];
            payload(&mut out, tag);
            out
        }
        fn take<const N: usize>(input: &mut Cursor<&[u8]>) -> [u8; N] {
            let mut bytes = [0; N];
            input.read_exact(&mut bytes).unwrap();
            bytes
        }
        fn read_string(input: &mut Cursor<&[u8]>) -> String {
            let size = u16::from_be_bytes(take(input)) as usize;
            let mut bytes = vec![0; size];
            input.read_exact(&mut bytes).unwrap();
            assert!(bytes.is_ascii());
            String::from_utf8(bytes).unwrap()
        }
        fn value(input: &mut Cursor<&[u8]>, id: u8) -> Tag {
            match id {
                1 => Tag::Byte(take::<1>(input)[0] as i8),
                3 => Tag::Int(i32::from_be_bytes(take(input))),
                5 => Tag::Float(u32::from_be_bytes(take(input))),
                8 => Tag::String(read_string(input).as_str().into()),
                9 => {
                    let element_id = take::<1>(input)[0];
                    let count = i32::from_be_bytes(take(input));
                    assert!(count >= 0);
                    Tag::List((0..count).map(|_| value(input, element_id)).collect())
                }
                10 => {
                    let mut compound = Compound::new();
                    loop {
                        let kind = take::<1>(input)[0];
                        if kind == 0 { break; }
                        let name = read_string(input);
                        compound.insert(name.as_str().into(), value(input, kind));
                    }
                    Tag::Compound(compound)
                }
                11 => {
                    let count = i32::from_be_bytes(take(input));
                    assert!(count >= 0);
                    Tag::IntArray((0..count).map(|_| i32::from_be_bytes(take(input))).collect())
                }
                _ => panic!("unsupported fixture tag id {id}"),
            }
        }
        pub fn read(bytes: &[u8]) -> Tag {
            let mut input = Cursor::new(bytes);
            assert_eq!(take::<3>(&mut input), [10, 0, 0]);
            let result = value(&mut input, 10);
            assert_eq!(input.position() as usize, bytes.len());
            result
        }
    }

    #[test]
    fn block_entity_nbt_survives_fixture_codec() {
        let cases = [
            ("barrel", new_compost_barrel()),
            ("rack", new_rack()),
            ("colonybuilding", new_building("minecolonies:blockhuttownhall")),
            ("enchanter", new_building("minecolonies:blockhutenchanter")),
            ("stash", new_building("minecolonies:blockstash")),
            ("warehouse", new_building("minecolonies:blockhutwarehouse")),
            ("colony_flag", simple_defaults("minecolonies:colony_banner").unwrap()),
            ("namedgrave", simple_defaults("minecolonies:blockminecoloniesnamedgrave").unwrap()),
            ("scarecrow", simple_defaults("minecolonies:blockhutfield").unwrap()),
            ("colonysign", simple_defaults("minecolonies:colonysign").unwrap()),
            ("decorationcontroller", simple_defaults("minecolonies:decorationcontroller").unwrap()),
            ("plantationfield", simple_defaults("minecolonies:blockhutplantationfield").unwrap()),
            ("grave", simple_defaults("minecolonies:blockminecoloniesgrave").unwrap()),
            ("composteddirt", Compound::new()),
        ];
        for (name, default) in cases {
            let mut populated = default.clone();
            match name {
                "barrel" => {
                    populated.insert("items".into(), Tag::Int(4));
                    populated.insert("timer".into(), Tag::Int(20));
                    populated.insert("done".into(), Tag::Byte(1));
                }
                "rack" | "colonybuilding" | "enchanter" | "stash" | "warehouse" | "grave" => {
                    populated.insert("tagSIze".into(), Tag::Int(2));
                    populated.insert("inWarehouse".into(), Tag::Byte(1));
                }
                "colony_flag" | "colonysign" => {
                    populated.insert("colony".into(), Tag::Int(42));
                }
                "namedgrave" => {
                    populated.insert("content".into(), Tag::List(vec![Tag::String("Citizen".into())]));
                }
                "scarecrow" => {
                    populated.insert("radius".into(), Tag::IntArray(vec![2, 3, 4, 5]));
                }
                "decorationcontroller" | "plantationfield" => {
                    populated.insert("mirror".into(), Tag::Byte(1));
                }
                _ => {}
            }
            populated.insert("id".into(), Tag::String(format!("minecolonies:{name}").as_str().into()));
            populated.insert("x".into(), Tag::Int(12));
            populated.insert("y".into(), Tag::Int(64));
            populated.insert("z".into(), Tag::Int(-7));
            if matches!(name, "rack" | "colonybuilding" | "enchanter" | "stash" | "warehouse" | "grave") {
                let item = Tag::Compound([
                    ("Slot".into(), Tag::Byte(0)),
                    ("id".into(), Tag::String("minecraft:stone".into())),
                    ("count".into(), Tag::Int(3)),
                    ("components".into(), Tag::Compound([
                        ("minecraft:custom_data".into(), Tag::Compound([
                            ("source".into(), Tag::String("minecolonies-test".into())),
                        ].into())),
                    ].into())),
                ].into());
                populated.insert("Items".into(), Tag::List(vec![item]));
            }
            for data in [default, populated] {
                let original = Tag::Compound(data);
                let bytes = fixture_nbt::write(&original);
                let decoded = fixture_nbt::read(&bytes);
                assert_eq!(decoded, original, "{name}");
            }
        }
    }

    #[test]
    fn new_compost_barrel_uses_java_nbt_names_types_and_defaults() {
        let nbt = new_compost_barrel();
        assert_eq!(nbt.get(&"items".into()), Some(&Tag::Int(0)));
        assert_eq!(nbt.get(&"timer".into()), Some(&Tag::Int(0)));
        assert_eq!(nbt.get(&"done".into()), Some(&Tag::Byte(0)));
        assert_eq!(nbt.len(), 3);
    }

    #[test]
    fn new_rack_uses_engine_item_storage_and_java_owner_position() {
        let nbt = new_rack();
        assert!(nbt.get(&"inventory".into()).is_none());
        assert_eq!(nbt.get(&"tagSIze".into()), Some(&Tag::Int(0)));
        assert_eq!(nbt.get(&"version".into()), Some(&Tag::Byte(0)));
        assert_eq!(nbt.get(&"inWarehouse".into()), Some(&Tag::Byte(0)));
        assert_eq!(nbt.get(&"pos".into()), Some(&Tag::Compound([
            ("x".into(), Tag::Int(0)), ("y".into(), Tag::Int(0)), ("z".into(), Tag::Int(0))
        ].into())));
    }

    #[test]
    fn simple_defaults_match_java_constructors() {
        let flag = simple_defaults("minecolonies:colony_banner").unwrap();
        assert_eq!(flag.get(&"colony".into()), Some(&Tag::Int(-1)));
        assert_eq!(flag.get(&"Patterns".into()), Some(&Tag::List(vec![])));
        assert_eq!(simple_defaults("minecolonies:colony_wall_banner"), Some(flag));
        let grave = simple_defaults("minecolonies:blockminecoloniesnamedgrave").unwrap();
        assert_eq!(grave.get(&"content".into()), Some(&Tag::List(vec![Tag::String("Unknown Citizen".into())])));
        let field = simple_defaults("minecolonies:blockhutfield").unwrap();
        assert_eq!(field.get(&"radius".into()), Some(&Tag::IntArray(vec![5; 4])));
        assert!(simple_defaults("minecolonies:other").is_none());
    }

    #[test]
    fn remaining_defaults_include_inherited_and_typed_java_fields() {
        let grave = simple_defaults("minecolonies:blockminecoloniesgrave").unwrap();
        assert_eq!(grave.get(&"tagSIze".into()), Some(&Tag::Int(3)));
        assert_eq!(grave.get(&"decaytimer".into()), Some(&Tag::Int(12000)));
        assert!(matches!(grave.get(&"inventory".into()), Some(Tag::List(slots)) if slots.len() == 54));
        let sign = simple_defaults("minecolonies:colonysign").unwrap();
        assert_eq!(sign.get(&"rotation".into()), Some(&Tag::Float(0.0f32.to_bits())));
        assert_eq!(sign.get(&"cachedabove".into()), Some(&Tag::Int(-1)));
        assert!(sign.get(&"pos".into()).is_none());
        for block in ["minecolonies:decorationcontroller", "minecolonies:blockhutplantationfield"] {
            let data = simple_defaults(block).unwrap();
            assert_eq!(data.get(&"blueprintDataProvider".into()), Some(&empty_blueprint()));
        }
    }

    #[test]
    fn building_inherits_rack_and_overwrites_version_type() {
        for (block, warehouse, kind) in [
            ("minecolonies:blockhutwarehouse", true, Some("minecolonies:warehouse")),
            ("minecolonies:blockpostbox", false, Some("minecolonies:postbox")),
            ("minecolonies:blockstash", false, Some("minecolonies:stash")),
            ("minecolonies:blockhuttownhall", false, None),
        ] {
            let data = new_building(block);
            assert_eq!(data.get(&"version".into()), Some(&Tag::Int(0)));
            assert_eq!(data.get(&"inWarehouse".into()), Some(&Tag::Byte(i8::from(warehouse))));
            assert_eq!(data.get(&"colony".into()), Some(&Tag::Int(0)));
            assert!(data.get(&"inventory".into()).is_none());
            assert!(matches!(data.get(&"blueprintDataProvider".into()), Some(Tag::Compound(_))));
            match kind {
                Some(kind) => assert_eq!(data.get(&"type".into()), Some(&Tag::String(kind.into()))),
                None => assert!(data.get(&"type".into()).is_none()),
            }
        }
    }

    #[test]
    fn rack_slots_are_sided_and_menu_is_opt_in() {
        let rack = rack_container(Some("minecraft:generic_9x3"));
        assert_eq!(rack.slots, 27);
        assert_eq!(rack.inputs, (0..27).collect::<Vec<_>>());
        assert_eq!(rack.outputs, rack.inputs);
        assert!(rack.faces.iter().all(|face| *face == rack.inputs));
        assert_eq!(rack.menu.as_deref(), Some("minecraft:generic_9x3"));
        assert!(rack_container(None).menu.is_none());
    }

    #[test]
    fn upgrade_controls_insert_limit_and_invalid_sizes_are_bounded() {
        let mut data = new_rack();
        assert_eq!(active_slots(&data), 27);
        for (upgrade, slots) in [(1, 36), (2, 45), (3, 54), (-1, 27), (99, 54)] {
            data.insert("tagSIze".into(), Tag::Int(upgrade));
            assert_eq!(active_slots(&data), slots);
        }
    }
}
