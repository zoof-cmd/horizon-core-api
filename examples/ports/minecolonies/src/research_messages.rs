//! Server-authoritative TryResearchMessage and atomic player-inventory payment.
use mod_api::{Compound, HostTransaction, PayloadCodec, PayloadId, Registrar, Tag};
use minecolonies_research::GlobalResearchTree;

#[derive(PayloadCodec)]
struct TryResearch {
    dimension: String,
    colony_id: i32,
    building: i64,
    research: String,
    branch: String,
    reset: bool,
}

fn position(value: &Tag) -> Option<[i32; 3]> {
    let Tag::Compound(value) = value else { return None };
    let get = |key: &str| match value.get(&key.into()) { Some(Tag::Int(n)) => Some(*n), _ => None };
    Some([get("x")?, get("y")?, get("z")?])
}

fn start(colony: &mut Compound, global: &GlobalResearchTree, message: &TryResearch, paid: bool, creative: bool) -> Result<bool, String> {
    if global.research(&message.branch, &message.research).is_none() { return Ok(false); }
    let Some(Tag::Compound(manager)) = colony.get(&"buildingManager".into()) else { return Ok(false) };
    let Some(Tag::List(buildings)) = manager.get(&"buildings".into()) else { return Ok(false) };
    let mut known = Vec::new();
    let mut university = None;
    let mut matched_position = false;
    for value in buildings {
        let Tag::Compound(building) = value else { return Err("invalid building".into()) };
        let Some(Tag::String(kind)) = building.get(&"type".into()) else { return Err("invalid building type".into()) };
        let kind = kind.to_string().map_err(|_| "invalid building type")?;
        let level = match building.get(&"buildingLevel".into()).or_else(|| building.get(&"schematicLevel".into())) {
            Some(Tag::Int(n)) if *n >= 0 => *n as u32,
            None => 0,
            _ => return Err("invalid building level".into()),
        };
        if position(building.get(&"location".into()).ok_or("missing building location")?) == Some(crate::build_request::unpack(message.building)) {
            if matched_position { return Err("duplicate building position".into()); }
            matched_position = true;
            if kind == "minecolonies:university" { university = Some(level); }
        }
        known.push((kind, level));
    }
    let Some(level) = university else { return Ok(false) };
    let original = match colony.get(&"research".into()) {
        Some(Tag::Compound(data)) => data.clone(),
        None => Compound::new(),
        _ => return Err("invalid research data".into()),
    };
    if message.reset {
        // TODO(Port) group 6: noncreative finished-research reset costs.
        let Some(saved) = crate::research_nbt::reset_research(
            global, &original, &message.branch, &message.research, creative,
        )? else { return Ok(false) };
        colony.insert("research".into(), Tag::Compound(saved));
        return Ok(true);
    }
    let mut model = crate::research_nbt::load_tree(global, &original)?;
    if creative {
        if model.get(&message.branch, &message.research).is_some() { return Ok(false); }
        model.start_free(global, &message.research);
    } else {
        if model.try_start(global, &known, &message.research, level, 5, &mut |costs| costs.is_empty() || paid).is_err() {
            return Ok(false);
        }
    }
    let saved = crate::research_nbt::save_tree(&model, &original)?;
    colony.insert("research".into(), Tag::Compound(saved));
    Ok(true)
}

pub(crate) fn register(r: &mut dyn Registrar) {
    let mut payloads = r.payload_handlers();
    let mut reg = payloads.registrar("1").optional();
    reg.play_to_server_typed::<TryResearch>(PayloadId("minecolonies:try_research".into()), |message, cx| {
        let player = cx.player().map_err(|e| format!("{e:?}"))?;
        let host = cx.server_host().map_err(|e| format!("{e:?}"))?;
        if message.dimension != host.dimension()
            || player.dimension(host).map(|d| d.to_string()).as_deref() != Some(message.dimension.as_str()) {
            return Ok(());
        }
        let at = crate::build_request::unpack(message.building);
        let Some(pos) = player.entity().position(host) else { return Ok(()) };
        if pos.iter().any(|v| !v.is_finite()) || pos.into_iter().zip(at).map(|(a, b)| {
            let d = i128::from(a.floor() as i32) - i128::from(b); d * d
        }).sum::<i128>() > 25 { return Ok(()); }
        if crate::colony_manager::read_claim(host, [at[0].div_euclid(16), at[2].div_euclid(16)])
            .map_err(|e| format!("{e:?}"))? != Some(message.colony_id) { return Ok(()); }
        let Some(global) = crate::research_data::research() else { return Ok(()) };
        let mut manager = crate::colony_manager::read_level(host).map_err(|e| format!("{e:?}"))?;
        let Some(colony) = manager.colonies.iter_mut().find(|c| matches!(c.get(&"id".into()), Some(Tag::Int(id)) if *id == message.colony_id)) else { return Ok(()) };
        let permissions = crate::permissions::read(colony).map_err(|_| "invalid permissions")?;
        if !crate::permissions::allowed(&permissions, player.uuid(), minecolonies_colony::permissions::Action::ManageHuts, false) { return Ok(()); }
        let Some(definition) = global.research(&message.branch, &message.research) else { return Ok(()) };
        let costs = definition.costs.clone();
        let creative = player.is_creative(host) == Some(true);
        let inventory = if !message.reset && !creative && !costs.is_empty() {
            Some(player.entity().capability(host, &mod_api::ENTITY_ITEMS, ())
                .ok_or("player inventory unavailable")?)
        } else { None };
        let payments = match &inventory {
            Some(inventory) => match crate::research_payment::plan(host, &**inventory, &costs)? {
                Some(plan) => plan,
                None => return Ok(()),
            },
            None => Vec::new(),
        };
        if !start(colony, &global, &message, true, creative)? { return Ok(()); }
        host.transaction(|host, tx| -> Result<(), String> {
            if let Some(inventory) = &inventory {
                for (slot, resource, count) in &payments {
                    if inventory.extract(host, tx, *slot, resource, *count) != *count {
                        return Err("research inventory changed while paying".into());
                    }
                }
            }
            crate::colony_manager::write_level(host, manager).map_err(|e| format!("{e:?}"))
        })?;
        Ok(())
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn java_wire_roundtrip() {
        let message = TryResearch { dimension:"minecraft:overworld".into(), colony_id:1, building:0, research:"minecolonies:civil/a".into(), branch:"minecolonies:civil".into(), reset:false };
        let bytes = mod_api::encode_payload(&message, 256).unwrap();
        let decoded: TryResearch = mod_api::decode_payload(&bytes).unwrap();
        assert_eq!(decoded.research, message.research);
        assert_eq!(decoded.branch, message.branch);
        assert!(!decoded.reset);
    }
    #[test]
    fn payment_is_required_and_research_is_saved() {
        let mut files = minecolonies_research::global::ResearchJson::new();
        files.insert("minecolonies:civil".into(), serde_json::json!({"branch-name":"civil"}));
        files.insert("minecolonies:civil/a".into(), serde_json::json!({"branch":"minecolonies:civil","researchLevel":1}));
        files.insert("minecolonies:civil/b".into(), serde_json::json!({"branch":"minecolonies:civil","researchLevel":1,"costs":[{"type":"minecolonies:item_simple","item":"minecraft:paper","quantity":1}]}));
        let global = GlobalResearchTree::from_json(&files);
        let mut colony: Compound = [("buildingManager".into(), Tag::Compound([
            ("buildings".into(), Tag::List(vec![Tag::Compound([
                ("type".into(), Tag::String("minecolonies:university".into())),
                ("location".into(), Tag::Compound([("x".into(), Tag::Int(0)), ("y".into(), Tag::Int(0)), ("z".into(), Tag::Int(0))].into())),
                ("buildingLevel".into(), Tag::Int(1)),
            ].into())])),
        ].into()))].into();
        let mut message = TryResearch { dimension:"minecraft:overworld".into(), colony_id:1, building:0, research:"minecolonies:civil/b".into(), branch:"minecolonies:civil".into(), reset:false };
        assert_eq!(start(&mut colony, &global, &message, false, false), Ok(false));
        assert!(!colony.contains_key(&"research".into()));
        let mut paid_colony = colony.clone();
        assert_eq!(start(&mut paid_colony, &global, &message, true, false), Ok(true));
        message.research = "minecolonies:civil/a".into();
        assert_eq!(start(&mut colony, &global, &message, false, false), Ok(true));
        assert_eq!(start(&mut colony, &global, &message, false, false), Ok(false));
        let Some(Tag::Compound(saved)) = colony.get(&"research".into()) else { panic!() };
        assert!(crate::research_nbt::load_tree(&global, saved).unwrap().get("minecolonies:civil", "minecolonies:civil/a").is_some());
        message.research = "minecolonies:civil/b".into();
        message.reset = true;
        assert_eq!(start(&mut paid_colony, &global, &message, false, false), Ok(true));
        let Some(Tag::Compound(saved)) = paid_colony.get(&"research".into()) else { panic!() };
        assert!(crate::research_nbt::load_tree(&global, saved).unwrap().get("minecolonies:civil", "minecolonies:civil/b").is_none());
        assert_eq!(start(&mut paid_colony, &global, &message, false, false), Ok(false));
    }
    #[test]
    fn paid_research_still_requires_colony_buildings() {
        let mut files = minecolonies_research::global::ResearchJson::new();
        files.insert("minecolonies:civil".into(), serde_json::json!({"branch-name":"civil"}));
        files.insert("minecolonies:civil/a".into(), serde_json::json!({
            "branch":"minecolonies:civil", "researchLevel":1,
            "requirements":[{"type":"minecolonies:building","building":"minecolonies:library","level":2}]
        }));
        let global = GlobalResearchTree::from_json(&files);
        let mut colony: Compound = [("buildingManager".into(), Tag::Compound([
            ("buildings".into(), Tag::List(vec![Tag::Compound([
                ("type".into(), Tag::String("minecolonies:university".into())),
                ("location".into(), Tag::Compound([("x".into(), Tag::Int(0)), ("y".into(), Tag::Int(0)), ("z".into(), Tag::Int(0))].into())),
                ("schematicLevel".into(), Tag::Int(1)),
            ].into())])),
        ].into()))].into();
        let message = TryResearch { dimension:"minecraft:overworld".into(), colony_id:1, building:0, research:"minecolonies:civil/a".into(), branch:"minecolonies:civil".into(), reset:false };
        assert_eq!(start(&mut colony, &global, &message, true, false), Ok(false));
        assert!(!colony.contains_key(&"research".into()));
    }
}
