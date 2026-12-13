//! Server impact callbacks share the existing cancellable projectile impact bus.
use crate::forge::{NeoForge, event::entity::{ProjectileImpactArgs, ProjectileImpactEvent}};
use mod_api::*;

pub trait ProjectileBehavior: Send + Sync + 'static {
    fn on_hit_entity(&self, impact: &mut ProjectileImpactArgs<'_>, target: u32);
    fn on_hit_block(&self, impact: &mut ProjectileImpactArgs<'_>, pos: BlockPos);
}

pub fn register(kind: &'static str, behavior: impl ProjectileBehavior) {
    NeoForge::EVENT_BUS.add_listener::<ProjectileImpactEvent>(move |impact| {
        if impact.kind != kind { return; }
        if let Some(target) = impact.entity {
            behavior.on_hit_entity(impact, target);
        } else {
            let [x, y, z] = impact.block;
            behavior.on_hit_block(impact, BlockPos::new(x, y, z));
        }
    });
}

pub struct ThrowableItemProjectile;
impl ThrowableItemProjectile {
    /// Spawns the projectile as part of the call. Consumption and cooldowns belong to the caller.
    pub fn shoot_from_rotation(host: &mut dyn ServerHost, owner: LivingRef, kind: &Identifier,
        stack: &ItemStack, offset: f32, power: f32, inaccuracy: f32) -> Option<ProjectileRef> {
        host.spawn_projectile_from_rotation(owner, kind, stack, offset, power, inaccuracy)
    }
}

pub struct AbstractArrow(pub ProjectileRef);
impl AbstractArrow {
    pub fn get_base_damage(&self, host: &dyn Host) -> Option<f64> { self.0.base_damage(host) }
    pub fn set_base_damage(&self, host: &mut dyn ServerHost, damage: f64) -> bool {
        self.0.set_base_damage(host, damage)
    }
    pub fn set_crit_arrow(&self, host: &mut dyn ServerHost, critical: bool) -> bool {
        self.0.set_critical(host, critical)
    }
}

pub struct Block;
impl Block {
    pub fn pop_resource(host: &mut dyn ServerHost, level: LevelRef, pos: BlockPos,
        stack: ItemStack) -> Result<Option<EntityRef>, StackWriteError> {
        level.pop_resource(host, [pos.x, pos.y, pos.z], stack)
    }
}
pub struct ItemEntity;
impl ItemEntity {
    pub fn spawn(host: &mut dyn ServerHost, level: LevelRef, pos: Vec3, stack: ItemStack,
        pickup_delay: u32) -> Result<Option<EntityRef>, StackWriteError> {
        level.spawn_item(host, pos.x, pos.y, pos.z, stack, pickup_delay)
    }
}
pub struct ExperienceOrb;
impl ExperienceOrb {
    pub fn award(host: &mut dyn ServerHost, level: LevelRef, pos: Vec3, amount: u32) -> bool {
        level.award_experience(host, pos.x, pos.y, pos.z, amount)
    }
}
