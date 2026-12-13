use horizon_core_api_pure::entity_type::EntityTypeBuilder;

#[test]
fn size_and_summon_policy_do_not_change_other_defaults() {
    let builder = EntityTypeBuilder::default().sized(1.25, 2.5).summonable(false);
    assert_eq!((builder.width, builder.height), (1.25, 2.5));
    assert!(!builder.summonable);
    assert_eq!((EntityTypeBuilder::default().width, EntityTypeBuilder::default().height), (0.6, 1.8));
}
