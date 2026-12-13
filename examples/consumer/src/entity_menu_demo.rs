//! A small entity-bound menu opened by interacting with a cow.
use horizon_core_api::entity_menu::{self, EntityMenuOptions};
use mod_api::{ClientHost, EntityInteractEvent, HostSide, InteractionResult, MenuPart, MenuScreenEvent, Screen, Text};

pub struct CowMenu;

#[mod_api::horizon_part]
impl MenuPart for CowMenu {
    fn menu_screen(&self, _host: &dyn ClientHost, _event: &mut MenuScreenEvent<'_>) -> Option<Screen> {
        Some(Screen {
            width: 176.0,
            height: 166.0,
            slots: vec![Some([62.0, 35.0]), Some([80.0, 35.0]), Some([98.0, 35.0])],
            inventory_x: 8.0,
            inventory_y: 84.0,
            ..Screen::default()
        })
    }
}

pub fn interact(host: HostSide<'_>, event: &mut EntityInteractEvent<'_>) -> Option<InteractionResult> {
    if event.kind != "minecraft:cow" { return None; }
    let HostSide::Server(host) = host else { return None; };
    let player = host.players().acting_player()?;
    let entity = host.entity(u32::try_from(event.entity).ok()?)?;
    let menu = host.menu_keys().into_iter().find(|key| key.id(host) == "hca_consumer:cow")?;
    let options = EntityMenuOptions { max_distance: 6.0, ..EntityMenuOptions::default() };
    match entity_menu::open(host, player, entity, menu, Text::literal(format!("Cow #{}", entity.id())), &[], options) {
        Ok(Some(_)) => Some(InteractionResult::SuccessServer),
        _ => None,
    }
}
