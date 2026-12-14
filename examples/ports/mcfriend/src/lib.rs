use mod_api::{Hooks, Registrar, RegistrationContext};

#[derive(Default)]
struct McFriend;

#[mod_api::horizon_mod]
impl Hooks for McFriend {
    fn register(&self, _: &mut dyn Registrar, _: &RegistrationContext) {
        println!("mcfriend: loaded");
    }
}
