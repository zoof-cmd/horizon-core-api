use horizon_core_api_pure::world::*;

#[test]
fn normalized_bounds_and_face_contact() {
    let unit = AABB::new([1., 0., 1.], [0., 1., 0.]);
    assert_eq!(unit.min, [0.; 3]);
    for i in 0..3 {
        let mut lower = [0.5; 3];
        lower[i] = 1.;
        assert!(!unit.intersects(AABB::new(lower, [2.; 3])));
        lower[i] -= 0.01;
        assert!(AABB::new(lower, [2.; 3]).intersects(unit));
    }
}

#[test]
fn negative_centers_and_java_integer_overflow() {
    assert_eq!(block_center([-2, 0, 7]), [-1.5, 0.5, 7.5]);
    assert_eq!(offset([i32::MAX, 1, -5], [1, -2, 5]), [i32::MIN, -1, 0]);
}

#[test]
fn reject_unknown_update_bits() {
    assert_eq!(UPDATE_ALL, 3);
    assert!(supported_flags(UPDATE_ALL | UPDATE_SKIP_ON_PLACE));
    for bits in [8, 1024, -1] {
        assert!(!supported_flags(bits | UPDATE_ALL));
    }
}
#[test]
fn attachment_update_runs_once_and_returns_separate_snapshot() {
    let mut calls = 0;
    let (mut stored, returned) = horizon_core_api_pure::world::prepare_attachment_update(vec![1], |mut value| {
        calls += 1;
        value.push(2);
        value
    });
    stored.push(3);
    assert_eq!(calls, 1);
    assert_eq!(returned, vec![1, 2]);
    assert_eq!(stored, vec![1, 2, 3]);
}
