//! Axe stripping through the SDK's scoped block tool-modification hook.
struct Strip { destination: String }

#[mod_api::horizon_part]
impl mod_api::BlockPart for Strip {
    fn tool_modified_state(&self, host: &dyn mod_api::Host, event: &mut mod_api::ToolModifiedStateEvent<'_>) -> mod_api::Flow {
        if event.tool.ability != mod_api::ToolAbility::AxeStrip {
            return mod_api::Flow::Continue;
        }
        let Some(source) = host.block_state_string(event.state) else { return mod_api::Flow::Continue };
        let axis = source.split_once('[').and_then(|(_, properties)| {
            properties.trim_end_matches(']').split(',').find_map(|p| p.strip_prefix("axis="))
        });
        let target = match axis {
            Some(axis) => format!("{}[axis={}]", self.destination, axis),
            None => self.destination.clone(),
        };
        if let Some(state) = host.block_state_id(&target) {
            *event.final_state = Some(state);
        }
        mod_api::Flow::Continue
    }
}

pub fn add(registrar: &mut dyn mod_api::Registrar, source: &str, destination: impl Into<String>) {
    let key = registrar.block_key(source);
    registrar.block_part(key, Strip { destination: destination.into() });
}
