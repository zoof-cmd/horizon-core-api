use horizon_core_api_pure::cca::{Keys, RegistryError, RespawnCopyStrategy::*};

#[test]
fn respawn_matrix() {
    for (policy, expected) in [
        (ALWAYS_COPY, [true, true, true, true]),
        (INVENTORY, [false, true, true, true]),
        (LOSSLESS_ONLY, [false, false, true, true]),
        (NEVER_COPY, [false, false, false, false]),
    ] {
        assert_eq!([(false,false), (false,true), (true,false), (true,true)]
            .map(|(lossless, keep)| policy.copies(lossless, keep)), expected);
    }
}

#[test]
fn aliases_share_one_factory_and_cannot_change_type_or_privacy() {
    let mut keys = Keys::default();
    let a = keys.get_or_create::<u32>("test:a/b", false).unwrap();
    let b = keys.get_or_create::<u32>("test:a/b", false).unwrap();
    a.value.set(42).unwrap();
    assert_eq!(b.value.get(), Some(&42));
    assert!(b.value.set(50).is_err());
    assert_eq!(keys.get_or_create::<u64>("test:a/b", false).err(), Some(RegistryError::TypeConflict));
    assert_eq!(keys.get_or_create::<u32>("test:a/b", true).err(), Some(RegistryError::AudienceConflict));
    for id in ["", "x", ":x", "a:", "a:b:c", "Test:id"] {
        assert_eq!(keys.get_or_create::<u32>(id, false).err(), Some(RegistryError::InvalidId));
    }
}
