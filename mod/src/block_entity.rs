//! Native block entity types. The engine keeps the compound between callbacks.
use mod_api::*;

pub struct BlockEntity<'a> {
    pub pos: [i32; 3],
    nbt: &'a mut Compound,
    changed: bool,
}
impl BlockEntity<'_> {
    pub fn load_additional(&self) -> &Compound { self.nbt }
    pub fn save_additional(&mut self, tag: Compound) {
        *self.nbt = tag;
        self.set_changed();
    }
    pub fn set_changed(&mut self) { self.changed = true; }
}

pub type BlockEntityTicker = fn(&mut dyn ServerHost, &mut BlockEntity<'_>);
pub type ClientTicker = fn(&mut dyn ClientHost, &BlockEntityClientTickEvent<'_>);
pub type Factory = fn(&BlockEntityEvent<'_>) -> Option<Compound>;
pub type UpdateTag = fn(&Compound) -> Option<Compound>;

#[derive(Default)]
pub struct EntityBlock {
    server: Option<BlockEntityTicker>,
    client: Option<ClientTicker>,
}
impl EntityBlock {
    pub fn get_ticker(&self) -> Option<BlockEntityTicker> { self.server }
    pub fn get_client_ticker(&self) -> Option<ClientTicker> { self.client }
}

#[allow(non_snake_case)]
pub mod BlockEntityType {
    pub use super::FabricBlockEntityTypeBuilder as Builder;
}

pub struct FabricBlockEntityTypeBuilder<'a> {
    blocks: &'a [&'a str],
    part: Part,
}
impl<'a> FabricBlockEntityTypeBuilder<'a> {
    pub fn of(factory: Factory, blocks: &'a [&'a str]) -> Self {
        Self { blocks, part: Part { factory, tickers: EntityBlock::default(), update: None } }
    }
    pub fn create(factory: Factory, blocks: &'a [&'a str]) -> Self { Self::of(factory, blocks) }
    pub fn ticker(mut self, tick: BlockEntityTicker) -> Self {
        self.part.tickers.server = Some(tick);
        self
    }
    pub fn client_ticker(mut self, tick: ClientTicker) -> Self {
        self.part.tickers.client = Some(tick);
        self
    }
    /// Explicit projection: never send all saved data by default.
    pub fn get_update_tag(mut self, update: UpdateTag) -> Self {
        self.part.update = Some(update);
        self
    }
    pub fn build(self, r: &mut Registrar, id: &str) -> Result<BlockEntityTypeKey, BlockEntityPartError> {
        let kind = r.block_entity_type(id).blocks(self.blocks).build();
        r.block_entity_part(&kind, self.part)?;
        Ok(kind)
    }
}

struct Part {
    factory: Factory,
    tickers: EntityBlock,
    update: Option<UpdateTag>,
}
#[mod_api::horizon_part]
impl BlockPart for Part {}
#[mod_api::horizon_part]
impl BlockEntityPart for Part {
    fn block_entity(&self, _: LevelSide<'_>, event: &mut BlockEntityEvent<'_>) {
        event.entity = (self.factory)(event);
    }
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks |= self.tickers.get_ticker().is_some();
    }
    fn block_entity_client_ticks(&self, _: &dyn ClientHost, event: &mut BlockEntityClientTicksEvent<'_>) {
        event.ticks |= self.tickers.get_client_ticker().is_some();
    }
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        *event.reply = BlockEntityTickReply::Unchanged;
        if let Some(tick) = self.tickers.get_ticker() {
            let mut entity = BlockEntity { pos: event.pos, nbt: &mut event.entity.nbt, changed: false };
            tick(host, &mut entity);
            if entity.changed { *event.reply = BlockEntityTickReply::Changed; }
        }
    }
    fn block_entity_client_tick(&self, host: &mut dyn ClientHost, event: &mut BlockEntityClientTickEvent<'_>) {
        if let Some(tick) = self.tickers.get_client_ticker() { tick(host, event); }
    }
    fn block_entity_update_tag(&self, event: &mut BlockEntityUpdateTagEvent<'_>) {
        if let Some(update) = self.update { event.tag = update(&event.entity.nbt); }
    }
}
