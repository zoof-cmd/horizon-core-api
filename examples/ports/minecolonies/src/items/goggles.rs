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

fn visibility(enabled: bool) -> Text {
    let key = if enabled { "item.minecolonies.build_goggles.enabled" } else { "item.minecolonies.build_goggles.disabled" };
    let mut line = Text::translate(key, vec![]);
    line.style.color = Some("gray".into());
    line
}

struct Goggles;

#[mod_api::horizon_part]
impl ItemPart for Goggles {
    fn tooltip(&self, _: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        event.lines.push((lore(), u32::MAX));
        // Java's renderer defaults to enabled.
        // TODO(Port) группа 4: connect ColonyBlueprintRenderer::willRenderBlueprints and its hotkey.
        event.lines.push((visibility(true), u32::MAX));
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

    #[test]
    fn renderer_status_line_is_gray_for_both_states() {
        assert_eq!(visibility(true).style.color.as_deref(), Some("gray"));
        assert_eq!(visibility(false).style.color.as_deref(), Some("gray"));
        assert_ne!(visibility(true), visibility(false));
    }
}
