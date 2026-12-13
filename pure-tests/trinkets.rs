use horizon_core_api_pure::trinkets::{Definitions, DropAction, DropRule, may_place};

#[test]
fn trinkets_merge_and_replace_slots_and_entities() {
    let mut d = Definitions::default();
    d.load("data/a/slots/hand/ring.json", r#"{"amount":2,"order":5,"validator_predicates":["a:one"]}"#).unwrap();
    d.load("data/b/slots/hand/ring.json", r#"{"amount":1,"validator_predicates":["b:two"]}"#).unwrap();
    d.load("data/a/entities/player.json", r#"{"entities":["minecraft:player"],"slots":["hand/ring"]}"#).unwrap();
    let slots = d.slots_for("minecraft:player");
    assert_eq!(slots[0].count, 2);
    assert_eq!(slots[0].validators, vec!["a:one", "b:two"]);
    d.load("data/c/slots/hand/ring.json", r#"{"replace":true,"amount":1,"validator_predicates":["c:three"]}"#).unwrap();
    assert_eq!(d.slots_for("minecraft:player")[0].count, 1);
    assert_eq!(d.slots_for("minecraft:player")[0].validators, vec!["c:three"]);
    d.load("data/a/slots/head/hat.json", r#"{"amount":1}"#).unwrap();
    d.load("data/b/entities/player.json", r#"{"replace":true,"entities":["minecraft:player"],"slots":["head/hat"]}"#).unwrap();
    assert_eq!(d.slots_for("minecraft:player")[0].id, "head/hat");
    assert_eq!(d.slots_for("minecraft:player").len(), 1);
}

#[test]
fn curios_operations_and_entities() {
    let mut d = Definitions::default();
    d.load("data/a/curios/slots/ring.json", r#"{"size":2,"order":7}"#).unwrap();
    d.load("data/b/curios/slots/ring.json", r#"{"operation":"add","size":3,"order":2}"#).unwrap();
    d.load("data/a/curios/entities/player.json", r#"{"entities":["minecraft:player"],"slots":["ring"]}"#).unwrap();
    let s = d.slots_for("minecraft:player");
    assert_eq!(s[0].id, "curios/ring");
    assert_eq!(s[0].count, 5);
    assert_eq!(s[0].order, 2);
}

#[test]
fn errors_include_path_and_tag_checks() {
    let mut d = Definitions::default();
    let err = d.load("data/a/unknown/ring.json", "{}").unwrap_err();
    assert!(err.to_string().contains("data/a/unknown/ring.json"));
    assert!(may_place("hand/ring", &["trinkets:hand/ring"]));
    assert!(may_place("curios/ring", &["curios:ring"]));
    assert!(may_place("curios/ring", &["curios:curio"]));
    assert!(!may_place("hand/ring", &["trinkets:head/hat"]));
}

#[test]
fn drop_rules_and_keep_inventory() {
    assert_eq!(DropRule::Default.resolve(true), DropAction::Keep);
    assert_eq!(DropRule::Default.resolve(false), DropAction::Drop);
    assert_eq!(DropRule::Keep.resolve(false), DropAction::Keep);
    assert_eq!(DropRule::Drop.resolve(true), DropAction::Drop);
    assert_eq!(DropRule::Destroy.resolve(true), DropAction::Destroy);
}

#[test]
fn curios_replace_resets_modifiers_and_creates_missing_slots() {
    let mut d = Definitions::default();
    d.load("data/a/curios/slots/ring.json", r#"{"size":3,"validators":["a:first"]}"#).unwrap();
    d.load("data/b/curios/slots/ring.json", r#"{"operation":"add","size":4}"#).unwrap();
    d.load("data/c/curios/slots/ring.json", r#"{"replace":true,"size":2,"validators":["b:second"]}"#).unwrap();
    d.load("data/a/curios/entities/player.json", r#"{"entities":["minecraft:player"],"slots":["ring","charm"]}"#).unwrap();
    let slots = d.slots_for("minecraft:player");
    let ring = slots.iter().find(|s| s.id == "curios/ring").unwrap();
    assert_eq!(ring.count, 2);
    assert_eq!(ring.validators, vec!["b:second"]);
    assert_eq!(slots.iter().find(|s| s.id == "curios/charm").unwrap().count, 1);
    assert_eq!(slots.iter().find(|s| s.id == "curios/charm").unwrap().validators, vec!["curios:tag"]);
}

#[test]
fn error_does_not_partially_change_definitions() {
    let mut d = Definitions::default();
    d.load("data/a/slots/hand/ring.json", r#"{"amount":2}"#).unwrap();
    d.load("data/a/entities/player.json", r#"{"entities":["minecraft:player"],"slots":["hand/ring"]}"#).unwrap();
    let error = d.load("data/b/slots/hand/ring.json", r#"{"amount":9,"drop_rule":"invalid"}"#).unwrap_err();
    assert!(error.to_string().contains("data/b/slots/hand/ring.json"));
    assert_eq!(d.slots_for("minecraft:player")[0].count, 2);
}

#[test]
fn resolved_entity_tags_and_group_order() {
    let mut d = Definitions::default();
    d.load("data/a/slots/head/group.json", r#"{"order":10}"#).unwrap();
    d.load("data/a/slots/hand/group.json", r#"{"order":1}"#).unwrap();
    d.load("data/a/slots/head/hat.json", "{}").unwrap();
    d.load("data/a/slots/hand/ring.json", "{}").unwrap();
    d.load("data/a/entities/player.json", r##"{"entities":["#a:humanoids"],"slots":["head/hat","hand/ring"]}"##).unwrap();
    assert!(d.slots_for("minecraft:player").is_empty());
    let slots = d.slots_for_with_tags("minecraft:player", &["a:humanoids"]);
    assert_eq!(slots.iter().map(|s| s.id.as_str()).collect::<Vec<_>>(), ["hand/ring", "head/hat"]);
}
