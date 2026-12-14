//! Java ColonyViewResearchManagerViewMessage: colony id, dimension, named NBT.
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use minecolonies_research::{LocalResearch, ResearchState};
use mod_api::{PayloadCodec, PayloadDecodeError as Decode, PayloadEncodeError as Encode, PayloadId, PayloadReader, PayloadWriter, Registrar, ToClient};

const MAX_RESEARCHES: usize = 4096;
const MAX_ID: usize = 512;

#[derive(Clone, Debug)]
struct ResearchNbt(Vec<LocalResearch>);

fn write_name(out: &mut PayloadWriter, name: &str) {
    if !name.is_ascii() || name.len() > MAX_ID {
        out.fail(Encode::LengthOverLimit { length: name.len() as u64, limit: MAX_ID as u32 });
        return;
    }
    out.u16(name.len() as u16);
    out.raw(name.as_bytes());
}
fn named_int(out: &mut PayloadWriter, name: &str, value: i32) {
    out.u8(3);
    write_name(out, name);
    out.i32(value);
}
fn named_string(out: &mut PayloadWriter, name: &str, value: &str) {
    out.u8(8);
    write_name(out, name);
    write_name(out, value);
}
fn read_name(input: &mut PayloadReader<'_>) -> Result<String, Decode> {
    let len = input.u16()? as usize;
    if len > MAX_ID { return Err(Decode::LengthOverLimit { length: len as u32, limit: MAX_ID as u32 }); }
    let mut bytes = Vec::with_capacity(len);
    for _ in 0..len { bytes.push(input.u8()?); }
    if !bytes.is_ascii() { return Err(Decode::InvalidValue); }
    String::from_utf8(bytes).map_err(|_| Decode::Utf8)
}
fn read_data(input: &mut PayloadReader<'_>) -> Result<LocalResearch, Decode> {
    let mut id = None;
    let mut branch = None;
    let mut state = None;
    let mut depth = None;
    let mut progress = None;
    loop {
        let kind = input.u8()?;
        if kind == 0 { break; }
        let name = read_name(input)?;
        match (kind, name.as_str()) {
            (8, "id") if id.is_none() => id = Some(read_name(input)?),
            (8, "branch") if branch.is_none() => branch = Some(read_name(input)?),
            (3, "state") if state.is_none() => state = Some(input.i32()?),
            (3, "depth") if depth.is_none() => depth = Some(input.i32()?),
            (3, "progress") if progress.is_none() => progress = Some(input.i32()?),
            _ => return Err(Decode::InvalidValue),
        }
    }
    let id = id.ok_or(Decode::InvalidValue)?;
    let branch = branch.ok_or(Decode::InvalidValue)?;
    mod_api::Identifier::parse(&id).map_err(|_| Decode::InvalidValue)?;
    mod_api::Identifier::parse(&branch).map_err(|_| Decode::InvalidValue)?;
    Ok(LocalResearch {
        id,
        branch,
        state: match state.ok_or(Decode::InvalidValue)? {
            0 => ResearchState::NotStarted, 1 => ResearchState::InProgress, 2 => ResearchState::Finished,
            _ => return Err(Decode::InvalidValue),
        },
        depth: u32::try_from(depth.ok_or(Decode::InvalidValue)?).map_err(|_| Decode::InvalidValue)?,
        progress: u32::try_from(progress.ok_or(Decode::InvalidValue)?).map_err(|_| Decode::InvalidValue)?,
    })
}
impl PayloadCodec for ResearchNbt {
    fn encode(&self, out: &mut PayloadWriter) {
        if self.0.len() > MAX_RESEARCHES {
            out.fail(Encode::LengthOverLimit { length: self.0.len() as u64, limit: MAX_RESEARCHES as u32 });
            return;
        }
        out.u8(10); out.u16(0);
        out.u8(9); write_name(out, "researchTree"); out.u8(if self.0.is_empty() { 0 } else { 10 }); out.i32(self.0.len() as i32);
        for research in &self.0 {
            let (Ok(depth), Ok(progress)) = (i32::try_from(research.depth), i32::try_from(research.progress)) else {
                out.fail(Encode::LengthOverLimit { length: u64::MAX, limit: i32::MAX as u32 }); return;
            };
            out.u8(2); write_name(out, "NType"); out.i16(29);
            out.u8(10); write_name(out, "Data");
            named_int(out, "state", match research.state { ResearchState::NotStarted => 0, ResearchState::InProgress => 1, ResearchState::Finished => 2 });
            named_string(out, "id", &research.id);
            named_string(out, "branch", &research.branch);
            named_int(out, "progress", progress);
            named_int(out, "depth", depth);
            out.u8(0); out.u8(0);
        }
        out.u8(0);
    }
    fn decode(input: &mut PayloadReader<'_>) -> Result<Self, Decode> {
        if input.remaining() > 1_048_576 {
            return Err(Decode::LengthOverLimit { length: input.remaining().min(u32::MAX as usize) as u32, limit: 1_048_576 });
        }
        if input.u8()? != 10 || !read_name(input)?.is_empty() || input.u8()? != 9
            || read_name(input)? != "researchTree" {
            return Err(Decode::InvalidValue);
        }
        let list_kind = input.u8()?;
        let count = input.i32()?;
        if count < 0 { return Err(Decode::NegativeLength { length: count }); }
        if count as usize > MAX_RESEARCHES { return Err(Decode::LengthOverLimit { length: count as u32, limit: MAX_RESEARCHES as u32 }); }
        if list_kind != 10 && !(count == 0 && list_kind == 0) { return Err(Decode::InvalidValue); }
        let mut records = Vec::with_capacity(count as usize);
        for _ in 0..count {
            let mut kind = None;
            let mut data = None;
            loop {
                let tag = input.u8()?;
                if tag == 0 { break; }
                let name = read_name(input)?;
                match (tag, name.as_str()) {
                    (2, "NType") if kind.is_none() => kind = Some(input.i16()?),
                    (10, "Data") if data.is_none() => data = Some(read_data(input)?),
                    _ => return Err(Decode::InvalidValue),
                }
            }
            if kind != Some(29) { return Err(Decode::InvalidValue); }
            records.push(data.ok_or(Decode::InvalidValue)?);
        }
        if input.u8()? != 0 { return Err(Decode::InvalidValue); }
        Ok(Self(records))
    }
    fn schema(_: &mut Vec<std::any::TypeId>) -> u64 {
        mod_api::payload_schema_leaf("minecolonies:research_nbt_java/1")
    }
}

#[derive(Clone, Debug, PayloadCodec)]
struct ResearchView { colony_id: i32, dimension: String, research: ResearchNbt }

static SEND: OnceLock<ToClient<ResearchView>> = OnceLock::new();
static VIEWS: OnceLock<Mutex<HashMap<(String, i32), Vec<LocalResearch>>>> = OnceLock::new();

pub(crate) fn register(r: &mut dyn Registrar) {
    let mut payloads = r.payload_handlers();
    let mut reg = payloads.registrar("1").optional();
    let token = reg.play_to_client_typed::<ResearchView>(
        PayloadId("minecolonies:research_view".into()),
        |view, _| {
            if view.colony_id <= 0 || view.dimension.len() > 256 { return Err("invalid research view".into()); }
            let mut cache = VIEWS.get_or_init(|| Mutex::new(HashMap::new())).lock().map_err(|e| format!("{e}"))?;
            let key = (view.dimension, view.colony_id);
            if cache.len() < 1024 || cache.contains_key(&key) { cache.insert(key, view.research.0); }
            Ok(())
        },
    );
    let _ = SEND.set(token);
}
pub(crate) fn clear() {
    if let Some(cache) = VIEWS.get() {
        if let Ok(mut cache) = cache.lock() { cache.clear(); }
    }
}
pub(crate) fn send(host: &mut dyn mod_api::ServerHost, player: mod_api::PlayerRef, colony: &mod_api::Compound, id: i32, dimension: &str) {
    let (Some(token), Some(global)) = (SEND.get(), crate::research_data::research()) else { return };
    let empty = mod_api::Compound::new();
    let saved = match colony.get(&"research".into()) {
        Some(mod_api::Tag::Compound(saved)) => saved,
        None => &empty,
        _ => return,
    };
    let Ok(model) = crate::research_nbt::load_tree(&global, saved) else { return };
    let research = ResearchNbt(model.all().cloned().collect());
    let _ = token.send(host, player, &ResearchView { colony_id: id, dimension: dimension.into(), research });
}
pub(crate) fn view(dimension: &str, colony_id: i32) -> Option<Vec<LocalResearch>> {
    VIEWS.get()?.lock().ok()?.get(&(dimension.to_owned(), colony_id)).cloned()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn java_header_and_named_nbt_roundtrip() {
        let view = ResearchView { colony_id: 3, dimension: "a:b".into(), research: ResearchNbt(vec![LocalResearch {
            id: "a:one".into(), branch: "a:branch".into(), depth: 1, progress: 7, state: ResearchState::InProgress,
        }]) };
        let bytes = mod_api::encode_payload(&view, 4096).unwrap();
        assert_eq!(&bytes[..11], &[0,0,0,3,3,b'a',b':',b'b',10,0,0]);
        let decoded: ResearchView = mod_api::decode_payload(&bytes).unwrap();
        assert_eq!(decoded.research.0, view.research.0);
    }
    #[test]
    fn empty_tree_uses_java_end_list_and_bad_count_is_refused() {
        let empty = ResearchNbt(Vec::new());
        let mut bytes = mod_api::encode_payload(&empty, 100).unwrap();
        assert_eq!(&bytes[18..24], &[0, 0, 0, 0, 0, 0]);
        bytes[19] = 127;
        assert!(mod_api::decode_payload::<ResearchNbt>(&bytes).is_err());
    }
}
