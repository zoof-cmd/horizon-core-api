//! MineColonies block-entity registrations. Payloads remain raw NBT compounds,
//! preserving unknown Java keys; behavior and inventory capabilities are not yet ported.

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

struct CompostBarrel;

#[mod_api::horizon_part]
impl mod_api::BlockPart for CompostBarrel {}

#[mod_api::horizon_part]
impl mod_api::BlockEntityPart for CompostBarrel {
    fn block_entity(
        &self,
        _: mod_api::LevelSide<'_>,
        event: &mut mod_api::BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        (event.block == "minecolonies:barrel_block").then(new_compost_barrel)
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
    let barrel = r.block_entity_type("barrel").blocks(&["barrel_block"]).build();
    r.block_entity_part(&barrel, CompostBarrel).expect("barrel part registration");
    for (id, blocks) in [
        ("colony_flag", &["colony_banner", "colony_wall_banner"][..]),
        ("colonysign", &["colonysign"][..]),
        ("composteddirt", &["composted_dirt"][..]),
        ("decorationcontroller", &["decorationcontroller"][..]),
        ("enchanter", &["blockhutenchanter"][..]),
        ("grave", &["blockminecoloniesgrave"][..]),
        ("namedgrave", &["blockminecoloniesnamedgrave"][..]),
        ("plantationfield", &["blockhutplantationfield"][..]),
        ("rack", &["blockminecoloniesrack"][..]),
        ("scarecrow", &["blockhutfield"][..]),
        ("stash", &["blockstash"][..]),
        ("warehouse", &["blockhutwarehouse"][..]),
    ] {
        r.block_entity_type(id).blocks(blocks).build();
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_compost_barrel_uses_java_nbt_names_types_and_defaults() {
        let nbt = new_compost_barrel();
        assert_eq!(nbt.get(&"items".into()), Some(&Tag::Int(0)));
        assert_eq!(nbt.get(&"timer".into()), Some(&Tag::Int(0)));
        assert_eq!(nbt.get(&"done".into()), Some(&Tag::Byte(0)));
        assert_eq!(nbt.len(), 3);
    }
}
