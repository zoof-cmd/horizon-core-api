use horizon_core_api_pure::effect_modifiers::scaled_amount;

#[test]
fn amplifier_scales_modifier_and_rejects_invalid_values() {
    assert_eq!(scaled_amount(0.5, 0), Some(0.5));
    assert_eq!(scaled_amount(-0.25, 3), Some(-1.0));
    assert_eq!(scaled_amount(0.5, 255), Some(128.0));
    assert_eq!(scaled_amount(1.0, -1), None);
    assert_eq!(scaled_amount(1.0, 256), None);
    assert_eq!(scaled_amount(f64::INFINITY, 0), None);
    assert_eq!(scaled_amount(f64::MAX, 1), None);
}
