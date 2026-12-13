use horizon_core_api_pure::slider::Slider;

#[test]
fn click_drag_and_release_clamp_to_track() {
    let mut slider = Slider::new([10.0, 20.0, 108.0, 20.0], 0.5);
    assert!(!slider.press([0.0, 0.0]));
    assert!(slider.press([14.0, 25.0]));
    assert_eq!(slider.value(), 0.0);
    assert!(slider.drag(114.0));
    assert_eq!(slider.value(), 1.0);
    assert!(slider.release());
    assert!(!slider.drag(14.0));
    assert_eq!(slider.value(), 1.0);
}

#[test]
fn keyboard_requires_focus_and_clamps_at_ends() {
    let mut slider = Slider::new([0.0, 0.0, 108.0, 20.0], 0.99);
    assert!(!slider.key_right());
    assert!(slider.press([103.0, 5.0]));
    assert!(slider.key_right());
    assert_eq!(slider.value(), 1.0);
    assert!(slider.key_left());
    assert!(slider.value() < 1.0);
    slider.set_focused(false);
    assert!(!slider.key_left());
}

#[test]
fn nonfinite_values_and_degenerate_tracks_are_safe() {
    let mut slider = Slider::new([0.0, 0.0, 8.0, 20.0], f64::NAN);
    assert_eq!(slider.value(), 0.0);
    slider.set_value(f64::INFINITY);
    assert_eq!(slider.value(), 0.0);
    assert!(slider.press([2.0, 2.0]));
    assert_eq!(slider.value(), 0.0);
    assert!(!slider.drag(f32::NAN));
}
