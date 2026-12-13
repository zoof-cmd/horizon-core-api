use horizon_core_api_pure::recipe_type::RecipeType;

#[test]
fn recipe_type_retains_the_exact_requested_id() {
    let kind = RecipeType::new("example:press");
    assert_eq!(kind.id(), "example:press");
    assert_ne!(kind, RecipeType::new("example:mill"));
}
