//! Short-lived Mojang-style views over callback hosts and SDK handles.
pub use crate::pure::world::*;
pub use mod_api::{BlockPos, EquipmentSlot, Hand as InteractionHand, SoundSource, Vec3, WaterTicket};
use mod_api::*;
mod stack;
mod drops;
pub use drops::{drop_stack_pieces, DroppedPiece};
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

/// Result of a non-atomic stack drop. Already spawned entities remain on failure.
pub struct DropStackResult {
    /// The pieces the drop drew, in spawn order.
    pub pieces: Vec<DroppedPiece>,
    /// The entities that were created, with the item count each one carries.
    pub spawned: Vec<(EntityRef, u32)>,
    /// Why the drop stopped early, if it did.
    pub failure: Option<DropStackFailure>,
}

/// Why a stack drop stopped; later pieces were not attempted.
pub enum DropStackFailure {
    Stack(StackError),
    Write(StackWriteError),
    Refused,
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
    /// Server-only biome read; returns None on clients, stale levels or unloaded
    /// selected biome columns. Never generates or loads chunks.
    pub fn biome_at(&self, pos: BlockPos) -> Option<String> {
        self.level.biome_at(self.host(), coords(pos))
    }
    /// Server-only level rain state; None on clients or unavailable levels.
    pub fn is_raining(&self) -> Option<bool> { self.level.is_raining(self.host()) }
    /// Server-only sky visibility; None on clients, stale levels or unloaded positions.
    /// Does not load chunks.
    pub fn can_see_sky(&self, pos: BlockPos) -> Option<bool> {
        self.level.can_see_sky(self.host(), coords(pos))
    }
    /// Whether a water ticket covers this position. False on clients or unavailable
    /// levels. Does not load chunks.
    pub fn has_water_ticket(&self, pos: BlockPos) -> bool {
        self.level.has_water_ticket(self.host(), coords(pos))
    }
    /// Add a server-only watered area, with inclusive minimum and exclusive maximum
    /// bounds, as in `FarmlandWaterManager.addAABBTicket`. The ticket belongs to
    /// the calling mod, is not saved, and is removed on mod disable or level unload.
    /// Returns None on clients, invalid bounds or unavailable levels; loads no chunks.
    pub fn add_water_ticket(&mut self, min: BlockPos, max: BlockPos) -> Option<WaterTicket> {
        let HostSide::Server(host) = &mut self.side else { return None };
        self.level.add_water_ticket(*host, coords(min), coords(max))
    }
    /// Remove a ticket owned by the calling mod. False on clients or if the
    /// ticket is stale, already removed, or not owned by this mod.
    pub fn remove_water_ticket(&mut self, ticket: WaterTicket) -> bool {
        let HostSide::Server(host) = &mut self.side else { return false };
        ticket.remove(*host)
    }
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
    /// Server-only nearby level event, sent to all nearby players. Vanilla numbers
    /// the 1000s as sounds and the 2000s as particles; 2001 shows block-break
    /// particles and sound for the block state id in `data` (it does not remove
    /// the block). Returns false on clients, unavailable levels, or an invalid
    /// state id for events 2001, 2014 and 3008.
    pub fn play_level_event(&mut self, id: i32, pos: BlockPos, data: i32) -> bool {
        let HostSide::Server(host) = &mut self.side else { return false };
        self.level.level_event(*host, id, coords(pos), data)
    }
    /// Server-only nearby level event, excluding `except` from its recipients.
    /// `None` sends to all nearby players; `Some` identifies one player. The
    /// event still occurs in the world: only that player's playback is excluded.
    /// Returns false for a stale or unresolvable player, or when
    /// [`Self::play_level_event`] would refuse the event.
    pub fn play_level_event_except(&mut self, except: Option<PlayerRef>, id: i32, pos: BlockPos, data: i32) -> bool {
        let HostSide::Server(host) = &mut self.side else { return false };
        self.level.level_event_except(*host, except, id, coords(pos), data)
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
    /// Server only: create and add a mob without `finalize_spawn` or
    /// `finalizeSpawn`. Finalization equipment, variants, riders and attribute
    /// modifiers are not applied. As with ordinary spawning, the mob is not
    /// marked persistent.
    ///
    /// Returns `None` on clients, for an unknown or non-mob kind, non-finite
    /// position, position outside spawnable bounds, unloaded chunk, stale or
    /// unavailable level, exhausted entity IDs, or a join refused by a mod.
    /// Inside a transaction a refused join may only be known at root commit.
    pub fn spawn_mob_unfinalized(&mut self, kind: &str, pos: Vec3) -> Option<EntityRef> {
        let HostSide::Server(host) = &mut self.side else { return None };
        self.level.spawn_mob_unfinalized(*host, kind, xyz(pos))
    }
    /// Construct and add an item entity. This is not a general addFreshEntity
    /// for an already constructed entity.
    pub fn spawn_item(&mut self, pos: Vec3, stack: ItemStack, pickup_delay: u32) -> Option<Result<Option<EntityRef>, StackWriteError>> {
        let HostSide::Server(host) = &mut self.side else { return None };
        Some(self.level.spawn_item(*host, pos.x, pos.y, pos.z, stack, pickup_delay))
    }
    /// Server-only item spawn with explicit motion in blocks per tick.
    ///
    /// Unlike this method, [`Self::spawn_item`] chooses random motion; neither
    /// method splits stacks. `pickup_delay` is in ticks (vanilla drops use 10).
    /// Returns None on clients; the inner None means an empty or unknown item,
    /// non-finite coordinates or motion, unavailable/stale level, exhausted
    /// entity IDs, or a refused join. Writes can also return an error. Inside a
    /// transaction, a join can be deferred until the root commit.
    pub fn spawn_item_with_motion(&mut self, pos: Vec3, stack: ItemStack, motion: [f64; 3], pickup_delay: u32) -> Option<Result<Option<EntityRef>, StackWriteError>> {
        let HostSide::Server(host) = &mut self.side else { return None };
        Some(self.level.spawn_item_with_motion(*host, pos.x, pos.y, pos.z, stack, motion, pickup_delay))
    }

    /// Copy and spill a stack like a vanilla container, without consuming it.
    ///
    /// Server only: None means client or unavailable level random. The result
    /// reports every spawned entity and count even when a later piece fails;
    /// retrying the entire operation can duplicate those items. A refusal
    /// includes unknown/empty items, non-finite position or motion, stale level,
    /// exhausted entity IDs and a rejected join. A transaction can defer join
    /// until root commit. `pickup_delay` is ticks; vanilla uses 10.
    pub fn drop_item_stack(&mut self, pos: Vec3, stack: &ItemStack, pickup_delay: u32) -> Option<DropStackResult> {
        let pieces = self.random(|random| drop_stack_pieces(random, pos, stack.count()))?;
        let mut result = DropStackResult { pieces: Vec::new(), spawned: Vec::new(), failure: None };
        for piece in pieces {
            let mut copy = stack.clone();
            if let Err(error) = copy.set_count(piece.count) {
                result.failure = Some(DropStackFailure::Stack(error));
                break;
            }
            match self.spawn_item_with_motion(piece.pos, copy, piece.motion, pickup_delay) {
                Some(Ok(Some(entity))) => {
                    result.spawned.push((entity, piece.count));
                    result.pieces.push(piece);
                }
                Some(Err(error)) => { result.failure = Some(DropStackFailure::Write(error)); break; }
                Some(Ok(None)) | None => { result.failure = Some(DropStackFailure::Refused); break; }
            }
        }
        Some(result)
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
