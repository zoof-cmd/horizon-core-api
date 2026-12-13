use horizon_core_api_pure::fuel;

#[test]
fn exact_ids_and_last_registration_win() {
    assert_eq!(fuel::ticks("example:coal"), None);
    fuel::register("example:coal", 80);
    fuel::register("example:wood", 20);
    fuel::register("example:coal", 100);
    assert_eq!(fuel::ticks("example:coal"), Some(100));
    assert_eq!(fuel::ticks("example:wood"), Some(20));
    assert_eq!(fuel::ticks("other:coal"), None);
}
