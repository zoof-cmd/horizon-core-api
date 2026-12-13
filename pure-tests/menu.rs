use horizon_core_api_pure::menu::*;

fn menu() -> AbstractContainerMenu<&'static str> {
    let mut m = AbstractContainerMenu::new(2);
    for _ in 0..6 { m.add_slot(Slot::new(64)); }
    m
}
fn counts(m: &AbstractContainerMenu<&str>) -> Vec<u32> {
    m.slots.iter().map(|s| s.stack.as_ref().map_or(0, |s| s.count)).collect()
}

#[test]
fn merge_before_empty_and_respect_item_and_slot_limits() {
    let mut m = menu();
    m.slots[0].stack = Some(Stack::new("egg", 12, 16));
    m.slots[2].stack = Some(Stack::new("egg", 14, 16));
    m.slots[3].stack = Some(Stack::new("named egg", 2, 16));
    m.slots[4].limit = 4;
    m.slots[4].stack = Some(Stack::new("egg", 2, 16));
    assert_eq!(m.quick_move_stack(0).unwrap().count, 12);
    assert_eq!(counts(&m), [0, 0, 16, 2, 4, 8]);
    assert_eq!(m.quick_move_stack(5).unwrap().count, 8);
    assert_eq!(counts(&m), [8, 0, 16, 2, 4, 0]);
}

#[test]
fn reverse_merge_then_only_one_empty_and_keep_remainder() {
    let mut m = menu();
    m.slots[1].stack = Some(Stack::new("a", 20, 64));
    m.slots[5].limit = 3;
    m.slots[4].stack = Some(Stack::new("a", 60, 64));
    m.quick_move_stack(1).unwrap();
    assert_eq!(counts(&m), [0, 13, 0, 0, 64, 3]);
    m.slots[3].stack = Some(Stack::new("a", 10, 64));
    m.slots[4].stack = Some(Stack::new("a", 10, 64));
    m.quick_move_stack(1).unwrap();
    assert_eq!(counts(&m), [0, 0, 0, 10, 23, 3]);
}

#[test]
fn denied_invalid_and_half_open_ranges() {
    let mut m = menu();
    m.slots[0].may_place = |_| false;
    m.slots[1].limit = 0;
    m.slots[2].stack = Some(Stack::new("tool", 1, 1));
    assert!(m.quick_move_stack(2).is_none());
    m.slots[2].may_pickup = false;
    m.slots[1].limit = 64;
    assert!(m.quick_move_stack(2).is_none());
    let mut item = Stack::new("tool", 1, 1);
    assert!(!m.move_item_stack_to(&mut item, 1, 7, false));
    assert!(m.move_item_stack_to(&mut item, 2, 5, true));
    assert_eq!(counts(&m), [0, 0, 1, 0, 1, 0]);
}

#[test]
fn block_distance_and_machine_progress() {
    assert!(still_valid(true, [8.5, 0.5, 0.5], [0; 3], 8.0));
    assert!(!still_valid(true, [8.51, 0.5, 0.5], [0; 3], 8.0));
    assert!(!still_valid(false, [0.5; 3], [0; 3], 8.0));
    let mut data = ContainerData::new(1);
    let time = data.add_data_slot(20);
    assert!(data.set(time.0, 21));
    assert!(!data.set(time.0, 21));
    assert!(!data.set(2, 9));
    assert_eq!(data.get(1), Some(21));
}
