use horizon_core_api_pure::wood::SignPlan;

#[test]
fn selects_paired_templates_and_retains_ids() {
    let standing = SignPlan::new("example:elm_sign", "example:elm_wall_sign", "example:elm", false);
    assert_eq!(standing.templates(), ("minecraft:oak_sign", "minecraft:oak_wall_sign"));
    assert_eq!(standing.wall_id, "example:elm_wall_sign");
    let hanging = SignPlan::new("example:elm_hanging_sign", "example:elm_wall_hanging_sign", "example:elm", true);
    assert_eq!(hanging.templates(), ("minecraft:oak_hanging_sign", "minecraft:oak_wall_hanging_sign"));
}
