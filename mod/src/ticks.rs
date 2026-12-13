//! Queue on the owning level and handle only the block to which this part is attached.
use mod_api::{BlockKey, BlockPart, Flow, LevelTicksHost, LevelWriteHost, TickBlockEvent};

pub trait ScheduledTicks {
    fn schedule_tick(&mut self, pos: [i32; 3], block: BlockKey, delay: i32);
}
impl<L: LevelTicksHost + ?Sized> ScheduledTicks for L {
    fn schedule_tick(&mut self, pos: [i32; 3], block: BlockKey, delay: i32) {
        self.schedule_block_tick(pos, block, delay);
    }
}

pub struct Block(pub fn(&mut dyn LevelWriteHost, &mut TickBlockEvent) -> Flow);
impl Block {
    pub fn tick(&self, level: &mut dyn LevelWriteHost, event: &mut TickBlockEvent) -> Flow {
        (self.0)(level, event)
    }
}
#[mod_api::__subscriptions]
impl BlockPart for Block {
    fn tick_block(&self, level: &mut dyn LevelWriteHost, event: &mut TickBlockEvent) -> Flow {
        self.tick(level, event)
    }
}
