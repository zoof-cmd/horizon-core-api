//! Colony-bound clipboard, map and quest log.
use mod_api::{Compound, HostSide, InteractionResult, ItemPart, ItemStack, Registrar, Tag, Text};

struct ColonyTool {
    id: &'static str,
    need: &'static str,
    registered: &'static str,
}

const TOOLS: &[ColonyTool] = &[
    ColonyTool { id: "clipboard", need: "com.minecolonies.coremod.item.clipboard.needcolony",
        registered: "com.minecolonies.coremod.item.clipboard.registered" },
    ColonyTool { id: "colonymap", need: "com.minecolonies.core.item.colonymap.needcolony",
        registered: "com.minecolonies.core.item.colonymap.registered" },
    ColonyTool { id: "questlog", need: "com.minecolonies.coremod.item.questlog.needcolony",
        registered: "com.minecolonies.coremod.item.questlog.registered" },
];

fn custom_data(stack: &ItemStack) -> Compound {
    stack.components().and_then(|components| match components.as_nbt().get(&"minecraft:custom_data".into()) {
        Some(Tag::Compound(data)) => Some(data.clone()),
        _ => None,
    }).unwrap_or_default()
}

fn set_colony(stack: &mut ItemStack, colony: Option<i32>) -> bool {
    let mut data = custom_data(stack);
    if let Some(colony) = colony { data.insert("colony".into(), Tag::Int(colony)); }
    let mut components = stack.components().map(|c| c.as_nbt().clone()).unwrap_or_default();
    components.insert("minecraft:custom_data".into(), Tag::Compound(data));
    stack.set_components(components).is_ok()
}

impl ColonyTool {
    fn client_open(&self, host: &mut dyn mod_api::ClientHost, stack: &ItemStack) {
        if !custom_data(stack).contains_key(&"colony".into()) {
            let _ = host.show_action_bar(Text::translate(self.need, vec![]));
            return;
        }
        // TODO(Port) группа 4: WindowClipBoard, WindowColonyMap, WindowQuestLog.
    }
}

#[mod_api::horizon_part]
impl ItemPart for ColonyTool {
    fn use_item(&self, host: HostSide<'_>, event: &mut mod_api::UseItemEvent<'_>) -> Option<InteractionResult> {
        if let HostSide::Client(host) = host { self.client_open(host, event.stack); }
        Some(InteractionResult::Success)
    }

    fn use_on(&self, host: HostSide<'_>, event: &mut mod_api::UseOnEvent<'_>) -> Option<InteractionResult> {
        match host {
            HostSide::Client(host) => {
                let building = host.player(event.player).and_then(|p| p.entity().level(host))
                    .and_then(|level| host.block_entity(level, event.pos))
                    .and_then(|entity| entity.kind(host))
                    .is_some_and(|kind| kind.id(host) == "minecolonies:colonybuilding");
                if !building { self.client_open(host, event.stack); }
            }
            HostSide::Server(host) => {
                let player = host.player(event.player)?;
                let level = player.entity().level(host)?;
                let building = host.block_entity(level, event.pos).filter(|entity|
                    entity.kind(host).is_some_and(|kind| kind.id(host) == "minecolonies:colonybuilding"));
                let colony = building.and_then(|entity| entity.data(host))
                    .and_then(|data| match data.get(&"colony".into()) { Some(Tag::Int(id)) => Some(*id), _ => None });
                let mut stack = event.stack.clone();
                if !set_colony(&mut stack, colony) { return None; }
                let living = host.living(player.entity())?;
                if !matches!(living.set_hand_item(host, event.hand, Some(stack)), Ok(true)) { return None; }
                if let Some(id) = colony {
                    if let Ok(manager) = crate::colony_manager::read_level(host) {
                        if let Some(Tag::String(name)) = manager.colonies.iter()
                            .find(|c| matches!(c.get(&"id".into()), Some(Tag::Int(value)) if *value == id))
                            .and_then(|c| c.get(&"name".into())) {
                            let _ = player.tell(host, Text::translate(self.registered, vec![Text::literal(name.to_string_lossy())]));
                        }
                    }
                }
            }
        }
        Some(InteractionResult::Success)
    }
}

pub(super) fn register(registrar: &mut dyn Registrar) {
    for tool in TOOLS {
        let key = registrar.item_key(&format!("minecolonies:{}", tool.id));
        registrar.item_part(key, ColonyTool { id: tool.id, need: tool.need, registered: tool.registered });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn three_tools_have_distinct_registration_and_missing_colony_messages() {
        assert_eq!(TOOLS.len(), 3);
        assert!(TOOLS.iter().all(|tool| tool.need.contains(tool.id) && tool.registered.contains(tool.id)));
    }
}
