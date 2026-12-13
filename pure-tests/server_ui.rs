use horizon_core_api_pure::server_ui::{health_progress, progress_units, team_color};

#[test]
fn health_progress_is_clamped_and_rejects_invalid_values() {
    assert_eq!(health_progress(25.0, 100.0), Some(0.25));
    assert_eq!(health_progress(-1.0, 100.0), Some(0.0));
    assert_eq!(health_progress(150.0, 100.0), Some(1.0));
    assert_eq!(health_progress(1.0, 0.0), None);
    assert_eq!(health_progress(f32::NAN, 1.0), None);
    assert_eq!(health_progress(1.0, f32::INFINITY), None);
}

#[test]
fn progress_units_are_stable_and_finite() {
    assert_eq!(progress_units(0.25), Some(250_000));
    assert_eq!(progress_units(1.1), Some(1_000_000));
    assert_eq!(progress_units(-2.0), Some(0));
    assert_eq!(progress_units(f32::NAN), None);
}

#[test]
fn team_color_names_require_vanilla_spelling() {
    assert_eq!(team_color("dark_red"), Some("dark_red"));
    assert_eq!(team_color("reset"), Some("reset"));
    assert_eq!(team_color("Dark_Red"), None);
    assert_eq!(team_color("missing"), None);
}
