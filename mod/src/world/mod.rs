//! Short-lived Mojang-style views over callback hosts and SDK handles.
pub use crate::pure::world::*;
pub use mod_api::{BlockPos, EquipmentSlot, Hand as InteractionHand, SoundSource, Vec3};
use mod_api::*;
mod stack;
pub use stack::ItemStackExt;
pub use mod_api::ItemStack;
pub use mod_api::ActiveEffect as MobEffectInstance;

macro_rules! attachment_methods {
    ($holder:expr) => {
        pub fn get_attached<T: Clone + Send + Sync + 'static>(&mut self, kind: &AttachmentType<T>) -> Result<Option<T>, AttachmentError> {
            let holder = $holder(self);
            kind.get_existing(self.host, holder)
        }
        pub fn has_attached<T: Clone + Send + Sync + 'static>(&mut self, kind: &AttachmentType<T>) -> Result<bool, AttachmentError> {
            let holder = $holder(self);
            kind.has(self.host, holder)
        }
        pub fn set_attached<T: Clone + Send + Sync + 'static>(&mut self, kind: &AttachmentType<T>, value: T) -> Result<(), AttachmentError> {
            let holder = $holder(self);
            kind.set(self.host, holder, value)
        }
        pub fn remove_attached<T: Clone + Send + Sync + 'static>(&mut self, kind: &AttachmentType<T>) -> Result<Option<T>, AttachmentError> {
            let holder = $holder(self);
            let old = kind.get_existing(self.host, holder)?;
            kind.remove(self.host, holder)?;
            Ok(old)
        }
        /// Reads or initializes a value, then writes the returned replacement.
        pub fn modify_attached<T: Clone + Send + Sync + 'static>(&mut self, kind: &AttachmentType<T>, modify: impl FnOnce(T) -> T) -> Result<T, AttachmentError> {
            let holder = $holder(self);
            let value = kind.get(self.host, holder)?;
            let (to_store, updated) = crate::pure::world::prepare_attachment_update(value, modify);
            kind.set(self.host, holder, to_store)?;
            Ok(updated)
        }
    }
}

mod player;
mod living;
pub use living::LivingEntity;
pub use player::{Player, ServerPlayer, ItemCooldowns};

fn xyz(v: Vec3) -> [f64; 3] { [v.x, v.y, v.z] }
fn coords(p: BlockPos) -> [i32; 3] { [p.x, p.y, p.z] }

pub trait BlockPosExt {
    fn above(self) -> BlockPos;
    fn below(self) -> BlockPos;
}
impl BlockPosExt for BlockPos {
    fn above(self) -> BlockPos { shifted(self, 1) }
    fn below(self) -> BlockPos { shifted(self, -1) }
}
fn shifted(pos: BlockPos, dy: i32) -> BlockPos {
    let [x, y, z] = offset(coords(pos), [0, dy, 0]);
    BlockPos::new(x, y, z)
}

#[derive(Debug)]
pub enum SetBlockError {
    Client,
    UnsupportedFlags(i32),
    Write(LevelWriteError),
}

pub struct Level<'a> {
    side: HostSide<'a>,
    level: LevelRef,
}

impl<'a> Level<'a> {
    pub fn new(side: HostSide<'a>, level: LevelRef) -> Self { Self { side, level } }
    pub fn server(host: &'a mut dyn ServerHost, level: LevelRef) -> Self {
        Self::new(HostSide::Server(host), level)
    }
    fn host(&self) -> &dyn Host {
        match &self.side {
            HostSide::Server(h) => &**h,
            HostSide::Client(h) => &**h,
        }
    }
    pub fn is_client_side(&self) -> bool { matches!(self.side, HostSide::Client(_)) }
    pub fn dimension(&self) -> DimensionKey { self.level.dimension() }
    pub fn get_game_time(&self) -> Option<i64> { self.level.game_time(self.host()) }
    pub fn get_day_time(&self) -> Option<i64> { self.level.day_time(self.host()) }
    pub fn get_block_state(&self, pos: BlockPos) -> Option<BlockState> {
        self.level.block_state(self.host(), coords(pos))
    }
    pub fn get_block_entity(&self, pos: BlockPos) -> Option<BlockEntityRef> {
        self.host().block_entity(self.level, coords(pos))
    }
    pub fn set_block(&mut self, pos: BlockPos, state: BlockState, bits: i32) -> Result<bool, SetBlockError> {
        let HostSide::Server(host) = &mut self.side else { return Err(SetBlockError::Client) };
        if !supported_flags(bits) { return Err(SetBlockError::UnsupportedFlags(bits)); }
        use mod_api::BlockUpdateFlags as F;
        let mut flags = F::NONE;
        for flag in [F::NEIGHBORS, F::CLIENTS, F::INVISIBLE, F::KNOWN_SHAPE, F::SUPPRESS_DROPS,
            F::MOVE_BY_PISTON, F::SKIP_SHAPE_UPDATE_ON_WIRE, F::SKIP_BLOCK_ENTITY_SIDE_EFFECTS, F::SKIP_ON_PLACE] {
            if bits & flag.bits() != 0 { flags = flags | flag; }
        }
        self.level.set_block(*host, coords(pos), state, flags).map_err(SetBlockError::Write)
    }
    pub fn destroy_block(&mut self, pos: BlockPos, drop: bool) -> Result<bool, StackWriteError> {
        let HostSide::Server(host) = &mut self.side else { return Ok(false) };
        Ok(self.level.destroy_block(*host, coords(pos), drop, None, false)?.is_some())
    }
    /// Only the broadcast overload is supported. Refuse exclusions rather than leaking sound.
    pub fn play_sound(&mut self, except: Option<PlayerRef>, pos: BlockPos, sound: &str,
        source: SoundSource, volume: f32, pitch: f32) -> bool {
        let HostSide::Server(host) = &mut self.side else { return false };
        except.is_none() && crate::sound::broadcast(*host, self.level, sound, block_center(coords(pos)), source, volume, pitch)
    }
    pub fn add_particle(&mut self, options: &ParticleOptions, at: Vec3, velocity: Vec3) -> bool {
        let HostSide::Client(host) = &mut self.side else { return false };
        host.add_particle(options, xyz(at), xyz(velocity))
    }
    pub fn send_particles(&mut self, options: &ParticleOptions, at: Vec3, count: i32,
        spread: Vec3, speed: f64) -> bool {
        let HostSide::Server(host) = &mut self.side else { return false };
        self.level.send_particles(*host, options, None, xyz(at), xyz(spread), speed, count)
    }
    pub fn get_entities(&self, area: AABB, mut filter: impl FnMut(EntityRef) -> bool) -> Option<Vec<EntityRef>> {
        let HostSide::Server(host) = &self.side else { return None };
        let mut entities = self.level.entities_in(&**host, area.min, area.max)?;
        entities.retain(|e| filter(*e));
        Some(entities)
    }
    pub fn spawn_mob(&mut self, kind: &str, pos: Vec3, reason: SpawnReason) -> Option<EntityRef> {
        let HostSide::Server(host) = &mut self.side else { return None };
        self.level.spawn_mob(*host, kind, xyz(pos), reason)
    }
    /// Construct and add an item entity. This is not a general addFreshEntity
    /// for an already constructed entity.
    pub fn spawn_item(&mut self, pos: Vec3, stack: ItemStack, pickup_delay: u32) -> Option<Result<Option<EntityRef>, StackWriteError>> {
        let HostSide::Server(host) = &mut self.side else { return None };
        Some(self.level.spawn_item(*host, pos.x, pos.y, pos.z, stack, pickup_delay))
    }
    /// None on the client; server errors are preserved.
    pub fn explode(&mut self, source: Option<EntityRef>, at: Vec3, radius: f32, fire: bool,
        interaction: ExplosionInteraction, settings: ExplosionSettings) -> Option<Result<(), ExplodeError>> {
        let HostSide::Server(host) = &mut self.side else { return None };
        Some(self.level.explode(*host, source, xyz(at), radius, fire, interaction, settings))
    }
    /// Draw and commit the advanced server stream, rather than returning a detached snapshot.
    pub fn random<T>(&mut self, draw: impl FnOnce(&mut LegacyRandom) -> T) -> Option<T> {
        let HostSide::Server(host) = &mut self.side else { return None };
        self.level.with_random(*host, draw)
    }
}
