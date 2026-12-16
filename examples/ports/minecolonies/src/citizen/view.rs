//! `ColonyViewCitizenViewMessage` and `CitizenData.serializeViewNetworkData`.
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use mod_api::{Compound, PayloadCodec, PayloadDecodeError, PayloadId, PayloadReader, PayloadWriter, Registrar, ServerHost, Tag, ToClient};

#[derive(Clone)]
struct CitizenView {
    colony: i32,
    citizen: i32,
    dimension: String,
    body: Vec<u8>,
}

impl PayloadCodec for CitizenView {
    fn encode(&self, out: &mut PayloadWriter) {
        out.i32(self.colony);
        out.i32(self.citizen);
        out.str_within(&self.dimension, 256);
        out.raw(&self.body);
    }
    fn decode(input: &mut PayloadReader<'_>) -> Result<Self, PayloadDecodeError> {
        let colony = input.i32()?;
        let citizen = input.i32()?;
        let dimension = input.str_within(256)?.to_owned();
        let len = input.remaining();
        if colony <= 0 || citizen <= 0 || len > 256 * 1024 { return Err(PayloadDecodeError::InvalidValue); }
        let body = (0..len).map(|_| input.u8()).collect::<Result<Vec<_>, _>>()?;
        Ok(Self { colony, citizen, dimension, body })
    }
    fn schema(_: &mut Vec<std::any::TypeId>) -> u64 {
        mod_api::payload_schema_leaf("minecolonies:citizen_view/1")
    }
}

type ViewCache = HashMap<(String, i32, i32), Vec<u8>>;
static SEND: OnceLock<ToClient<CitizenView>> = OnceLock::new();
static VIEWS: OnceLock<Mutex<ViewCache>> = OnceLock::new();

pub(crate) fn clear() {
    if let Some(views) = VIEWS.get() {
        if let Ok(mut views) = views.lock() { views.clear(); }
    }
}

pub(crate) fn register(r: &mut dyn Registrar) {
    let mut handlers = r.payload_handlers();
    let mut registrar = handlers.registrar("1").optional();
    let token = registrar.play_to_client_typed::<CitizenView>(
        PayloadId("minecolonies:citizen_view".into()), |view, _| {
            let mut views = VIEWS.get_or_init(|| Mutex::new(HashMap::new())).lock().map_err(|e| e.to_string())?;
            let key = (view.dimension, view.colony, view.citizen);
            if views.len() < 512 || views.contains_key(&key) { views.insert(key, view.body); }
            Ok(())
        });
    let _ = SEND.set(token);
}

fn pos(data: &Compound, key: &str) -> Option<[i32; 3]> {
    let Tag::Compound(p) = data.get(&key.into())? else { return None };
    let (Some(Tag::Int(x)), Some(Tag::Int(y)), Some(Tag::Int(z))) =
        (p.get(&"x".into()), p.get(&"y".into()), p.get(&"z".into())) else { return None };
    Some([*x, *y, *z])
}
fn packed(p: [i32; 3]) -> i64 {
    ((i64::from(p[0]) & 0x3ff_ffff) << 38)
        | ((i64::from(p[2]) & 0x3ff_ffff) << 12) | (i64::from(p[1]) & 0xfff)
}

pub(super) fn home(colony: &Compound, citizen: i32) -> Option<[i32; 3]> {
    let Tag::Compound(manager) = colony.get(&"buildingManager".into())? else { return None };
    let Tag::List(buildings) = manager.get(&"buildings".into())? else { return None };
    let registry = minecolonies_colony::buildings::BuildingRegistry::minecolonies();
    for entry in buildings {
        let Tag::Compound(data) = entry else { continue };
        let Some(Tag::String(kind)) = data.get(&"type".into()) else { continue };
        let Some(location) = pos(data, "location") else { continue };
        let building = minecolonies_colony::buildings::Building::new(&kind.to_string_lossy(), location, "", "");
        let Some(key) = minecolonies_colony::population::living_module(&registry, &building) else { continue };
        if super::housing::read(data, key).is_some_and(|v| v.residents.contains(&citizen)) { return Some(location); }
    }
    None
}

fn view(colony: &Compound, dimension: &str, data: &Compound) -> Option<CitizenView> {
    use minecolonies_data::{colony::Diseases, rand::JavaRandom};
    let Some(Tag::Int(colony_id)) = colony.get(&"id".into()) else { return None };
    let mut rand = JavaRandom::new(i64::from(*colony_id));
    let names = super::names::for_colony(colony)?;
    let loaded = super::decode::read(data, &Diseases::default(), &mut rand,
        &mut |r, female| names.generate(r, female, &|_| false))?;
    let c = &loaded.model;
    let mut out = PayloadWriter::new(256 * 1024);
    out.str_within(&c.name, 32767);
    out.bool(c.female);
    // TODO(Port) group 5: expose the loaded entity's runtime id to this view.
    out.i32(-1);
    out.bool(c.paused);
    out.bool(c.child);
    if let Some(home) = home(colony, c.id) { out.bool(true); out.i64(packed(home)); }
    else { out.bool(false); }
    if let Some(pos) = c.job.as_ref().and_then(|j| j.work_pos) { out.bool(true); out.i64(packed(pos)); }
    else { out.bool(false); }
    out.f64(c.saturation);
    // TODO(Port) group 5: live health, food, sleep and social factors.
    out.f64(super::happiness_runtime::current(colony, c).unwrap_or(5.5));
    let Tag::Compound(skills) = super::tag(&c.skills.to_json())? else { return None };
    super::view_nbt::write(&mut out, &skills)?;
    let job_name = c.job.as_ref().and_then(|job| super::job_registry::get(&job.kind))
        .map_or_else(String::new, |entry| entry.translation_key());
    out.str_within(&job_name, 32767);
    out.i32(*colony_id);
    let mut inventory = Compound::default();
    loaded.inventory.write(&mut inventory);
    inventory.remove(&"HeldItemSlot".into());
    inventory.remove(&"OffhandHeldItemSlot".into());
    super::view_nbt::write(&mut out, &inventory)?;
    out.i64(packed(c.last_position));
    // TODO(Port) group 5: visible interaction handlers.
    out.i32(0);
    let happiness: Compound = [("newhappinesshandler".into(), super::tag(&c.happiness.to_json(false))?)].into();
    super::view_nbt::write(&mut out, &happiness)?;
    // TODO(Port) group 5: live status and position.
    out.i32(-1);
    out.bool(false);
    // TODO(Port) group 5: job-specific view serializers and registry ids.
    out.bool(false);
    let ids = crate::colony_manager::ColonyManager::citizens(colony).ok()?
        .iter().filter_map(|c| match c.get(&"id".into()) { Some(Tag::Int(id)) => Some(*id), _ => None })
        .collect::<Vec<_>>();
    out.i32(if ids.contains(&c.partner) { c.partner } else { 0 });
    let siblings: Vec<_> = c.siblings.iter().filter(|id| ids.contains(id)).collect();
    out.i32(i32::try_from(siblings.len()).ok()?);
    for id in siblings { out.i32(*id); }
    let children: Vec<_> = c.children.iter().filter(|id| ids.contains(id)).collect();
    out.i32(i32::try_from(children.len()).ok()?);
    for id in children { out.i32(*id); }
    out.str_within(&c.parents.0, 32767);
    out.str_within(&c.parents.1, 32767);
    out.i32(i32::try_from(c.available_quests.len()).ok()?);
    for q in &c.available_quests { out.str_within(q, 32767); }
    out.i32(i32::try_from(c.participating_quests.len()).ok()?);
    for q in &c.participating_quests { out.str_within(q, 32767); }
    match data.get(&"textureUUID".into()) {
        Some(Tag::IntArray(words)) if words.len() == 4 => {
            out.bool(true);
            for word in words { out.i32(*word); }
        }
        None => out.bool(false),
        _ => return None,
    }
    out.bool(c.disease.is_sick());
    out.f64(c.height);
    Some(CitizenView { colony: *colony_id, citizen: c.id, dimension: dimension.into(), body: out.finish().ok()? })
}

pub(crate) fn send(host: &mut dyn ServerHost, player: mod_api::PlayerRef, colony: &Compound, dimension: &str) {
    let Some(token) = SEND.get() else { return };
    let Ok(citizens) = crate::colony_manager::ColonyManager::citizens(colony) else { return };
    for citizen in &citizens {
        if let Some(view) = view(colony, dimension, citizen) { let _ = token.send(host, player, &view); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use minecolonies_colony::citizen::{CitizenData, NewCitizen};
    use minecolonies_data::rand::JavaRandom;

    #[test]
    fn packet_starts_with_java_header_and_citizen_fields() {
        let colony: Compound = [("id".into(), Tag::Int(4))].into();
        let names = super::super::names::for_colony(&colony).unwrap();
        let mut rand = JavaRandom::new(7);
        let mut citizen = CitizenData::new_civilian(&NewCitizen {
            id: 3, names: &names, name_taken: &|_| false, overall_happiness: 5.0,
            citizen_count: 0, initial_citizens: 4,
        }, &mut rand);
        citizen.name = "Ada".into();
        citizen.female = true;
        let tag = super::super::new_citizen_nbt(&citizen).unwrap();
        let packet = view(&colony, "a:b", &tag).unwrap();
        let encoded = mod_api::encode_payload(&packet, 1024 * 1024).unwrap();
        assert_eq!(&encoded[..18], &[0,0,0,4, 0,0,0,3, 3,b'a',b':',b'b', 3,b'A',b'd',b'a',1, 255]);
        let decoded = mod_api::decode_payload::<CitizenView>(&encoded).unwrap();
        assert_eq!(decoded.body, packet.body);
    }
}
