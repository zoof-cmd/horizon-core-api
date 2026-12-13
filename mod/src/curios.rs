//! Accessory lifecycle. Register against a slot identifier, e.g. `example:ring`.
//! The storage provider publishes the pre-change hook before writing and the changed hook after commit.
use crate::pure::event::Event;
use mod_api::{Host, ModSlotChangedEvent, ModSlotWillChangeEvent};
use std::sync::Arc;
pub use crate::accessories::{CuriosApi, ICurio, ICurioItem, ICuriosItemHandler, SlotContext, StacksHandler};
type Rule = dyn Fn(&dyn Host, &ModSlotWillChangeEvent<'_>) -> bool + Send + Sync;
type Notice = dyn Fn(&dyn Host, &ModSlotChangedEvent<'_>) + Send + Sync;
pub(crate) static RULES: Event<Rule> = Event::new();
pub(crate) static CHANGED: Event<Notice> = Event::new();
/// False vetoes the entire replacement, including removal of the old stack.
pub fn allow_change(slot: &'static str, rule: impl Fn(&dyn Host, &ModSlotWillChangeEvent<'_>) -> bool + Send + Sync + 'static) {
    RULES.register_arc(Arc::new(move |host, event| event.slot != slot || rule(host, event)));
}
/// Observe both stacks so a replacement can remove old modifiers before installing new ones.
pub fn on_change(slot: &'static str, listener: impl Fn(&dyn Host, &ModSlotChangedEvent<'_>) + Send + Sync + 'static) {
    CHANGED.register_arc(Arc::new(move |host, event| if event.slot == slot { listener(host, event) }));
}
