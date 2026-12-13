//! Client callbacks demonstrated without requiring additional mixins.
use horizon_core_api::client::{GUI_LAYER_DRAW, ITEM_TOOLTIP, REGISTER_GUI_LAYERS};
use mod_api::{GuiLayer, GuiLayerPlacement, Text};
use std::io::Write;
use std::sync::atomic::{AtomicBool, Ordering};

const LAYER: &str = "hca_consumer:demo_hud";
const TOOLTIP: &str = "HCA diamond tooltip";
static SAW_HUD: AtomicBool = AtomicBool::new(false);
static SAW_TOOLTIP: AtomicBool = AtomicBool::new(false);

fn trace(path: &str, value: &str, seen: &AtomicBool) {
    if seen.load(Ordering::Relaxed) { return; }
    // Never create debug files in ordinary play; an explicit marker enables it.
    if let Ok(mut file) = std::fs::OpenOptions::new().append(true).open(path) {
        if writeln!(file, "{value}").is_ok() { seen.store(true, Ordering::Relaxed); }
    }
}

pub fn register() {
    REGISTER_GUI_LAYERS.register(|_, event| {
        event.layers.push(GuiLayer { id: LAYER.into(), placement: GuiLayerPlacement::AboveAll });
    });
    GUI_LAYER_DRAW.register(|_, event| {
        if event.layer == LAYER {
            event.draw.text("HCA HUD", [8.0, 8.0], 0xFFFF_FFFF, true);
            trace("/tmp/hca-client-hud", "hud HCA HUD", &SAW_HUD);
        }
    });
    ITEM_TOOLTIP.register(|host, event| {
        if event.stack.item().id(host) == "minecraft:diamond" {
            event.lines.push((Text::literal(TOOLTIP), 0xFFFF_FFFF));
            trace("/tmp/hca-client-tooltip", "tooltip minecraft:diamond HCA diamond tooltip", &SAW_TOOLTIP);
        }
    });
}
