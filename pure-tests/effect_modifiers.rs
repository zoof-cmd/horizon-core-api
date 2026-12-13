use horizon_core_api_pure::effect_modifiers::{scaled_amount, reconciliation, Reconciliation};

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

#[test]
fn reconciliation_uses_actual_effect_after_cancellation_or_promotion() {
    assert_eq!(reconciliation(Some(0)), Reconciliation::Apply(0));
    assert_eq!(reconciliation(Some(3)), Reconciliation::Apply(3));
    assert_eq!(reconciliation(None), Reconciliation::Remove);
}
