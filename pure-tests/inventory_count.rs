use horizon_core_api_pure::inventory_count::total;

#[test]
fn totals_empty_and_large_inventories_without_u32_overflow() {
    assert_eq!(total([]), 0);
    assert_eq!(total([5, 64, 3]), 72);
    assert_eq!(total([u32::MAX, 1]), u64::from(u32::MAX) + 1);
}
