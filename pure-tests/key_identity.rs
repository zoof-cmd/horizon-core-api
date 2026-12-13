use horizon_core_api_pure::key_identity::KeyIdentity;

#[test]
fn owner_and_mapping_id_are_owned_and_both_distinguish_keys() {
    let mut owner = String::from("one");
    let id = String::from("open");
    let key = KeyIdentity::new(&owner, &id);
    owner.clear();
    assert_eq!(key.owner, "one");
    assert_ne!(key, KeyIdentity::new("two", "open"));
    assert_ne!(key, KeyIdentity::new("one", "close"));
    assert_eq!(key.clone(), key);
}
