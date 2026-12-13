//! Sparse saved-stack compounds. The SDK attachment network publishes only committed writes.
use crate::attachments::{self, Audience};
use crate::pure::trinkets::{Definitions, DropAction, Slot};
use mod_api::*;
use std::sync::{Arc, RwLock};
use std::collections::BTreeMap;

static DATA: AttachmentType<Compound> = attachments::saved("horizon_core_api", "accessories",
    Compound::new, AttachmentCodec { encode: |c| Ok(c.clone()), decode: |c| Ok(c.clone()) },
    true, Audience::TrackingClients);

type Files = BTreeMap<&'static str, Vec<(String, String)>>;
static PACKS: RwLock<(Files, Option<Definitions>)> = RwLock::new((BTreeMap::new(), None));
struct Loader(&'static str);
impl ServerReloadListener for Loader {
    fn prepare(&self, cx: &ServerReloadContext) -> Result<Box<dyn ReloadApply>, ReloadResourceError> {
        let dir = self.0;
        let mut files = Vec::new();
        let mut check = Definitions::default();
        for id in cx.list() {
            let path = format!("data/{}/{dir}/{}.json", id.namespace(), id.path());
            let fail = |msg: String| ReloadResourceError::from((id.clone(), msg));
            let bytes = cx.read(id).ok_or_else(|| fail("missing slot resource".into()))?;
            let text = std::str::from_utf8(bytes).map_err(|e| fail(e.to_string()))?;
            check.load(&path, text).map_err(|e| fail(e.to_string()))?;
            files.push((path, text.to_owned()));
        }
        Ok(<dyn ReloadApply>::new(move || {
            let mut packs = PACKS.write().unwrap_or_else(|e| e.into_inner());
            packs.0.insert(dir, files);
            let mut next = Definitions::default();
            for (path, text) in packs.0.values().flatten() {
                if let Err(err) = next.load(path, text) { eprintln!("{err}"); return; }
            }
            packs.1 = Some(next);
        }))
    }
}
pub(crate) fn reload(event: &mut AddServerReloadListenersEvent<'_>) {
    for dir in ["curios/slots", "curios/entities", "trinkets/slots", "trinkets/entities"] {
        let id = Identifier::parse(&format!("horizon_core_api:{dir}")).expect("slot listener id");
        event.listeners.add_listener(id, FileToIdConverter::json(dir).expect("slot path"), Arc::new(Loader(dir)))
            .expect("unique slot loader");
    }
}

pub fn slots(host: &dyn Host, kind: &str) -> Vec<Slot> {
    let packs = PACKS.read().unwrap_or_else(|e| e.into_inner());
    let Some(def) = &packs.1 else { return vec![] };
    let tags: Vec<_> = def.entity_tags().filter(|t| host.entity_type_in_tag(kind, t)).collect();
    def.slots_for_with_tags(kind, &tags)
}

#[derive(Debug)]
pub enum Error { InvalidSlot, InvalidStack, Veto, Stale, Storage(AttachmentError) }
impl From<AttachmentError> for Error {
    fn from(e: AttachmentError) -> Self { Self::Storage(e) }
}
fn key(slot: &str, index: usize) -> String { format!("{slot}:{index}") }
fn read(host: &dyn Host, data: &Compound, slot: &str, index: usize) -> Result<Option<ItemStack>, Error> {
    match data.get(&key(slot, index).as_str().into()) {
        None => Ok(None),
        Some(Tag::Compound(nbt)) => ItemStack::from_saved_nbt(host, nbt).map(Some).ok_or(Error::InvalidStack),
        _ => Err(Error::InvalidStack),
    }
}
/// Read the synced copy without needing the server's slot definitions.
pub fn stack(host: &mut dyn Host, holder: Holder, slot: &str, index: usize) -> Result<Option<ItemStack>, Error> {
    let data = DATA.get(host, holder)?;
    read(host, &data, slot, index)
}

pub(crate) fn death(host: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) {
    let Some(entity) = host.entity(event.entity) else { return };
    let holder = event.player.map(Holder::Player).unwrap_or(Holder::Entity(event.entity));
    let Some(pos) = entity.position(host) else { return };
    let Some(level) = entity.level(host) else { return };
    let keep = event.player.is_some() && matches!(level.game_rule(host, "keep_inventory"), Ok(Some(GameRuleValue::Bool(true))));
    let layout = slots(host, event.kind);
    if layout.is_empty() { return; }
    let Ok(mut data) = DATA.get(host, holder) else { return };
    let mut drops = Vec::new();
    let mut changed = false;
    for slot in layout {
        let action = slot.drop_rule.resolve(keep);
        if action == DropAction::Keep { continue; }
        for index in 0..slot.count.min(1024) as usize {
            let Ok(Some(item)) = read(host, &data, &slot.id, index) else { continue };
            data.remove(&key(&slot.id, index).as_str().into());
            changed = true;
            if action == DropAction::Drop { drops.push(ItemDrop::new(item, pos, [0., 0.2, 0.], 10)); }
        }
    }
    if changed && DATA.set(host, holder, data).is_ok() { event.drops.extend(drops); }
}
