use horizon_core_api_pure::fluids::*;

#[test]
fn interactions_are_directional_and_only_match_neighbors() {
    let mut rules = FluidInteractionRegistry::default();
    rules.add_interaction("demo:oil", "minecraft:lava", "demo:tar");
    let result = |other| rules.result("demo:oil", [0; 3], "minecraft:lava", other);
    assert_eq!(result([0, -1, 0]), Some("demo:tar"));
    assert_eq!(result([0, 0, 0]), None);
    assert_eq!(result([1, 1, 0]), None);
    assert_eq!(result([i32::MIN; 3]), None);
    assert_eq!(rules.result("minecraft:lava", [0; 3], "demo:oil", [1, 0, 0]), None);
}

#[test]
fn conversion_never_rounds_up_or_overflows() {
    assert_eq!(to_droplets(1000), FluidConstants::BUCKET);
    assert_eq!(to_millibuckets(81_080), Some(1000));
    assert_eq!(to_millibuckets(80), Some(0));
    assert_eq!(to_millibuckets(to_droplets(u32::MAX)), Some(u32::MAX));
    assert_eq!(to_millibuckets(u64::MAX), None);
}

#[test]
fn simulation_and_partial_transfers_preserve_variant_and_capacity() {
    let mut tank = FluidTank::new(1000);
    let oil = ("oil", 1);
    assert_eq!(tank.fill(&oil, 750, true), 750);
    assert_eq!(tank.fluid(), None);
    assert_eq!(tank.fill(&oil, 750, false), 750);
    assert_eq!(tank.fill(&("oil", 2), 500, false), 0);
    assert_eq!(tank.fill(&oil, 500, false), 250);
    assert_eq!(tank.drain(400, true), Some((oil, 400)));
    assert_eq!(tank.amount(), 1000);
    assert_eq!(tank.drain(1200, false), Some((oil, 1000)));
    assert_eq!(tank.drain(1, true), None);
    assert_eq!(tank.fill(&("water", 0), 1, false), 1);
}

#[test]
fn fabric_storage_keeps_sub_millibucket_amounts() {
    let mut storage = SingleFluidStorage::new(FluidConstants::BUCKET);
    assert_eq!(storage.insert(&"oil", 80, false), 80);
    assert_eq!(storage.extract(&"water", 80, false), 0);
    assert_eq!(storage.insert(&"oil", u64::MAX, true), 80920);
    assert_eq!(storage.extract(&"oil", 81, false), 80);
    assert_eq!(storage.fluid(), None);
}

#[test]
fn source_and_flow_share_replacement_rules() {
    let mut oil = FlowingFluid::new("demo", "oil");
    assert_eq!(oil.get_flowing(), "demo:flowing_oil");
    assert_eq!(oil.bucket_item().unwrap().0, "demo:oil_bucket");
    assert!(!oil.can_be_replaced_with(oil.get_flowing(), true));
    assert!(!oil.can_be_replaced_with(oil.get_source(), true));
    assert!(!oil.can_be_replaced_with("minecraft:water", false));
    assert!(oil.can_be_replaced_with("minecraft:water", true));
    oil.bucket = false;
    assert!(oil.bucket_item().is_none());
    assert!(oil.check().is_ok());
    oil.drop_off = 8;
    assert!(oil.check().is_err());
    oil.drop_off = 1;
    oil.slope_find_distance = 5;
    assert!(oil.check().is_err());
}
