//! `ItemGate::appendHoverText`.
use mod_api::{ClientHost, ItemPart, Registrar, Text, TooltipEvent};

const DARK_AQUA: u32 = 0xffaaaa00;
const TRANSLATION: &str = "com.minecolonies.coremod.item.gate.place";

struct GateHint {
    width: u32,
    height: u32,
}

impl GateHint {
    fn text(&self) -> Text {
        Text::translate(TRANSLATION, vec![
            Text::literal(self.width.to_string()),
            Text::literal(self.height.to_string()),
            Text::literal((self.width * self.height).to_string()),
        ])
    }
}

#[mod_api::horizon_part]
impl ItemPart for GateHint {
    fn tooltip(&self, _: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        event.lines.push((self.text(), DARK_AQUA));
    }
}

pub(super) fn register(registrar: &mut dyn Registrar) {
    for (id, width, height) in [
        ("minecolonies:gate_iron", 6, 8),
        ("minecolonies:gate_wood", 6, 5),
    ] {
        let item = registrar.item_key(id);
        registrar.item_part(item, GateHint { width, height });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gate_hint_uses_java_dimensions_and_area() {
        let hint = GateHint { width: 6, height: 8 }.text();
        assert_eq!(hint, Text::translate(TRANSLATION, vec![
            Text::literal("6"), Text::literal("8"), Text::literal("48"),
        ]));
        let hint = GateHint { width: 6, height: 5 }.text();
        assert_eq!(hint, Text::translate(TRANSLATION, vec![
            Text::literal("6"), Text::literal("5"), Text::literal("30"),
        ]));
    }
}
