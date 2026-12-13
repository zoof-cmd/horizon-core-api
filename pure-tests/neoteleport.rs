extern crate horizon_core_api_pure as horizon_core_api;
#[path = "../examples/ports/neoteleport/src/teleport_helper.rs"]
mod teleport_helper;
#[path = "../examples/ports/neoteleport/src/teleport_data_manager.rs"]
mod teleport_data_manager;
use std::time::{Instant, Duration};
use teleport_helper::*;
use teleport_data_manager::*;

#[test]
fn separate_directions_share_cooldown_and_accept_normal_first() {
    let now = Instant::now();
    let mut h = TeleportHelper::default();
    h.request(1, 2, true, now).unwrap();
    assert_eq!(h.request(1, 2, false, now + Duration::from_secs(4)), Err(1));
    h.request(1, 2, false, now + Duration::from_secs(5)).unwrap();
    assert!(!h.take(2).unwrap().here);
    assert!(h.take(2).unwrap().here);
    assert!(h.take(2).is_none());
}

#[test]
fn expiration_and_disconnect() {
    let mut h = TeleportHelper::default();
    let now = Instant::now();
    let timeout = Duration::from_secs(30);
    h.request(1, 2, true, now).unwrap();
    h.request(3, 4, false, now).unwrap();
    h.disconnect(3);
    assert!(h.expire(now + timeout, timeout).is_empty());
    let expired = h.expire(now + timeout + Duration::from_millis(1), timeout);
    assert_eq!(expired.len(), 1);
    assert_eq!(expired[0].target, 2);
    assert!(h.last.is_empty());
}

#[test]
fn utf16_bounds_and_storage_round_trip() {
    assert!(valid_name(&"🌕".repeat(16)));
    assert!(!valid_name(&"🌕".repeat(17)));
    for name in ["", "/", "a\\b", "a.b", "%s", "x\ty"] { assert!(!valid_name(name)); }
    let p = TeleportLocation { dimension: "minecraft:the_nether".into(), pos: [1.5, 80., -54.], rotation: [-80., 12.] };
    let mut places = Places::new();
    places.insert((Some(u128::MAX), "my home".into()), p.clone());
    places.insert((None, "my home".into()), p);
    let encoded = encode(&places);
    assert_eq!(decode(&encoded), Some(places));
    assert!(decode(&encoded.replace("1.5", "NaN")).is_none());
    assert!(decode(&encoded.repeat(2)).is_none());
}

#[test]
fn persisted_limits_and_separate_owners() {
    let dir = std::env::temp_dir().join(format!("hca-neoteleport-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    std::fs::write(dir.join("config.json"), r#"{"maxHomes":1,"language":"en_us"}"#).unwrap();
    let mut m = TeleportDataManager::load(dir.clone()).unwrap();
    assert_eq!(m.timeout, 30);
    let p = TeleportLocation { dimension: "minecraft:overworld".into(), pos: [0.;3], rotation: [0.;2] };
    for who in [Some(1), Some(2), None] { m.edit(who, "base", Some(p.clone())).unwrap(); }
    assert!(m.edit(Some(1), "another", Some(p.clone())).is_err());
    assert!(m.edit(None, "base", Some(p)).is_err());
    m.edit(Some(2), "base", None).unwrap();
    assert_eq!(TeleportDataManager::load(dir.clone()).unwrap().places.len(), 2);
    assert!(m.text("home.set", "base").contains("base"));
    std::fs::remove_dir_all(dir).unwrap();
}
