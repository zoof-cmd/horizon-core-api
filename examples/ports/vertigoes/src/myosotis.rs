//! Player-break drop data from MyosotisBlock and PottedMyosotisBlock.
use horizon_core_api::components::DataComponentType;
use mod_api::{BlockDropsEvent, Compound, Flow, ItemKey, LevelRandomHost, Registrar, Tag};
use std::sync::OnceLock;

static MYOSOTIS_ITEM: OnceLock<ItemKey> = OnceLock::new();
static CUSTOM_DATA: DataComponentType<Compound> = DataComponentType::new(
    "minecraft:custom_data",
    |tag| match tag { Tag::Compound(data) => Some(data.clone()), _ => None },
    Tag::Compound,
);

pub fn register(registrar: &mut dyn Registrar) {
    let _ = MYOSOTIS_ITEM.set(registrar.item_key("vertigoes:myosotis"));
}

pub fn drops(level: &mut dyn LevelRandomHost, event: &mut BlockDropsEvent<'_>) -> Flow {
    if event.breaker.is_none() { return Flow::Continue; }
    if !matches!(level.state_block(event.state), Some("vertigoes:myosotis" | "vertigoes:potted_myosotis")) {
        return Flow::Continue;
    }
    let Some(item) = MYOSOTIS_ITEM.get() else { return Flow::Continue };
    let mut data = Compound::new();
    for (key, value) in [
        ("vertigoes.coordX", event.pos.x),
        ("vertigoes.coordY", event.pos.y),
        ("vertigoes.coordZ", event.pos.z),
    ] {
        data.insert(key.into(), Tag::Double(f64::from(value).to_bits()));
    }
    data.insert("vertigoes.dim".into(), Tag::String(event.dimension.key().id().into()));
    for drop in event.drops.iter_mut().filter(|drop| drop.stack.item() == *item) {
        let _ = drop.stack.set(&CUSTOM_DATA, data.clone());
    }
    Flow::Continue
}
