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

#[derive(Clone, Debug, PartialEq)]
pub struct StatusEffectInstance {
    pub id: String,
    pub duration: i32,
    pub amplifier: u8,
}
impl StatusEffectInstance {
    pub fn new(id: impl Into<String>, duration: i32, amplifier: u8) -> Self {
        Self { id: id.into(), duration, amplifier }
    }
}

#[derive(Default)]
pub struct FoodBuilder {
    nutrition: u32,
    modifier: f32,
    always: bool,
    effects: Vec<(StatusEffectInstance, f32)>,
}
pub struct FoodProperties {
    pub(crate) properties: Properties,
    effects: Vec<(StatusEffectInstance, f32)>,
}
pub type FoodComponent = FoodProperties;
impl FoodProperties {
    pub fn builder() -> FoodBuilder { FoodBuilder::default() }
    pub fn properties(&self) -> Properties { self.properties }
    pub fn effects(&self) -> &[(StatusEffectInstance, f32)] { &self.effects }
}
impl FoodBuilder {
    pub fn nutrition(mut self, n: u32) -> Self { self.nutrition = n; self }
    pub fn saturation_modifier(mut self, modifier: f32) -> Self { self.modifier = modifier; self }
    pub fn always_edible(mut self) -> Self { self.always = true; self }
    pub fn effect(mut self, instance: StatusEffectInstance, probability: f32) -> Self {
        self.effects.push((instance, probability));
        self
    }
    pub fn status_effect(self, instance: StatusEffectInstance, probability: f32) -> Self {
        self.effect(instance, probability)
    }
    pub fn build(self) -> Result<FoodProperties, &'static str> {
        if self.modifier < 0. { return Err("negative saturation modifier"); }
        let properties = Properties::new().food_with_modifier(self.nutrition, self.modifier, self.always);
        properties.validate()?;
        for (instance, p) in &self.effects {
            if !(0.0..=1.0).contains(p) { return Err("invalid effect probability"); }
            if instance.id.is_empty() || instance.duration < -1 { return Err("invalid effect"); }
        }
        Ok(FoodProperties { properties, effects: self.effects })
    }
}
