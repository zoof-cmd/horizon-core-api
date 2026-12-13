use horizon_core_api_pure::energy::EnergyStorage;

#[test]
fn simulation_matches_commit_without_changing_balance() {
    let mut cell = EnergyStorage::new(20, 15, 7);
    assert_eq!(cell.receive_energy(21, true), 15);
    assert_eq!(cell.get_energy_stored(), 0);
    assert_eq!(cell.receive_energy(21, false), 15);
    assert_eq!(cell.receive_energy(10, false), 5);
    assert_eq!(cell.extract_energy(10, true), 7);
    assert_eq!(cell.get_energy_stored(), 20);
    assert_eq!(cell.extract_energy(10, false), 7);
    assert_eq!(cell.extract_energy(2, false), 2);
    assert_eq!(cell.get_energy_stored(), 11);
}

#[test]
fn restore_and_one_way_limits() {
    let mut cell = EnergyStorage::new(u32::MAX, 0, u32::MAX);
    cell.restore(i64::MAX);
    assert_eq!(cell.extract_energy(u32::MAX, false), u32::MAX);
    assert_eq!(cell.receive_energy(1, false), 0);
    cell.restore(-10);
    assert_eq!(cell.get_energy_stored(), 0);
    let mut sink = EnergyStorage::new(1, 1, 0);
    assert_eq!(sink.receive_energy(1, false), 1);
    assert_eq!(sink.extract_energy(1, false), 0);
}
