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
