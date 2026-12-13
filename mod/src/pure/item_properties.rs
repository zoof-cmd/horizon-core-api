//! Item declaration properties independent of the game.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Properties {
    pub max_stack_size: Option<u8>,
    pub durability: Option<u32>,
}
impl Properties {
    pub const fn new() -> Self { Self { max_stack_size: None, durability: None } }
    pub fn stacks_to(mut self, count: u8) -> Self { self.max_stack_size = Some(count); self }
    /// Like Java's durability setter, this makes the item non-stackable.
    pub fn durability(mut self, damage: u32) -> Self {
        self.durability = Some(damage);
        self.max_stack_size = Some(1);
        self
    }
}
impl Default for Properties { fn default() -> Self { Self::new() } }
