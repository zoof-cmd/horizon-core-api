//! Sparse saved-stack compounds. The SDK attachment network publishes only committed writes.
use crate::attachments::{self, Audience};
use crate::pure::trinkets::{Definitions, DropAction, Slot};
use mod_api::*;
use std::sync::{Arc, RwLock};
use std::collections::BTreeMap;
use crate::pure::trinkets::{Format, change, death_change, storage_key};
use crate::world::LivingEntity;

#[derive(Clone)]
pub struct SlotContext {
    pub entity: LivingRef,
    pub slot: String,
    pub index: usize,
}
pub trait ICurioItem: Send + Sync + 'static {
    fn can_equip(&self, _: &dyn Host, _: &SlotContext, _: &ItemStack) -> bool { true }
    fn on_equip(&self, _: &mut dyn ServerHost, _: &SlotContext, _: &ItemStack) {}
    fn on_unequip(&self, _: &mut dyn ServerHost, _: &SlotContext, _: &ItemStack) {}
    fn tick(&self, _: &mut dyn ServerHost, _: &SlotContext, _: &ItemStack) {}
    fn curio_tick(&self, host: &mut dyn ServerHost, ctx: &SlotContext, stack: &ItemStack) {
        self.tick(host, ctx, stack);
    }
    /// Use stable unique modifier IDs for each slot and index.
    fn attribute_modifiers(&self, _: &SlotContext, _: &ItemStack) -> Vec<(String, AttributeModifier)> { vec![] }
}
type Behavior = Arc<dyn ICurioItem>;
static ITEMS: RwLock<Vec<(Format, ItemKey, Behavior)>> = RwLock::new(Vec::new());
fn behavior(format: Format, item: ItemKey) -> Option<Behavior> {
    ITEMS.read().unwrap_or_else(|e| e.into_inner()).iter()
        .find(|(f, k, _)| *f == format && *k == item).map(|(_, _, b)| b.clone())
}
fn register(format: Format, item: ItemKey, behavior: impl ICurioItem) {
    let mut items = ITEMS.write().unwrap_or_else(|e| e.into_inner());
    items.retain(|(f,k,_)| *f != format || *k != item);
    items.push((format, item, Arc::new(behavior)));
}

fn allowed(host: &dyn Host, ctx: &SlotContext, slot: &Slot, stack: &ItemStack) -> bool {
    if stack.count() != 1 { return false; }
    let tagged = |name: &str| Identifier::parse(name).ok().and_then(|id| host.tags().key(&id))
        .and_then(|tag| host.tags().is_in_tag(stack.item(), tag)) == Some(true);
    let valid = slot.validators.iter().any(|v| match v.as_str() {
        "curios:all" | "trinkets:all" => true,
        "curios:tag" => tagged(&slot.id.replace('/', ":")) || tagged("curios:curio"),
        "trinkets:tag" => tagged(&format!("trinkets:{}", slot.id)),
        tag if tag.starts_with('#') => tagged(&tag[1..]),
        _ => false,
    });
    valid && behavior(slot.format, stack.item()).is_none_or(|b| b.can_equip(host, ctx, stack))
}

fn lifecycle(host: &mut dyn ServerHost, ctx: &SlotContext, format: Format, item: &ItemStack, equip: bool) {
    let Some(b) = behavior(format, item.item()) else { return };
    for (attr, modifier) in b.attribute_modifiers(ctx, item) {
        let mut living = LivingEntity::new(host, ctx.entity);
        if equip { living.replace_transient_modifier(&attr, modifier); }
        else { living.remove_modifier(&attr, &modifier.id); }
    }
    if equip { b.on_equip(host, ctx, item); } else { b.on_unequip(host, ctx, item); }
}

#[derive(Clone, Copy)]
pub struct Inventory {
    entity: LivingRef,
    holder: Holder,
}
impl Inventory {
    /// Move one real stack unit. An optional item argument only checks the hand.
    pub fn equip_hand(&self, host: &mut dyn ServerHost, hand: Hand, requested: Option<&str>,
        expected: Option<ItemKey>) -> Result<SlotContext, Error> {
        let held = self.entity.hand_item(host, hand).ok_or(Error::InvalidStack)?;
        if expected.is_some_and(|k| k != held.item()) { return Err(Error::InvalidStack); }
        let mut unit = held.clone();
        unit.set_count(1).map_err(|_| Error::InvalidStack)?;
        let data = DATA.get(host, self.holder)?;
        for slot in self.layout(host)? {
            if requested.is_some_and(|id| id != slot.id && Some(id) != slot.id.strip_prefix("curios/")) { continue; }
            for index in 0..slot.count.min(1024) as usize {
                if read(host, &data, slot.format, &slot.id, index)?.is_some() { continue; }
                let result = self.exchange(host, slot.format, &slot.id, index, Some(unit.clone()), |h, old| {
                    if old.is_some() { return Err(Error::Stale); }
                    let current = self.entity.hand_item(h, hand).ok_or(Error::Stale)?;
                    if current.count() != held.count() || !current.same_item(&held) || !current.same_components(&held) {
                        return Err(Error::Stale);
                    }
                    if self.entity.set_hand_item(h, hand, current.shrink(1)).map_err(|_| Error::InvalidStack)? {
                        Ok(())
                    } else { Err(Error::Stale) }
                });
                match result {
                    Ok(_) => return Ok(self.context(&slot, index)),
                    Err(Error::Veto) => continue,
                    Err(e) => return Err(e),
                }
            }
        }
        Err(Error::InvalidSlot)
    }
    pub fn unequip(&self, host: &mut dyn ServerHost, player: PlayerRef, id: &str) -> Result<(), Error> {
        if player.entity() != self.entity.entity() { return Err(Error::Stale); }
        let slot = self.layout(host)?.into_iter().find(|s| s.id == id || s.id.strip_prefix("curios/") == Some(id))
            .ok_or(Error::InvalidSlot)?;
        let data = DATA.get(host, self.holder)?;
        for i in 0..slot.count.min(1024) as usize {
            if read(host, &data, slot.format, &slot.id, i)?.is_none() { continue; }
            self.exchange(host, slot.format, &slot.id, i, None, |h, old| {
                player.give_stack(h, old.ok_or(Error::Stale)?.clone()).map_err(|_| Error::InvalidStack)
            })?;
            return Ok(());
        }
        Err(Error::InvalidStack)
    }
    pub fn of(host: &dyn Host, entity: LivingRef) -> Result<Self, Error> {
        let e = entity.entity();
        let holder = if e.kind(host).ok_or(Error::Stale)?.id(host) == "minecraft:player" {
            Holder::Player(e.known_uuid(host).ok_or(Error::Stale)?)
        } else { Holder::Entity(e.id()) };
        Ok(Self { entity, holder })
    }
    fn layout(&self, host: &dyn Host) -> Result<Vec<Slot>, Error> {
        let kind = self.entity.entity().kind(host).ok_or(Error::Stale)?;
        Ok(slots(host, &kind.id(host)))
    }
    fn context(&self, slot: &Slot, index: usize) -> SlotContext {
        SlotContext { entity: self.entity, slot: slot.id.clone(), index }
    }
    pub fn replace(&self, host: &mut dyn ServerHost, id: &str, index: usize,
        new: Option<ItemStack>) -> Result<Option<ItemStack>, Error> {
        let format = if id.starts_with("curios/") { Format::Curios } else { Format::Trinkets };
        self.replace_for(host, format, id, index, new)
    }
    /// Replace a slot with an explicit format, including Trinkets' `curios` group.
    pub fn replace_for(&self, host: &mut dyn ServerHost, format: Format, id: &str, index: usize,
        new: Option<ItemStack>) -> Result<Option<ItemStack>, Error> {
        self.exchange(host, format, id, index, new, |_, _| Ok(()))
    }
    fn exchange(&self, mut host: &mut dyn ServerHost, format: Format, id: &str, index: usize, new: Option<ItemStack>,
        transfer: impl FnOnce(&mut dyn ServerHost, Option<&ItemStack>) -> Result<(), Error>) -> Result<Option<ItemStack>, Error> {
        let slot = self.layout(host)?.into_iter().find(|s| s.format == format && s.id == id && index < s.count.min(1024) as usize)
            .ok_or(Error::InvalidSlot)?;
        let ctx = self.context(&slot, index);
        if let Some(item) = &new {
            if !allowed(host, &ctx, &slot, item) { return Err(Error::Veto); }
        }
        if host.transaction_current().is_some() { return Err(Error::Stale); }
        let mut data = DATA.get(host, self.holder)?;
        let old = read(host, &data, format, id, index)?;
        let wire_id = if slot.format == Format::Curios { id.replace('/', ":") } else { format!("trinkets:{id}") };
        let entity = self.entity.entity();
        let accepted = change(&mut host,
            |h| h.mod_slot_will_change(entity, &wire_id, index, false, old.clone(), new.clone(), "horizon_core_api"),
            |h| h.transaction(|h, _| {
                if DATA.get(h, self.holder)? != data { return Err(Error::Stale); }
                transfer(h, old.as_ref())?;
                let key = storage_key(format, id, index);
                if format == Format::Trinkets && !id.starts_with("curios/") {
                    data.remove(&format!("{id}:{index}").as_str().into());
                }
                if let Some(item) = &new {
                    let nbt = item.to_saved_nbt(h).ok_or(Error::InvalidStack)?;
                    data.insert(key.as_str().into(), Tag::Compound(nbt));
                } else { data.remove(&key.as_str().into()); }
                DATA.set(h, self.holder, data).map_err(Error::Storage)
            }),
            |h| {
                if let Some(item) = &old { lifecycle(*h, &ctx, slot.format, item, false); }
                if let Some(item) = &new { lifecycle(*h, &ctx, slot.format, item, true); }
                h.mod_slot_changed(entity, &wire_id, index, false, old.clone(), new.clone(), "horizon_core_api");
            })?;
        if accepted { Ok(old) } else { Err(Error::Veto) }
    }
    fn tick(&self, host: &mut dyn ServerHost) {
        let Ok(layout) = self.layout(host) else { return };
        if layout.is_empty() { return; }
        let Ok(data) = DATA.get(host, self.holder) else { return };
        if data.is_empty() { return; }
        for slot in layout {
            for i in 0..slot.count.min(1024) as usize {
                let Ok(Some(stack)) = read(host, &data, slot.format, &slot.id, i) else { continue };
                let Some(b) = behavior(slot.format, stack.item()) else { continue };
                let ctx = self.context(&slot, i);
                for (attr, modifier) in b.attribute_modifiers(&ctx, &stack) {
                    LivingEntity::new(host, self.entity).replace_transient_modifier(&attr, modifier);
                }
                b.curio_tick(host, &ctx, &stack);
            }
        }
    }
}
pub(crate) fn tick(host: &mut dyn ServerHost, entity: EntityRef) {
    if ITEMS.read().unwrap_or_else(|e| e.into_inner()).is_empty() { return; }
    if let Some(living) = host.living(entity) {
        if let Ok(inventory) = Inventory::of(host, living) { inventory.tick(host); }
    }
}
pub(crate) fn listens() -> bool { !ITEMS.read().unwrap_or_else(|e| e.into_inner()).is_empty() }

pub struct CuriosApi;
pub struct TrinketsApi;
pub struct ICuriosItemHandler(Inventory, Format);
pub type TrinketComponent = ICuriosItemHandler;
pub use ICurioItem as ICurio;
pub use ICurioItem as Trinket;
pub use ICurioItem as TrinketItem;
impl CuriosApi {
    pub fn register_curio(item: ItemKey, curio: impl ICurio) { register(Format::Curios, item, curio); }
    pub fn get_curios_inventory(host: &dyn Host, entity: LivingRef) -> Result<ICuriosItemHandler, Error> {
        Ok(ICuriosItemHandler(Inventory::of(host, entity)?, Format::Curios))
    }
}
impl TrinketsApi {
    pub fn register_trinket(item: ItemKey, trinket: impl Trinket) { register(Format::Trinkets, item, trinket); }
    pub fn get_trinket_component(host: &dyn Host, entity: LivingRef) -> Result<TrinketComponent, Error> {
        Ok(ICuriosItemHandler(Inventory::of(host, entity)?, Format::Trinkets))
    }
}
pub struct StacksHandler {
    inventory: Inventory,
    pub slot: Slot,
}
impl StacksHandler {
    pub fn get_stack_in_slot(&self, host: &mut dyn Host, index: usize) -> Result<Option<ItemStack>, Error> {
        if index >= self.slot.count as usize { return Err(Error::InvalidSlot); }
        stack_for(host, self.inventory.holder, self.slot.format, &self.slot.id, index)
    }
    pub fn replace(&self, host: &mut dyn ServerHost, index: usize, item: Option<ItemStack>) -> Result<Option<ItemStack>, Error> {
        self.inventory.replace_for(host, self.slot.format, &self.slot.id, index, item)
    }
}
impl ICuriosItemHandler {
    pub fn get_stacks_handler(&self, host: &dyn Host, id: &str) -> Result<StacksHandler, Error> {
        let slot = self.0.layout(host)?.into_iter().find(|s| s.format == self.1 &&
            (s.id == id || (self.1 == Format::Curios && s.id.strip_prefix("curios/") == Some(id))))
            .ok_or(Error::InvalidSlot)?;
        Ok(StacksHandler { inventory: self.0, slot })
    }
    pub fn for_each(&self, host: &mut dyn Host, mut visit: impl FnMut(SlotContext, ItemStack)) -> Result<(), Error> {
        let data = DATA.get(host, self.0.holder)?;
        for slot in self.0.layout(host)?.into_iter().filter(|s| s.format == self.1) {
            for i in 0..slot.count.min(1024) as usize {
                if let Some(item) = read(host, &data, slot.format, &slot.id, i)? { visit(self.0.context(&slot, i), item); }
            }
        }
        Ok(())
    }
    pub fn get_equipped(&self, host: &mut dyn Host, item: ItemKey) -> Result<Vec<(SlotContext, ItemStack)>, Error> {
        let mut found = Vec::new();
        self.for_each(host, |ctx, s| if s.item() == item { found.push((ctx, s)); })?;
        Ok(found)
    }
    pub fn find_first_curio(&self, host: &mut dyn Host, item: ItemKey) -> Result<Option<(SlotContext, ItemStack)>, Error> {
        Ok(self.get_equipped(host, item)?.into_iter().next())
    }
    pub fn is_equipped(&self, host: &mut dyn Host, item: ItemKey) -> Result<bool, Error> {
        Ok(self.find_first_curio(host, item)?.is_some())
    }
}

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
fn read(host: &dyn Host, data: &Compound, format: Format, slot: &str, index: usize) -> Result<Option<ItemStack>, Error> {
    let key = storage_key(format, slot, index);
    let legacy = format!("{slot}:{index}");
    let value = data.get(&key.as_str().into()).or_else(|| {
        if format == Format::Trinkets && !slot.starts_with("curios/") {
            data.get(&legacy.as_str().into())
        } else { None }
    });
    match value {
        None => Ok(None),
        Some(Tag::Compound(nbt)) => ItemStack::from_saved_nbt(host, nbt).map(Some).ok_or(Error::InvalidStack),
        _ => Err(Error::InvalidStack),
    }
}
/// Read the synced copy without needing the server's slot definitions.
pub fn stack(host: &mut dyn Host, holder: Holder, slot: &str, index: usize) -> Result<Option<ItemStack>, Error> {
    let format = if slot.starts_with("curios/") { Format::Curios } else { Format::Trinkets };
    stack_for(host, holder, format, slot, index)
}
/// Read a synced stack with an explicit format for ambiguous slot names.
pub fn stack_for(host: &mut dyn Host, holder: Holder, format: Format, slot: &str, index: usize) -> Result<Option<ItemStack>, Error> {
    let data = DATA.get(host, holder)?;
    read(host, &data, format, slot, index)
}

pub(crate) fn death(host: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) {
    let Some(entity) = host.entity(event.entity) else { return };
    let Some(living) = host.living(entity) else { return };
    let holder = event.player.map(Holder::Player).unwrap_or(Holder::Entity(event.entity));
    let Some(pos) = entity.position(host) else { return };
    let Some(level) = entity.level(host) else { return };
    let keep = event.player.is_some() && matches!(level.game_rule(host, "keep_inventory"), Ok(Some(GameRuleValue::Bool(true))));
    let layout = slots(host, event.kind);
    if layout.is_empty() { return; }
    let Ok(mut data) = DATA.get(host, holder) else { return };
    let mut removed = Vec::new();
    for slot in layout {
        let action = slot.drop_rule.resolve(keep);
        if action == DropAction::Keep { continue; }
        for index in 0..slot.count.min(1024) as usize {
            let Ok(Some(item)) = read(host, &data, slot.format, &slot.id, index) else { continue };
            data.remove(&storage_key(slot.format, &slot.id, index).as_str().into());
            if slot.format == Format::Trinkets && !slot.id.starts_with("curios/") {
                data.remove(&format!("{}:{index}", slot.id).as_str().into());
            }
            removed.push((slot.clone(), index, item, action));
        }
    }
    if removed.is_empty() { return; }
    let mut host = host;
    let _ = death_change(&mut host,
        |h| DATA.set(*h, holder, data),
        |h| {
            for (slot, index, item, _) in &removed {
                let ctx = SlotContext { entity: living, slot: slot.id.clone(), index: *index };
                lifecycle(*h, &ctx, slot.format, item, false);
            }
        },
        |h| {
            for (slot, index, item, action) in &removed {
                let wire_id = if slot.format == Format::Curios { slot.id.replace('/', ":") }
                    else { format!("trinkets:{}", slot.id) };
                h.mod_slot_changed(entity, &wire_id, *index, false, Some(item.clone()), None, "death");
                if *action == DropAction::Drop {
                    event.drops.push(ItemDrop::new(item.clone(), pos, [0., 0.2, 0.], 10));
                }
            }
        });
}
