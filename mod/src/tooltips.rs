//! Tooltip events and item-attached image components.
use mod_api::{ClientHost, ItemStack, Text, TooltipDisplay};
pub struct ItemTooltipArgs<'a> {
    pub host: &'a dyn ClientHost,
    pub player: u128,
    pub player_entity_id: i32,
    pub stack: &'a ItemStack,
    pub display: &'a TooltipDisplay<'a>,
    pub advanced: bool,
    pub creative: bool,
    pub lines: &'a mut Vec<(Text, u32)>,
}
pub struct ItemTooltipEvent;
impl crate::forge::BusEvent for ItemTooltipEvent { type Args<'a> = ItemTooltipArgs<'a>; }

pub struct GatherArgs<'a> {
    pub host: &'a dyn ClientHost,
    pub stack: &'a ItemStack,
    pub screen_width: i32,
    pub screen_height: i32,
    pub elements: &'a mut Vec<mod_api::TooltipElement>,
    pub max_width: &'a mut i32,
    pub cancelled: bool,
}
pub struct PreArgs<'a> {
    pub host: &'a dyn ClientHost,
    pub draw: &'a mut dyn mod_api::DrawContext,
    pub stack: Option<&'a ItemStack>,
    pub screen_width: i32,
    pub screen_height: i32,
    pub elements: &'a [mod_api::TooltipElement],
    pub place: &'a mut mod_api::TooltipPlace,
    pub cancelled: bool,
}
pub struct TextureArgs<'a> {
    pub host: &'a dyn ClientHost,
    pub stack: Option<&'a ItemStack>,
    pub texture: &'a mut Option<mod_api::Identifier>,
    pub background: &'a mut u32,
    pub border_top: &'a mut u32,
    pub border_bottom: &'a mut u32,
}
#[allow(non_snake_case)]
pub mod RenderTooltipEvent {
    pub struct Texture;
    impl crate::forge::BusEvent for Texture { type Args<'a> = super::TextureArgs<'a>; }
    pub struct GatherComponents;
    impl crate::forge::BusEvent for GatherComponents {
        type Args<'a> = super::GatherArgs<'a>;
        fn is_cancelled(args: &Self::Args<'_>) -> bool { args.cancelled }
    }
    pub struct Pre;
    impl crate::forge::BusEvent for Pre {
        type Args<'a> = super::PreArgs<'a>;
        fn is_cancelled(args: &Self::Args<'_>) -> bool { args.cancelled }
    }
}

type Measure = dyn Fn(&dyn ClientHost, &mut mod_api::TooltipComponentEvent<'_>) -> Option<[f32; 2]> + Send + Sync;
type Draw = dyn Fn(&dyn ClientHost, &mut mod_api::TooltipComponentDrawEvent<'_>) + Send + Sync;
struct ImagePart { measure: Box<Measure>, draw: Box<Draw> }

#[mod_api::horizon_part]
impl mod_api::ItemPart for ImagePart {
    fn tooltip_component(&self, host: &dyn ClientHost, event: &mut mod_api::TooltipComponentEvent<'_>) -> Option<[f32; 2]> {
        (self.measure)(host, event)
    }
    fn tooltip_component_draw(&self, host: &dyn ClientHost, event: &mut mod_api::TooltipComponentDrawEvent<'_>) {
        (self.draw)(host, event);
    }
}

/// Attach one image component to an item via the consumer's own registrar.
pub fn register_image(
    registrar: &mut dyn mod_api::Registrar, item: mod_api::ItemKey,
    measure: impl Fn(&dyn ClientHost, &mut mod_api::TooltipComponentEvent<'_>) -> Option<[f32; 2]> + Send + Sync + 'static,
    draw: impl Fn(&dyn ClientHost, &mut mod_api::TooltipComponentDrawEvent<'_>) + Send + Sync + 'static,
) {
    registrar.item_part(item, ImagePart { measure: Box::new(measure), draw: Box::new(draw) });
}
