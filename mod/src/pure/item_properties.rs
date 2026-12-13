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
    /// The second argument is the absolute saturation in the food component.
    pub fn food(mut self, nutrition: u32, saturation: f32, always_eat: bool) -> Self {
        self.food = Some((nutrition, saturation, always_eat));
        self
    }
    /// Convert Fabric 1.21 `FoodComponent.Builder.saturationModifier` to absolute saturation.
    pub fn food_with_modifier(self, nutrition: u32, modifier: f32, always_eat: bool) -> Self {
        self.food(nutrition, nutrition as f32 * modifier * 2.0, always_eat)
    }
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.durability.is_some_and(|n| n == 0 || n > i32::MAX as u32) {
            return Err("durability must fit a positive signed integer");
        }
        if self.max_stack_size.is_some_and(|n| n == 0 || n > 99) {
            return Err("stack size must be between 1 and 99");
        }
        if self.durability.is_some() && self.max_stack_size != Some(1) {
            return Err("durable items must have stack size 1");
        }
        if self.food.is_some_and(|(n, s, _)| n > i32::MAX as u32 || !s.is_finite()) {
            return Err("food nutrition must fit a signed integer and saturation must be finite");
        }
        Ok(())
    }
}
impl Default for Properties { fn default() -> Self { Self::new() } }
