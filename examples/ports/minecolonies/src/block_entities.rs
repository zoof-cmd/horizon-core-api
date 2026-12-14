//! MineColonies block-entity registrations. Payloads remain raw NBT compounds,
//! preserving unknown Java keys; behavior and inventory capabilities are not yet ported.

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
    for (id, blocks) in [
        ("barrel", &["barrel_block"][..]),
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
