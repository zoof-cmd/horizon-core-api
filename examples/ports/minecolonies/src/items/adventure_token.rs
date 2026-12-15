//! Selected-item name from `ItemAdventureToken::getName`.
use mod_api::{ClientHost, HighlightTipEvent, ItemPart, ItemTooltipEvent, Registrar, Tag, Text};

fn entity_tag(stack: &mod_api::ItemStack) -> Option<String> {
    let components = stack.components()?.as_nbt();
    if components.contains_key(&"minecraft:custom_name".into()) {
        return None;
    }
    let Tag::Compound(custom) = components.get(&"minecraft:custom_data".into())? else {
        return None;
    };
    let tag = custom.get(&"entity-type".into())?;
    Some(match tag {
        Tag::String(value) => value.to_string_lossy(),
        _ => String::new(),
    })
}

fn entity_description(id: &str, exists: impl FnOnce(&str) -> bool) -> String {
    let namespaced = if id.contains(':') { id.to_owned() } else { format!("minecraft:{id}") };
    let id = if exists(&namespaced) { namespaced.as_str() } else { "minecraft:zombie" };
    let (namespace, path) = id.split_once(':').unwrap_or(("minecraft", "zombie"));
    format!("entity.{namespace}.{path}")
}

struct TokenName;

fn name(host: &dyn ClientHost, stack: &mod_api::ItemStack) -> Option<Text> {
    let id = entity_tag(stack)?;
    let entity = entity_description(&id, |id| host.entity_type_exists(id));
    Some(Text::translate(
        "com.minecolonies.coremod.item.adventure.token.name.gui",
        vec![Text::translate(entity, vec![])],
    ))
}

#[mod_api::horizon_part]
impl ItemPart for TokenName {
    fn highlight_tip(&self, host: &dyn ClientHost, event: &mut HighlightTipEvent<'_>) {
        if let Some(text) = name(host, event.stack) {
            *event.name = text;
        }
    }
}

pub(crate) fn item_tooltip(host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
    let Ok(id) = mod_api::Identifier::parse("minecolonies:adventure_token") else { return };
    if host.item_key(&id) != Some(event.stack.item()) || !event.display.name_visible(event.creative) {
        return;
    }
    let (Some(mut text), Some((original, _))) = (name(host, event.stack), event.lines.first_mut()) else { return };
    text.style = original.style.clone();
    *original = text;
}

pub(super) fn register(registrar: &mut dyn Registrar) {
    let item = registrar.item_key("minecolonies:adventure_token");
    registrar.item_part(item, TokenName);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn description_uses_registry_and_java_zombie_fallback() {
        assert_eq!(entity_description("cow", |id| id == "minecraft:cow"), "entity.minecraft.cow");
        assert_eq!(entity_description("example:guard", |_| true), "entity.example.guard");
        assert_eq!(entity_description("not:registered", |_| false), "entity.minecraft.zombie");
    }
}
