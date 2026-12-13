use horizon_core_api_pure::mob_ai::{FollowDistance, TameState};

#[test]
fn ownership_and_sit_order_survive_state_updates() {
    let mut state = TameState::default();
    assert_eq!(state.owner, None);
    assert!(!state.ordered_to_sit);
    state.tame(u128::MAX);
    state.ordered_to_sit = true;
    assert_eq!(state.owner, Some(u128::MAX));
    assert!(state.ordered_to_sit);
}

#[test]
fn follow_has_distinct_start_stop_and_teleport_thresholds() {
    let d = FollowDistance::new(10.0, 2.0).unwrap();
    assert!(!d.should_start(100.0));
    assert!(d.should_start(100.01));
    assert!(!d.should_continue(4.0));
    assert!(d.should_continue(4.01));
    assert!(!d.should_teleport(144.0));
    assert!(d.should_teleport(144.01));
    assert!(!d.should_start(f64::NAN));
    assert!(FollowDistance::new(f64::INFINITY, 1.0).is_none());
    assert!(FollowDistance::new(1.0, 2.0).is_none());
}
