//! Hash a real engine player snapshot and a few formula controls.
use horizon_core_api::nbt_hash::{compound_hash_code, java_hash_code};
use mod_api::{Compound, Flow, ServerHost, Tag, Text};

pub fn run(host: &mut dyn ServerHost, event: &mod_api::RunModCommandEvent<'_>) -> Flow {
    if event.command.literals.first().map(String::as_str) != Some("hca_nbt_hash") {
        return Flow::Continue;
    }
    if let mod_api::CommandSource::Player { player, .. } = event.source {
        if let Some(nbt) = player.entity().nbt(host) {
            let reverse: Compound = nbt.iter().rev().map(|(k, v)| (k.clone(), v.clone())).collect();
            let value = compound_hash_code(&nbt);
            let reordered = compound_hash_code(&reverse);
            let _ = host.messages().broadcast(Text::literal(format!(
                "hca_consumer: nbt_hash value={value} reordered={reordered} entries={}", nbt.len()
            )));
        }
    }
    let empty = compound_hash_code(&Compound::new());
    let single = java_hash_code(&Tag::compound([("a", Tag::Byte(1))]));
    let string = java_hash_code(&Tag::String("abc".into()));
    let list = java_hash_code(&Tag::List(vec![Tag::Int(1), Tag::Int(2)]));
    let _ = host.messages().broadcast(Text::literal(format!(
        "hca_consumer: nbt_hash_golden empty={empty} single={single} string={string} list={list}"
    )));
    Flow::Cancel
}
