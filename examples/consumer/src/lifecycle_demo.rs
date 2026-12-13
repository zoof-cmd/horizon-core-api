use horizon_core_api::fabric::ServerLifecycleEvents;

pub fn register() {
    ServerLifecycleEvents::SERVER_STARTING.register(|_| println!("hca_lifecycle: starting"));
    ServerLifecycleEvents::SERVER_STARTED.register(|_| println!("hca_lifecycle: started"));
    ServerLifecycleEvents::SERVER_STOPPING.register(|_| println!("hca_lifecycle: stopping"));
    ServerLifecycleEvents::SERVER_STOPPED.register(|_| println!("hca_lifecycle: stopped"));
}
