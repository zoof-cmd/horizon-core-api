use horizon_core_api_pure::gui::{fill_rect, scissor_rect};

#[test]
fn fill_normalizes_both_corner_orders() {
    assert_eq!(fill_rect(2, 3, 9, 11), [2.0, 3.0, 7.0, 8.0]);
    assert_eq!(fill_rect(9, 11, 2, 3), [2.0, 3.0, 7.0, 8.0]);
}

#[test]
fn scissor_keeps_inverted_bounds_empty() {
    assert_eq!(scissor_rect(9, 3, 2, 11), [9.0, 3.0, -7.0, 8.0]);
}

#[test]
fn extreme_integer_corners_do_not_overflow() {
    assert!(fill_rect(i32::MIN, 0, i32::MAX, 1)[2] > i32::MAX as f32);
}
