use horizon_core_api_pure::entity_type::EntityTypeBuilder;

#[test]
fn size_and_summon_policy_do_not_change_other_defaults() {
    let builder = EntityTypeBuilder::default().sized(1.25, 2.5).summonable(false);
    assert_eq!((builder.width, builder.height), (1.25, 2.5));
    assert!(!builder.summonable);
    assert_eq!((EntityTypeBuilder::default().width, EntityTypeBuilder::default().height), (0.6, 1.8));
}
#[test]
fn living_template_content_preserves_overrides_and_rejects_nonfinite() {
    use horizon_core_api_pure::entity_type::EntityTypeBuilder;
    let builder = EntityTypeBuilder::template("hca_consumer:probe_cat", "minecraft:cat")
        .attribute("minecraft:max_health", 30.0).shadow_radius(0.3);
    assert_eq!(builder.content_json().unwrap(), serde_json::json!({
        "template": "minecraft:cat", "attributes": {"minecraft:max_health": 30.0}, "shadow_radius": 0.3
    }));
    assert!(builder.attribute("minecraft:movement_speed", f64::NAN).content_json().is_err());
}
