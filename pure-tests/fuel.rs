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

#[test]
fn compost_chance_is_checked_and_replacement_is_atomic() {
    fuel::register_compost("example:leaves", 0.5).unwrap();
    assert!(fuel::register_compost("example:leaves", f32::NAN).is_err());
    assert!(fuel::register_compost("example:leaves", 1.1).is_err());
    assert_eq!(fuel::compost_chance("example:leaves"), Some(0.5));
    assert!(fuel::compost_layers(0.5).contains(r#""on_true":1"#));
    assert!(!fuel::compost_layers(0.0).contains("on_true"));
}
