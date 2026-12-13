use horizon_core_api_pure::entity_data::*;

#[test]
fn terminator_is_never_allocated() {
    let mut schema = Schema::default();
    for id in 0..=254 {
        assert_eq!(schema.allocate::<bool>(), Ok(id));
    }
    assert_eq!(schema.allocate::<bool>(), Err(SchemaError::Exhausted));
    assert_eq!(schema.define::<bool>(255), Err(SchemaError::Missing));
}

#[test]
fn defaults_are_required_once_and_type_checked() {
    let mut schema = Schema::default();
    let id = schema.allocate::<i32>().unwrap();
    assert_eq!(schema.define::<f32>(id), Err(SchemaError::WrongType));
    assert_eq!(schema.finish(), Err(SchemaError::Missing));
    schema.define::<i32>(id).unwrap();
    assert_eq!(schema.define::<i32>(id), Err(SchemaError::Duplicate));
    assert_eq!(schema.finish(), Ok(()));
}
