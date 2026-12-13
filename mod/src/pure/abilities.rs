//! Case-sensitive ability names, independent of the game.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ItemAbility(pub &'static str);
impl ItemAbility {
    pub const fn name(self) -> &'static str { self.0 }
}

#[allow(non_snake_case)]
pub mod ItemAbilities {
    use super::ItemAbility;
    pub const SHIELD_BLOCK: ItemAbility = ItemAbility("shield_block");
    pub const SHEARS_HARVEST: ItemAbility = ItemAbility("shears_harvest");
    pub const SHEARS_CARVE: ItemAbility = ItemAbility("shears_carve");
}
pub use ItemAbilities as ToolActions;
