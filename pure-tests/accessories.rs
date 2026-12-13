use horizon_core_api_pure::trinkets::*;

#[test]
fn prefixed_trinkets_merge_and_copy_policy() {
    let mut d = Definitions::default();
    d.load("data/a/trinkets/slots/hand/ring.json", r#"{"amount":2}"#).unwrap();
    d.load("data/b/trinkets/slots/hand/ring.json", r#"{"amount":1}"#).unwrap();
    d.load("data/a/trinkets/entities/player.json", r#"{"entities":["minecraft:player"],"slots":["hand/ring"]}"#).unwrap();
    d.load("data/a/curios/slots/charm.json", r#"{"drop_rule":"destroy","entities":["minecraft:player"]}"#).unwrap();
    let slots = d.slots_for("minecraft:player");
    assert_eq!(slots.len(), 2);
    let ring = slots.iter().find(|s| s.id == "hand/ring").unwrap();
    assert_eq!(ring.count, 2);
    assert_eq!(ring.drop_rule.resolve(false), DropAction::Drop);
    assert_eq!(ring.drop_rule.resolve(true), DropAction::Keep);
    assert_eq!(slots.iter().find(|s| s.id == "curios/charm").unwrap().drop_rule.resolve(true), DropAction::Destroy);
}
