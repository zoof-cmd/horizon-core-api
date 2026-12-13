use horizon_core_api_pure::{bus::EventBus, setup::*};
use std::sync::{Arc, Mutex};

#[test]
fn physical_side_once_with_phase_barriers() {
    for dedicated in [true, false] {
        let startup = Startup::new();
        let bus = EventBus::new();
        let log = Arc::new(Mutex::new(Vec::new()));
        let record = || {
            let log = log.clone();
            move |n| log.lock().unwrap().push(n)
        };
        ModInitializer::on_initialize(|| record()(0));
        let r = record();
        bus.add_listener::<ClientModInitializer>(move |_| r(1));
        let r = record();
        bus.add_listener::<DedicatedServerModInitializer>(move |_| r(2));
        for i in [3, 4] {
            let r = record();
            bus.add_listener::<FMLCommonSetupEvent>(move |e| {
                r(i);
                let work = r.clone();
                e.enqueue_work(move || work(i + 2));
            });
        }
        let r = record();
        bus.add_listener::<FMLClientSetupEvent>(move |_| r(7));
        let r = record();
        bus.add_listener::<FMLDedicatedServerSetupEvent>(move |_| r(8));
        let r = record();
        bus.add_listener::<FMLLoadCompleteEvent>(move |_| r(9));
        startup.start(&bus, dedicated);
        startup.start(&bus, dedicated);
        let side = i32::from(dedicated);
        assert_eq!(*log.lock().unwrap(), [0, 1+side, 3, 4, 5, 6, 7+side, 9]);
    }
}
