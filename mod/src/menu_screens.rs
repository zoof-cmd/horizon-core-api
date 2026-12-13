//! Registration of a layout for a content-owned, blockless menu.
use mod_api::{ClientHost, MenuPart, MenuScreenEvent, Registrar, Screen};

type Factory = dyn Fn(&dyn ClientHost, &mut MenuScreenEvent<'_>) -> Option<Screen> + Send + Sync;
struct ScreenPart(Box<Factory>);

#[mod_api::horizon_part]
impl MenuPart for ScreenPart {
    fn menu_screen(&self, host: &dyn ClientHost, event: &mut MenuScreenEvent<'_>) -> Option<Screen> {
        (self.0)(host, event)
    }
}

/// Attach the screen layout using the owning consumer's registrar during registration.
pub fn register(
    registrar: &mut dyn Registrar,
    menu: &str,
    factory: impl Fn(&dyn ClientHost, &mut MenuScreenEvent<'_>) -> Option<Screen> + Send + Sync + 'static,
) {
    registrar.menu_part(menu, ScreenPart(Box::new(factory)));
}
