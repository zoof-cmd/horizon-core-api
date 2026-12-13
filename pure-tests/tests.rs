//! Tests of what can break in the core: order, priority, reentrancy, type separation.

use horizon_core_api_pure::bus::{BusEvent, EventBus, EventPriority};
use horizon_core_api_pure::event::Event;
use horizon_core_api_pure::support::SUPPORT;
use std::sync::{Arc, Mutex};

type Callback = dyn Fn(&mut Vec<&'static str>) + Send + Sync;

#[test]
fn event_calls_listeners_in_registration_order() {
    let event: Event<Callback> = Event::new();
    event.register_arc(Arc::new(|log: &mut Vec<&'static str>| log.push("a")));
    event.register_arc(Arc::new(|log: &mut Vec<&'static str>| log.push("b")));
    let mut log = Vec::new();
    for l in event.listeners() {
        l(&mut log);
    }
    assert_eq!(log, ["a", "b"]);
}

#[test]
fn event_listener_registered_during_dispatch_runs_next_time() {
    static EVENT: Event<Callback> = Event::new();
    EVENT.register_arc(Arc::new(|log: &mut Vec<&'static str>| {
        log.push("first");
        if log.len() == 1 {
            EVENT.register_arc(Arc::new(|log: &mut Vec<&'static str>| log.push("late")));
        }
    }));
    let mut log = Vec::new();
    for l in EVENT.listeners() {
        l(&mut log);
    }
    assert_eq!(log, ["first"]);
    let mut log = Vec::new();
    for l in EVENT.listeners() {
        l(&mut log);
    }
    assert_eq!(log, ["first", "late"]);
}

struct Ping;
impl BusEvent for Ping {
    type Args<'a> = &'a mut Vec<&'static str>;
}

struct Pong;
impl BusEvent for Pong {
    type Args<'a> = &'a mut Vec<&'static str>;
}

#[test]
fn bus_orders_by_priority_then_registration() {
    let bus = EventBus::new();
    bus.add_listener::<Ping>(|log| log.push("normal 1"));
    bus.add_listener_with_priority::<Ping>(EventPriority::Lowest, |log| log.push("lowest"));
    bus.add_listener_with_priority::<Ping>(EventPriority::Highest, |log| log.push("highest"));
    bus.add_listener::<Ping>(|log| log.push("normal 2"));
    let mut log = Vec::new();
    bus.post::<Ping>(&mut &mut log);
    assert_eq!(log, ["highest", "normal 1", "normal 2", "lowest"]);
}

#[test]
fn bus_keeps_event_types_apart() {
    let bus = EventBus::new();
    bus.add_listener::<Ping>(|log| log.push("ping"));
    let mut log = Vec::new();
    bus.post::<Pong>(&mut &mut log);
    assert!(log.is_empty());
    assert!(bus.has_listener::<Ping>());
    assert!(!bus.has_listener::<Pong>());
}

#[test]
fn bus_listener_may_borrow_the_posted_args() {
    // Args that borrow a caller's local, as the game's host is borrowed during a hook.
    struct Counted;
    impl BusEvent for Counted {
        type Args<'a> = &'a Mutex<u32>;
    }
    let bus = EventBus::new();
    bus.add_listener::<Counted>(|n| *n.lock().unwrap() += 1);
    let local = Mutex::new(0);
    bus.post::<Counted>(&mut &local);
    bus.post::<Counted>(&mut &local);
    assert_eq!(*local.lock().unwrap(), 2);
}

#[test]
fn support_rows_are_unique_and_filled() {
    for (i, row) in SUPPORT.iter().enumerate() {
        assert!(!row.behaviour.is_empty() && !row.unblocked_by.is_empty(), "{}", row.api);
        assert!(SUPPORT[..i].iter().all(|r| r.api != row.api), "duplicate row {}", row.api);
    }
}

#[test]
fn breeding_support_does_not_claim_a_constructed_child() {
    let row = SUPPORT.iter().find(|row| row.api == "forge::BabyEntitySpawnEvent").unwrap();
    assert!(row.behaviour.contains("before construction"));
    assert!(row.behaviour.contains("Cancellation"));
}

#[test]
fn knockback_support_documents_timing_and_source() {
    let row = SUPPORT.iter().find(|row| row.api == "forge::LivingKnockBackEvent").unwrap();
    assert!(row.behaviour.contains("before resistance"));
    assert!(row.behaviour.contains("current push"));
}

#[test]
fn handled_interaction_skips_later_listeners() {
    type Check = dyn Fn(&mut Vec<u8>) -> bool + Send + Sync;
    let event: Event<Check> = Event::new();
    let mut seen = Vec::new();
    assert!(!event.any_listener(|f| f(&mut seen)));
    for (id, handles) in [(1, false), (2, true), (3, false)] {
        event.register_arc(Arc::new(move |out| { out.push(id); handles }));
    }
    assert!(event.any_listener(|f| f(&mut seen)));
    assert_eq!(seen, [1, 2]);
}

#[test]
fn failed_reload_preserves_last_valid_catalog() {
    use horizon_core_api_pure::catalog::Catalog;
    let data = Catalog::new(vec!["old"]);
    let reading = data.snapshot();
    assert_eq!(data.reload(|| Err("unknown slot")), Err("unknown slot"));
    assert!(Arc::ptr_eq(&reading, &data.snapshot()));
    data.reload(|| Ok::<_, ()>(vec!["new"])).unwrap();
    assert_eq!(&*reading, &["old"]);
    assert_eq!(&*data.snapshot(), &["new"]);
}

#[test]
fn cancelled_attack_can_be_observed_and_restored_in_priority_order() {
    struct Attack;
    impl BusEvent for Attack {
        type Args<'a> = (bool, Vec<u8>);
        fn is_cancelled(args: &Self::Args<'_>) -> bool { args.0 }
    }
    let bus = EventBus::new();
    bus.add_listener_with_priority::<Attack>(EventPriority::Highest, |a| a.0 = true);
    bus.add_listener_with_priority::<Attack>(EventPriority::High, |_| panic!("cancelled"));
    bus.add_listener_receiving_cancelled::<Attack>(EventPriority::Normal, |a| {
        assert!(a.0); a.1.push(1); a.0 = false;
    });
    bus.add_listener_with_priority::<Attack>(EventPriority::Low, |a| a.1.push(2));
    let mut hit = (false, vec![]);
    bus.post::<Attack>(&mut hit);
    assert_eq!(hit, (false, vec![1, 2]));
}
