use horizon_core_api_pure::gui::{fill_rect, scissor_rect};
use horizon_core_api_pure::chat_formatting::ChatFormatting;
use horizon_core_api_pure::gui::IdClaims;

#[test]
fn hud_edits_are_per_id_and_last_edit_wins() {
    let mut edits = horizon_core_api_pure::gui::HudEdits::default();
    assert_eq!(edits.get("hotbar"), None);
    edits.set("hotbar", Some(1));
    edits.set("chat", Some(2));
    edits.set("hotbar", None);
    assert_eq!(edits.get("hotbar"), Some(&None));
    assert_eq!(edits.get("chat"), Some(&Some(2)));
    edits.set("hotbar", Some(3));
    assert_eq!(edits.get("hotbar"), Some(&Some(3)));
}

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

#[test]
fn formatting_colors_are_vanilla_names_and_styles_are_not_colors() {
    assert_eq!(ChatFormatting::DarkAqua.color_name(), Some("dark_aqua"));
    assert_eq!(ChatFormatting::LightPurple.color_name(), Some("light_purple"));
    assert_eq!(ChatFormatting::Bold.color_name(), None);
    assert_eq!(ChatFormatting::Reset.color_name(), None);
}

#[test]
fn ids_are_claimed_once_and_registries_are_independent() {
    let range = IdClaims::new();
    let tint = IdClaims::new();
    assert!(range.claim("demo:value"));
    assert!(!range.claim("demo:value"));
    assert!(tint.claim("demo:value"));
}
#[test]
fn item_decoration_forwards_count_override_and_position_once() {
    use horizon_core_api_pure::gui::item_decorations;
    for expected in [None, Some(""), Some("99")] {
        let mut calls = 0;
        item_decorations(&42, [1.5, -2.0], expected, |stack, at, text| {
            calls += 1;
            assert_eq!((*stack, at, text), (42, [1.5, -2.0], expected));
        });
        assert_eq!(calls, 1);
    }
}
