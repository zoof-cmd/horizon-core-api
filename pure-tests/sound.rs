use horizon_core_api_pure::sound::SoundEvent;

#[test]
fn variable_range_keeps_the_exact_resource_identifier() {
    let sound = SoundEvent::create_variable_range_event("demo:bell.ring");
    assert_eq!(sound.id(), "demo:bell.ring");
    assert_eq!(sound.clone(), sound);
}
