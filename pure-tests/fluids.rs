use horizon_core_api_pure::fluids::*;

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
