//! Shared scroll use timing, animation and hover text.
use mod_api::{ClientHost, Compound, ItemPart, Registrar, Tag, Text, TooltipEvent};

const SCROLLS: &[(&str, bool, bool)] = &[
    ("scroll_tp", true, true),
    ("scroll_area_tp", true, false),
    ("scroll_guard_help", true, false),
    ("scroll_buff", false, false),
    ("scroll_highlight", false, false),
];

fn hint(id: &str) -> Text {
    let mut text = Text::translate(format!("item.minecolonies.{id}.tip"), vec![]);
    text.style.color = Some("dark_green".into());
    text
}

fn data(stack: &mod_api::ItemStack) -> Option<Compound> {
    let components = stack.components()?;
    let Tag::Compound(data) = components.as_nbt().get(&"minecraft:custom_data".into())? else {
        return None;
    };
    Some(data.clone())
}

fn colony_name(stack: &mod_api::ItemStack, cached: bool) -> Option<String> {
    let data = data(stack)?;
    if let (Some(Tag::Int(id)), Some(Tag::String(dimension))) =
        (data.get(&"colony".into()), data.get(&"colony_dim".into()))
    {
        if let Some(view) = crate::colony_view::colony_view(&dimension.to_string_lossy(), *id) {
            return Some(view.name);
        }
    }
    if cached {
        if let Some(Tag::String(name)) = data.get(&"cached_colony_name".into()) {
            return Some(name.to_string_lossy());
        }
    }
    None
}

fn colony_hint(name: Option<String>) -> Text {
    let name = name.map(Text::literal)
        .unwrap_or_else(|| Text::translate("item.minecolonies.scroll.colony.none", vec![]));
    let mut text = Text::translate("item.minecolonies.scroll.colony.tip", vec![name]);
    text.style.color = Some("gold".into());
    text
}

struct Scroll { id: &'static str, colony: bool, cached: bool }

fn use_duration(id: &str) -> i32 {
    if id == "scroll_area_tp" { 64 } else { 32 }
}

#[mod_api::horizon_part]
impl ItemPart for Scroll {
    fn use_duration(&self, _: &dyn mod_api::Host, event: &mut mod_api::UseDurationEvent<'_>) {
        event.duration = use_duration(self.id);
    }

    fn use_animation(&self, _: &dyn ClientHost, event: &mut mod_api::UseAnimationEvent<'_>) {
        *event.animation = mod_api::UseAnimation::Bow;
    }

    fn tooltip(&self, _: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        event.lines.push((hint(self.id), u32::MAX));
        if self.colony {
            event.lines.push((colony_hint(colony_name(event.stack, self.cached)), u32::MAX));
        }
    }
}

pub(super) fn register(registrar: &mut dyn Registrar) {
    for &(id, colony, cached) in SCROLLS {
        let key = registrar.item_key(&format!("minecolonies:{id}"));
        registrar.item_part(key, Scroll { id, colony, cached });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn java_scroll_hint_styles_and_colony_flags() {
        assert_eq!(SCROLLS.len(), 5);
        assert_eq!(hint("scroll_tp").style.color.as_deref(), Some("dark_green"));
        assert_eq!(colony_hint(None).style.color.as_deref(), Some("gold"));
        assert_eq!(SCROLLS.iter().filter(|s| s.1).count(), 3);
        assert_eq!(SCROLLS.iter().filter(|s| s.2).count(), 1);
    }

    #[test]
    fn area_scroll_takes_twice_as_long_as_other_scrolls() {
        for &(id, _, _) in SCROLLS {
            assert_eq!(use_duration(id), if id == "scroll_area_tp" { 64 } else { 32 });
        }
    }
}
