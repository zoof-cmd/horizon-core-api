use horizon_core_api_pure::message_phase::{dispatch_game, receive_kind, ReceiveKind};
use std::cell::RefCell;

#[test]
fn receive_routes_system_and_overlay_to_game_otherwise_chat() {
    assert_eq!(receive_kind(true), ReceiveKind::Game);
    assert_eq!(receive_kind(false), ReceiveKind::Chat);
}

#[test]
fn game_veto_skips_modification_and_notification() {
    let calls = RefCell::new(Vec::new());
    let mut text = String::from("before");
    assert!(!dispatch_game(&mut text,
        |_| { calls.borrow_mut().push("allow"); false },
        |_| calls.borrow_mut().push("modify"),
        |_| calls.borrow_mut().push("notify")));
    assert_eq!(text, "before");
    assert_eq!(*calls.borrow(), ["allow"]);
}

#[test]
fn game_modification_precedes_notification() {
    let calls = RefCell::new(Vec::new());
    let mut text = String::from("before");
    assert!(dispatch_game(&mut text,
        |_| { calls.borrow_mut().push("allow"); true },
        |text| { calls.borrow_mut().push("modify"); text.push_str(" after"); },
        |text| { calls.borrow_mut().push("notify"); assert_eq!(text, "before after"); }));
    assert_eq!(*calls.borrow(), ["allow", "modify", "notify"]);
}
