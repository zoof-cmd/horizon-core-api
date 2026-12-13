use horizon_core_api_pure::deferred_register::DeferredRegister;
use horizon_core_api_pure::{bus::EventBus, registry::{self, RegistryKey, RegistryObject, RegisterEvent, Registry}};

const ITEMS: RegistryKey<String> = RegistryKey::new("item");
const BLOCKS: RegistryKey<String> = RegistryKey::new("block");

#[test]
fn binding_follows_owner_phase_and_supplier_order() {
    let bus = EventBus::new();
    let mut items = registry::DeferredRegister::create(ITEMS, "demo");
    let first = items.register("first", str::to_owned).unwrap();
    let alias = RegistryObject::of("demo:first", &items).unwrap();
    let second = items.register("second", move |_| format!("{}!", first.value())).unwrap();
    assert!(items.register("first", |_| panic!("duplicate")).is_err());
    items.register_on(&bus);
    for (key, owner) in [(BLOCKS, "demo"), (ITEMS, "other")] {
        RegisterEvent::dispatch(&bus, key, owner, |_, _| panic!("wrong phase")).unwrap();
    }
    assert!(!alias.is_present());
    let mut seen = Vec::new();
    RegisterEvent::dispatch(&bus, ITEMS, "demo", |_, v| { seen.push(v.clone()); Ok(()) }).unwrap();
    assert_eq!(seen, ["demo:first", "demo:first!"]);
    assert_eq!(alias.get_id(), "demo:first");
    assert_eq!(alias.holder().get(), "demo:first");
    assert!(second.is_bound());
    assert_eq!(second.key().registry, "item");
}

#[test]
#[should_panic(expected = "demo:early")]
fn early_access_names_the_entry() {
    let mut items = registry::DeferredRegister::create(ITEMS, "demo");
    items.register("early", str::to_owned).unwrap().get();
}

#[test]
fn rejected_entries_are_not_bound() {
    let mut items = registry::DeferredRegister::create(ITEMS, "demo");
    let h = items.register("lamp", str::to_owned).unwrap();
    assert!(items.apply(|_, _| Err("refused".into())).is_err());
    assert!(!h.is_bound());
}

#[test]
fn direct_and_deferred_entries_share_duplicate_checks() {
    let mut items = registry::DeferredRegister::create(ITEMS, "demo");
    let a = Registry::register_reference(&mut items, "demo:gem", "value".into()).unwrap();
    assert!(!a.is_bound());
    assert!(Registry::register(&mut items, "other:gem", "bad".into()).is_err());
    let bus = EventBus::new();
    items.register_on(&bus);
    bus.add_listener::<RegisterEvent<String>>(|e| {
        e.register(ITEMS, |helper| helper.register("demo:gem", "duplicate".into()));
    });
    assert!(RegisterEvent::dispatch(&bus, ITEMS, "demo", |_, _| Ok(())).is_err());
    assert_eq!(a.value(), "value");
}

#[test]
fn declarations_preserve_order_namespace_and_refuse_duplicates() {
    let mut register = DeferredRegister::create("example");
    register.register("first", str::to_owned).unwrap();
    register.register("second", str::to_owned).unwrap();
    assert!(register.register("first", str::to_owned).is_err());
    assert!(register.register("other:thing", str::to_owned).is_err());
    assert_eq!(register.declarations(), ["example:first", "example:second"]);
}
