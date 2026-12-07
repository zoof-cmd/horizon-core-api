//! NeoForge-style event bus: listeners are found by the event's type and called by priority.
//!
//! An event type is a marker implementing [`BusEvent`]; what a listener receives is its
//! [`BusEvent::Args`], which may borrow the game for the duration of the call. Within one priority,
//! listeners run in registration order. As in [`super::event`], dispatch calls a snapshot with no lock held.

use std::any::{Any, TypeId};
use std::sync::{Arc, Mutex, MutexGuard};

/// NeoForge's `EventPriority`: `Highest` runs first.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum EventPriority {
    Highest,
    High,
    #[default]
    Normal,
    Low,
    Lowest,
}

/// An event type posted on an [`EventBus`].
pub trait BusEvent: 'static {
    /// What a listener is given; it may borrow the game while the event is posted.
    type Args<'a>;
    /// Ordinary listeners skip cancelled events. Non-cancellable events keep this default.
    fn is_cancelled(_: &Self::Args<'_>) -> bool { false }
}

/// A listener of `E`.
pub type Listener<E> = dyn for<'a> Fn(&mut <E as BusEvent>::Args<'a>) + Send + Sync;

struct Entry<E: BusEvent> {
    priority: EventPriority,
    listener: Arc<Listener<E>>,
}

/// One event type's listeners, kept sorted by priority (stable, so registration order holds within one).
struct Listeners<E: BusEvent>(Vec<Entry<E>>);

/// The counterpart of NeoForge's `IEventBus`.
pub struct EventBus {
    by_type: Mutex<Vec<(TypeId, Box<dyn Any + Send + Sync>)>>,
}

impl EventBus {
    /// A bus with no listeners, usable in a `static`.
    pub const fn new() -> Self {
        Self { by_type: Mutex::new(Vec::new()) }
    }

    fn lock(&self) -> MutexGuard<'_, Vec<(TypeId, Box<dyn Any + Send + Sync>)>> {
        self.by_type.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// `addListener(Consumer<E>)`: a listener at [`EventPriority::Normal`].
    pub fn add_listener<E: BusEvent>(&self, listener: impl for<'a> Fn(&mut E::Args<'a>) + Send + Sync + 'static) {
        self.add_listener_with_priority::<E>(EventPriority::Normal, listener);
    }

    /// `addListener(EventPriority, Consumer<E>)`.
    pub fn add_listener_with_priority<E: BusEvent>(
        &self,
        priority: EventPriority,
        listener: impl for<'a> Fn(&mut E::Args<'a>) + Send + Sync + 'static,
    ) {
        self.add_arc::<E>(priority, Arc::new(listener));
    }

    /// Adds an already shared listener.
    pub fn add_arc<E: BusEvent>(&self, priority: EventPriority, listener: Arc<Listener<E>>) {
        self.insert::<E>(priority, Arc::new(move |args| {
            if !E::is_cancelled(args) { listener(args); }
        }));
    }

    /// Receive all posts, even if a higher-priority listener already cancelled this event.
    pub fn add_listener_receiving_cancelled<E: BusEvent>(
        &self, priority: EventPriority, listener: impl for<'a> Fn(&mut E::Args<'a>) + Send + Sync + 'static,
    ) {
        self.insert::<E>(priority, Arc::new(listener));
    }

    fn insert<E: BusEvent>(&self, priority: EventPriority, listener: Arc<Listener<E>>) {
        let mut by_type = self.lock();
        let id = TypeId::of::<E>();
        let slot = match by_type.iter().position(|(t, _)| *t == id) {
            Some(i) => i,
            None => {
                by_type.push((id, Box::new(Listeners::<E>(Vec::new()))));
                by_type.len() - 1
            }
        };
        let list = &mut by_type[slot]
            .1
            .downcast_mut::<Listeners<E>>()
            .expect("a bus slot holds the listeners of its own type")
            .0;
        let at = list.iter().position(|e| e.priority > priority).unwrap_or(list.len());
        list.insert(at, Entry { priority, listener });
    }

    /// The listeners of `E` at this moment, in calling order.
    pub fn listeners<E: BusEvent>(&self) -> Vec<Arc<Listener<E>>> {
        let by_type = self.lock();
        by_type
            .iter()
            .find(|(t, _)| *t == TypeId::of::<E>())
            .and_then(|(_, l)| l.downcast_ref::<Listeners<E>>())
            .map(|l| l.0.iter().map(|e| e.listener.clone()).collect())
            .unwrap_or_default()
    }

    /// Whether `E` has a listener: callers can skip building the arguments.
    pub fn has_listener<E: BusEvent>(&self) -> bool {
        let by_type = self.lock();
        by_type
            .iter()
            .find(|(t, _)| *t == TypeId::of::<E>())
            .and_then(|(_, l)| l.downcast_ref::<Listeners<E>>())
            .is_some_and(|l| !l.0.is_empty())
    }

    /// `post(E)`: calls every listener of `E` with `args`, highest priority first.
    pub fn post<E: BusEvent>(&self, args: &mut E::Args<'_>) {
        for listener in self.listeners::<E>() {
            listener(args);
        }
    }
}

impl Default for EventBus {
    fn default() -> Self {
        Self::new()
    }
}
