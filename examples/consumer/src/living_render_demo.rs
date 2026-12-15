//! Per-instance render fixture: a named cat is replaced; another is untouched.
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use horizon_core_api::forge::{NeoForge, render::RenderLivingEvent};
use mod_api::{CubeFace, ServerHost, Text};

static REPLACED: AtomicU64 = AtomicU64::new(0);
static CONTROL: AtomicU64 = AtomicU64::new(0);
static REPORTED: AtomicBool = AtomicBool::new(false);

pub fn register() {
    NeoForge::EVENT_BUS.add_listener::<RenderLivingEvent::Pre>(|event| {
        if event.entity.kind != "minecraft:cat" { return; }
        match event.entity.custom_name {
            Some("HCA_Render_Target") => {
                REPLACED.fetch_add(1, Relaxed);
                let face = Some(CubeFace::new("block/stone"));
                event.draw.cube([-4.0, 0.0, -4.0], [4.0, 8.0, 4.0], [face; 6], 0xffffff);
                event.cancelled = true;
            }
            Some("HCA_Render_Control") => { CONTROL.fetch_add(1, Relaxed); }
            _ => {}
        }
    });
}

pub fn report(host: &mut dyn ServerHost) {
    if REPLACED.load(Relaxed) > 0 && CONTROL.load(Relaxed) > 0 && !REPORTED.swap(true, Relaxed) {
        let _ = host.messages().broadcast(Text::literal("hca_render: target=replaced control=vanilla"));
    }
}
