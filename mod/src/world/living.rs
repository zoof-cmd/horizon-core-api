use mod_api::*;

pub struct LivingEntity<'a> {
    host: &'a mut dyn ServerHost,
    living: LivingRef,
}

impl<'a> LivingEntity<'a> {
    pub fn replace_transient_modifier(&mut self, attribute: &str, modifier: AttributeModifier) -> bool {
        self.living.replace_attribute_modifier(self.host, attribute, modifier, ModifierLifetime::Transient)
    }
    pub fn remove_modifier(&mut self, attribute: &str, id: &Identifier) -> bool {
        self.living.remove_attribute_modifier(self.host, attribute, id)
    }
    pub fn new(host: &'a mut dyn ServerHost, living: LivingRef) -> Self { Self { host, living } }
    attachment_methods!(|this: &Self| Holder::Entity(this.living.entity().id()));
    pub fn get_health(&self) -> Option<f32> { self.living.health(self.host) }
    pub fn set_health(&mut self, value: f32) -> bool { self.living.set_health(self.host, value) }
    /// Overrides a mob's species-default maximum air on the server, clamping its current air.
    ///
    /// The override persists in the non-vanilla NBT key `MaxAirSupply`. Players and
    /// guests have a fixed maximum of 300 and return false, as do non-mobs. The
    /// client bubble bar still uses the species default, not this override.
    pub fn set_max_air_supply(&mut self, max: i32) -> bool {
        self.living.entity().set_max_air_supply(self.host, max)
    }
    pub fn heal(&mut self, amount: f32) -> bool { self.living.heal(self.host, amount) }
    pub fn hurt(&mut self, damage_type: &str, amount: f32, direct: Option<EntityRef>,
        causing: Option<EntityRef>) -> Option<bool> {
        self.living.entity().hurt(self.host, damage_type, amount, direct, causing)
    }
    pub fn add_effect(&mut self, effect: &super::MobEffectInstance) -> bool {
        self.living.add_effect(self.host, effect)
    }
    pub fn has_effect(&self, key: EffectKey) -> bool {
        self.living.effect(self.host, key).is_some()
    }
    pub fn remove_effect(&mut self, key: EffectKey) -> bool {
        self.living.remove_effect(self.host, key)
    }
    pub fn get_attribute_value(&self, id: &str) -> Option<f64> {
        self.living.attribute_value(self.host, id)
    }
    pub fn is_alive(&self) -> Option<bool> { self.living.alive(self.host) }
    pub fn position(&self) -> Option<Vec3> {
        let [x, y, z] = self.living.entity().position(self.host)?;
        Some(Vec3::new(x, y, z))
    }
    pub fn block_position(&self) -> Option<BlockPos> {
        let [x, y, z] = self.living.entity().block_position(self.host)?;
        Some(BlockPos::new(x, y, z))
    }
    pub fn get_item_by_slot(&self, slot: EquipmentSlot) -> Option<ItemStack> {
        self.living.equipment(self.host, slot)
    }
}
