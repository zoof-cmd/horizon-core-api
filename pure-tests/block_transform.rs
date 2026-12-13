use horizon_core_api_pure::block_transform::stripped_state;

#[test]
fn strips_carry_axis_but_not_unrelated_properties() {
    assert_eq!(stripped_state("a:log[axis=x,waterlogged=false]", "a:stripped"), "a:stripped[axis=x]");
    assert_eq!(stripped_state("a:log[waterlogged=false,axis=z]", "a:stripped"), "a:stripped[axis=z]");
    assert_eq!(stripped_state("a:block", "a:stripped"), "a:stripped");
}
