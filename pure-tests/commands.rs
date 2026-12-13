use horizon_core_api_pure::command::*;

#[test]
fn flatten_and_dispatch() {
    let tree = literal("hca_ping")
        .then(argument("n", integer(0, 10)).executes(|ctx| ctx.get_integer("n").unwrap() + 1))
        .then(literal("help").requires(2).executes(|_| 77));
    assert_eq!(tree.usages().unwrap(), vec![("hca_ping <n:integer>".into(), 0), ("hca_ping help".into(), 2)]);
    assert_eq!(tree.execute(&["hca_ping"], &[("n", Value::Integer(4))], 0), Ok(5));
    assert_eq!(tree.execute(&["hca_ping", "help"], &[], 2), Ok(77));
    assert_eq!(tree.execute(&["hca_ping", "help"], &[], 1), Err(Error::Permission));
    assert_eq!(tree.execute(&["hca_ping"], &[("n", Value::Integer(11))], 0), Err(Error::InvalidArgument("n".into())));
    assert_eq!(tree.execute(&["hca_ping"], &[("n", Value::Word("bad".into()))], 0), Err(Error::InvalidArgument("n".into())));
    assert_eq!(tree.execute(&["hca_ping"], &[], 0), Err(Error::NoMatch));
}

#[test]
fn invalid_sdk_shapes_are_rejected() {
    let tree = literal("x").then(argument("n", integer(0, 1)).then(literal("later").executes(|_| 1)));
    assert_eq!(tree.usages(), Err(Error::UnsupportedShape));
    assert!(integer(2, 1).parse("2").is_err());
    assert_eq!(integer(-2, 2).parse("-2"), Ok(Value::Integer(-2)));
    assert!(integer(-2, 2).parse("3").is_err());
    assert_eq!(boolean().parse("true"), Ok(Value::Boolean(true)));
    assert!(boolean().parse("yes").is_err());
    assert!(float().parse("NaN").is_err());
}

#[test]
fn typed_getters_retain_values() {
    let tree = literal("x").then(argument("word", word()).then(
        argument("number", float()).then(argument("flag", boolean()).then(
            argument("pos", block_pos()).executes(|ctx| {
                assert_eq!(ctx.get_word("word"), Some("hi"));
                assert_eq!(ctx.get_float("number"), Some(1.5));
                assert_eq!(ctx.get_boolean("flag"), Some(true));
                assert_eq!(ctx.get_block_pos("pos"), Some([1, 2, 3]));
                assert_eq!(ctx.get_integer("word"), None);
                42
            })
        ))
    ));
    assert_eq!(tree.execute(&["x"], &[("word", Value::Word("hi".into())), ("number", Value::Float(1.5)), ("flag", Value::Boolean(true)), ("pos", Value::BlockPos([1, 2, 3]))], 0), Ok(42));
}
