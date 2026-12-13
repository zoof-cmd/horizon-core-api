//! Item declaration properties independent of the game.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rarity { Common, Uncommon, Rare, Epic }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Properties {
    pub max_stack_size: Option<u8>,
    pub durability: Option<u32>,
    pub rarity: Option<Rarity>,
    pub fire_resistant: bool,
    pub food: Option<(u32, f32, bool)>,
}
impl Properties {
    pub const fn new() -> Self { Self { max_stack_size: None, durability: None, rarity: None, fire_resistant: false, food: None } }
    pub fn stacks_to(mut self, count: u8) -> Self { self.max_stack_size = Some(count); self }
    /// Like Java's durability setter, this makes the item non-stackable.
    pub fn durability(mut self, damage: u32) -> Self {
        self.durability = Some(damage);
        self.max_stack_size = Some(1);
        self
    }
    pub fn rarity(mut self, value: Rarity) -> Self { self.rarity = Some(value); self }
    pub fn fire_resistant(mut self) -> Self { self.fire_resistant = true; self }
    pub fn food(mut self, nutrition: u32, saturation: f32, always_eat: bool) -> Self {
        self.food = Some((nutrition, saturation, always_eat));
        self
    }
}
impl Default for Properties { fn default() -> Self { Self::new() } }
