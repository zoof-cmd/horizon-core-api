//! Explicit till predicates, evaluated for both real and simulated tool actions.
type Predicate = dyn Fn(&dyn mod_api::Host, &mod_api::ToolModifiedStateEvent<'_>) -> bool + Send + Sync;
struct Till { destination: String, predicate: Box<Predicate> }

#[mod_api::horizon_part]
impl mod_api::BlockPart for Till {
    fn tool_modified_state(&self, host: &dyn mod_api::Host, event: &mut mod_api::ToolModifiedStateEvent<'_>) -> mod_api::Flow {
        if event.tool.ability == mod_api::ToolAbility::HoeTill {
            if (self.predicate)(host, event) {
                if let Some(state) = host.block_state_id(&self.destination) {
                    *event.final_state = Some(state);
                }
            } else {
                *event.final_state = None;
            }
        }
        mod_api::Flow::Continue
    }
}

pub fn add(
    registrar: &mut dyn mod_api::Registrar,
    source: &str,
    destination: impl Into<String>,
    predicate: impl Fn(&dyn mod_api::Host, &mod_api::ToolModifiedStateEvent<'_>) -> bool + Send + Sync + 'static,
) {
    let key = registrar.block_key(source);
    registrar.block_part(key, Till { destination: destination.into(), predicate: Box::new(predicate) });
}
