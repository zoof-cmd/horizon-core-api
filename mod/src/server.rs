//! Server-thread facade and per-recipient data-pack notifications.
use crate::pure::event::Event;
use mod_api::{DimensionKey, LevelRef, PlayerRef, ServerHost};
use std::sync::{Arc, Mutex, atomic::{AtomicU64, Ordering}};

pub struct MinecraftServer<'a>(pub &'a mut dyn ServerHost);
type Task = Box<dyn FnOnce(&mut dyn ServerHost) + Send>;
static TASKS: Mutex<Option<Vec<Task>>> = Mutex::new(None);
static TICKS: AtomicU64 = AtomicU64::new(0);
static RELOADS: AtomicU64 = AtomicU64::new(0);

impl MinecraftServer<'_> {
    pub fn get_player_list(&self) -> Vec<PlayerRef> { self.0.players().server_players() }
    pub fn all_levels(&self) -> Vec<LevelRef> { self.0.levels().list_levels() }
    pub fn get_level(&self, key: DimensionKey) -> Option<LevelRef> {
        self.all_levels().into_iter().find(|level| level.dimension() == key)
    }
    pub fn tick_count(&self) -> u64 { TICKS.load(Ordering::Relaxed) }
    pub fn execute(&self, task: impl FnOnce(&mut dyn ServerHost) + Send + 'static) -> bool {
        execute(task)
    }
}

/// Queue work for the next observed server tick start, also from worker threads.
pub fn execute(task: impl FnOnce(&mut dyn ServerHost) + Send + 'static) -> bool {
    let mut tasks = TASKS.lock().expect("server queue");
    let Some(queue) = tasks.as_mut() else { return false };
    queue.push(Box::new(task));
    true
}

pub(crate) fn start() {
    TICKS.store(0, Ordering::Relaxed);
    RELOADS.store(0, Ordering::Relaxed);
    *TASKS.lock().expect("server queue") = Some(Vec::new());
}
pub(crate) fn stop() {
    let pending = TASKS.lock().expect("server queue").take();
    drop(pending);
}
pub(crate) fn tick(host: &mut dyn ServerHost) {
    TICKS.fetch_add(1, Ordering::Relaxed);
    let tasks = TASKS.lock().expect("server queue").as_mut().map(std::mem::take);
    for task in tasks.into_iter().flatten() { task(host); }
    for _ in 0..RELOADS.swap(0, Ordering::AcqRel) {
        for callback in END.listeners() { callback(host, true); }
    }
}

pub type EndReload = dyn Fn(&mut dyn ServerHost, bool) + Send + Sync;
pub type SyncData = dyn Fn(&mut dyn ServerHost, PlayerRef) + Send + Sync;
pub(crate) static END: Event<EndReload> = Event::new();
pub(crate) static SYNC: Event<SyncData> = Event::new();
impl Event<EndReload> {
    pub fn register(&self, callback: impl Fn(&mut dyn ServerHost, bool) + Send + Sync + 'static) {
        self.register_arc(Arc::new(callback));
    }
}
impl Event<SyncData> {
    pub fn register(&self, callback: impl Fn(&mut dyn ServerHost, PlayerRef) + Send + Sync + 'static) {
        self.register_arc(Arc::new(callback));
    }
}

struct Completion;
impl mod_api::ServerReloadListener for Completion {
    fn prepare(&self, _: &mod_api::ServerReloadContext) -> Result<Box<dyn mod_api::ReloadApply>, mod_api::ReloadResourceError> {
        Ok(<dyn mod_api::ReloadApply>::new(|| { RELOADS.fetch_add(1, Ordering::Release); }))
    }
}
pub(crate) fn track(event: &mut mod_api::AddServerReloadListenersEvent<'_>) {
    if END.is_empty() { return; }
    event.listeners.add_listener(
        mod_api::Identifier::parse("horizon_core_api:completion").expect("listener id"),
        mod_api::FileToIdConverter::json("hca_completion").expect("converter"),
        Arc::new(Completion),
    ).expect("unique completion listener");
}
