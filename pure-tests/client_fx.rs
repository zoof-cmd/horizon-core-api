use horizon_core_api_pure::client_fx::{sprite_for_age, linear_volume};

#[test]
fn sprite_age_clamps_and_handles_empty_or_invalid_lifetime() {
    assert_eq!(sprite_for_age(0, 20, 0), None);
    assert_eq!(sprite_for_age(-1, 20, 4), Some(0));
    assert_eq!(sprite_for_age(10, 20, 4), Some(1));
    assert_eq!(sprite_for_age(20, 20, 4), Some(3));
    assert_eq!(sprite_for_age(99, 20, 4), Some(3));
    assert_eq!(sprite_for_age(1, 0, 4), None);
}

#[test]
fn linear_volume_clamps_time_and_rejects_nonfinite_values() {
    assert_eq!(linear_volume(0.2, 1.0, 5, 10), Some(0.6));
    assert_eq!(linear_volume(0.2, 1.0, 99, 10), Some(1.0));
    assert_eq!(linear_volume(0.2, 1.0, 0, 0), Some(1.0));
    assert_eq!(linear_volume(f32::NAN, 1.0, 0, 5), None);
    assert_eq!(linear_volume(-1.0, 1.0, 0, 5), None);
}
