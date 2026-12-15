//! The lore line of `ItemBuildGoggles::appendHoverText`.
use mod_api::{ClientHost, ItemPart, Registrar, Text, TooltipEvent};

fn lore() -> Text {
    let mut inner = Text::translate("item.minecolonies.build_goggles.lore", vec![]);
    inner.style.color = Some("dark_purple".into());
    inner.style.italic = Some(true);
    let mut outer = Text::translate("\"%s\"", vec![inner]);
    outer.style.color = Some("dark_gray".into());
    outer.style.italic = Some(true);
    outer
}

struct Goggles;

#[mod_api::horizon_part]
impl ItemPart for Goggles {
    fn tooltip(&self, _: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        event.lines.push((lore(), u32::MAX));
        // TODO(Port): ColonyBlueprintRenderer::willRenderBlueprints enabled/disabled line.
    }
}

pub(super) fn register(registrar: &mut dyn Registrar) {
    let item = registrar.item_key("minecolonies:build_goggles");
    registrar.item_part(item, Goggles);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lore_has_java_outer_style() {
        let text = lore();
        assert_eq!(text.style.color.as_deref(), Some("dark_gray"));
        assert_eq!(text.style.italic, Some(true));
    }
}
