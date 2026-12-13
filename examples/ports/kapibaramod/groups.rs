// Pure pack generator. `pure-tests/item_properties.rs` checks the shipped resources against it.
pub fn groups() -> [String; 2] {
    use horizon_core_api_pure::item_group::FabricItemGroup;
    let fruit = FabricItemGroup::builder().icon("kapibaramod:orange_fruit")
        .display_name("itemgroup.kapibaramod.orange_items")
        .entries(|e| e.add("kapibaramod:orange_fruit"));
    let wood = FabricItemGroup::builder().icon("kapibaramod:orangewood_wood")
        .display_name("itemgroup.kapibaramod.orangewood_blocks")
        .entries(|e| {
            e.add("kapibaramod:orangewood_wood");
            e.add("kapibaramod:orangewood_log");
            e.add("kapibaramod:orangewood_planks");
            e.add("kapibaramod:stripped_orangewood_log");
            e.add("kapibaramod:stripped_orangewood_wood");
            e.add("kapibaramod:orangewood_leaves");
        });
    [fruit.build().unwrap(), wood.build().unwrap()]
}
