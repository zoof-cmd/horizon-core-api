//! One setup sequence per physical process. No world handles cross phases.
use super::bus::{BusEvent, EventBus};
use std::sync::atomic::{AtomicBool, Ordering};

pub struct ModInitializer;
impl ModInitializer {
    /// Call in the consumer's register hook, while registration is still open.
    pub fn on_initialize(f: impl FnOnce()) { f() }
}

pub struct ClientModInitializer;
pub struct DedicatedServerModInitializer;
pub struct FMLCommonSetupEvent;
pub struct FMLClientSetupEvent;
pub struct FMLDedicatedServerSetupEvent;
pub struct FMLLoadCompleteEvent;

impl BusEvent for ClientModInitializer { type Args<'a> = (); }
impl BusEvent for DedicatedServerModInitializer { type Args<'a> = (); }
impl BusEvent for FMLCommonSetupEvent { type Args<'a> = Setup; }
impl BusEvent for FMLClientSetupEvent { type Args<'a> = Setup; }
impl BusEvent for FMLDedicatedServerSetupEvent { type Args<'a> = Setup; }
impl BusEvent for FMLLoadCompleteEvent { type Args<'a> = Setup; }

pub static MOD_BUS: EventBus = EventBus::new();
impl ClientModInitializer {
    pub fn on_initialize_client(f: impl Fn() + Send + Sync + 'static) {
        MOD_BUS.add_listener::<Self>(move |_| f());
    }
}
impl DedicatedServerModInitializer {
    pub fn on_initialize_server(f: impl Fn() + Send + Sync + 'static) {
        MOD_BUS.add_listener::<Self>(move |_| f());
    }
}

pub struct Setup(Vec<Box<dyn FnOnce()>>);
impl Setup {
    /// FIFO after all listeners for this event, still on the hook thread.
    pub fn enqueue_work(&mut self, f: impl FnOnce() + 'static) {
        self.0.push(Box::new(f));
    }
}

fn phase<E: for<'a> BusEvent<Args<'a> = Setup>>(bus: &EventBus) {
    let mut event = Setup(Vec::new());
    bus.post::<E>(&mut event);
    for task in event.0 { task(); }
}

#[derive(Default)]
pub struct Startup(AtomicBool);
impl Startup {
    pub const fn new() -> Self { Self(AtomicBool::new(false)) }

    pub fn start(&self, bus: &EventBus, dedicated: bool) {
        if self.0.swap(true, Ordering::AcqRel) { return; }
        if dedicated {
            bus.post::<DedicatedServerModInitializer>(&mut ());
        } else {
            bus.post::<ClientModInitializer>(&mut ());
        }
        phase::<FMLCommonSetupEvent>(bus);
        if dedicated {
            phase::<FMLDedicatedServerSetupEvent>(bus);
        } else {
            phase::<FMLClientSetupEvent>(bus);
        }
        phase::<FMLLoadCompleteEvent>(bus);
    }
}
