//! Stack-preserving crafting remainder for Java ItemBuildTool.

struct BuildTool;

#[mod_api::horizon_part]
impl mod_api::ItemPart for BuildTool {
    fn crafting_remainder(
        &self,
        _: &dyn mod_api::Host,
        event: &mut mod_api::CraftingRemainderEvent<'_>,
    ) {
        *event.remainder = Some(event.stack.clone());
    }
}

pub(crate) fn register(registrar: &mut dyn mod_api::Registrar) {
    let key = registrar.item_key("structurize:sceptergold");
    registrar.item_part(key, BuildTool);
}
