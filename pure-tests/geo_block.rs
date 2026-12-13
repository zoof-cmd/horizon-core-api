use horizon_core_api_pure::geckolib::*;
use std::sync::Arc;

#[test]
fn cache_separates_dimensions_and_positions_and_forgets_unloads() {
    let cache = BlockInstanceCache::default();
    let lookup = |dim, x| cache.get_manager_for_id(BlockInstance::new(dim, [x, 0, 0]), None, |_| {});
    let a = lookup("a", 1);
    assert!(Arc::ptr_eq(&a, &lookup("a", 1)));
    assert!(!Arc::ptr_eq(&a, &lookup("b", 1)));
    assert!(!Arc::ptr_eq(&a, &lookup("a", 2)));
    cache.remove(BlockInstance::new("a", [1, 0, 0]));
    assert!(!Arc::ptr_eq(&a, &lookup("a", 1)));
}

#[test]
fn trigger_roundtrip_and_invalid_fields() {
    let at = BlockInstance::new("mod:level", [-301, 90, i32::MAX]);
    let msg = BlockTriggerMessage { at, controller: "head", name: "nod" };
    let wire = msg.encode().unwrap();
    let result = BlockTriggerMessage::decode(&wire).unwrap();
    assert_eq!(result.at, msg.at);
    assert_eq!((result.controller, result.name), ("head", "nod"));
    assert!(BlockTriggerMessage::decode(&(wire + "\0extra")).is_none());
    assert!(BlockTriggerMessage { name: "bad\0name", ..msg }.encode().is_none());
}

#[test]
fn facing_rotates_about_y() {
    assert_eq!(["north", "east", "south", "west", "up"].map(facing_rotation), [0., -90., 180., 90., 0.]);
}
