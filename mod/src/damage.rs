//! Damage type ids resolve against the target's registry at hurt time.
use mod_api::{EntityRef, LevelRef, ServerHost};

pub trait LevelDamage {
    fn damage_sources(self) -> DamageSources;
}
impl LevelDamage for LevelRef {
    fn damage_sources(self) -> DamageSources { DamageSources }
}
pub struct DamageSources;
pub struct DamageSource<'a> {
    pub key: &'a str,
    pub direct: Option<EntityRef>,
    pub causing: Option<EntityRef>,
}
impl DamageSources {
    pub fn source<'a>(&self, key: &'a str, attacker: Option<EntityRef>) -> DamageSource<'a> {
        DamageSource { key, direct: attacker, causing: attacker }
    }
}
impl DamageSource<'_> {
    pub fn hurt(&self, host: &mut dyn ServerHost, target: EntityRef, amount: f32) -> Option<bool> {
        target.hurt(host, self.key, amount, self.direct, self.causing)
    }
}
