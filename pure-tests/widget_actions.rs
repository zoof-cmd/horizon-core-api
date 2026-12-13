use horizon_core_api_pure::widget_actions::ButtonActions;
use std::sync::{Arc, Mutex};

#[test]
fn only_matching_button_fires_and_replacement_wins() {
    let calls = Arc::new(Mutex::new(Vec::new()));
    let mut actions = ButtonActions::default();
    let log = calls.clone();
    actions.insert(7, move || log.lock().unwrap().push("old"));
    let log = calls.clone();
    actions.insert(7, move || log.lock().unwrap().push("new"));
    assert!(!actions.press(&8));
    assert!(actions.press(&7));
    assert!(actions.press(&7));
    assert_eq!(*calls.lock().unwrap(), ["new", "new"]);
}
