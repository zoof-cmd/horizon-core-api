use horizon_core_api_pure::deferred_register::DeferredRegister;

#[test]
fn declarations_preserve_order_namespace_and_refuse_duplicates() {
    let mut register = DeferredRegister::create("example");
    register.register("first", str::to_owned).unwrap();
    register.register("second", str::to_owned).unwrap();
    assert!(register.register("first", str::to_owned).is_err());
    assert!(register.register("other:thing", str::to_owned).is_err());
    assert_eq!(register.declarations(), ["example:first", "example:second"]);
}
