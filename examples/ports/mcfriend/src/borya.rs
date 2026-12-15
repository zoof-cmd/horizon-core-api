//! A marked vanilla cat is a temporary body until Fork supports living mod entities.
use horizon_core_api::attachments::{
    self, AttachmentCodec, AttachmentError, AttachmentType, Audience, Holder,
};
use horizon_core_api::entity_events::ALLOW_DEATH;
use horizon_core_api::fabric::ServerPlayConnectionEvents;
use horizon_core_api::mob_ai::{
    FollowOwnerGoal, Goal, GoalContext, GoalFlags, GoalRegistrar, TamableAnimal,
};
use mod_api::{
    AttachmentHolder, Compound, EntityPart, EntityRef, Host, Registrar, ServerHost, SpawnReason,
    Tag, Text,
};

fn empty() -> Compound {
    Compound::new()
}
fn encode(value: &Compound) -> Result<Compound, AttachmentError> {
    Ok(value.clone())
}
fn decode(value: &Compound) -> Result<Compound, AttachmentError> {
    Ok(value.clone())
}

// One saved, tracking-synchronised compound is both the identity marker and the
// class-local data container. Unknown original NBT fields survive a round trip.
static BORYA: AttachmentType<Compound> = attachments::saved(
    "mcfriend",
    "borya",
    empty,
    AttachmentCodec { encode, decode },
    false,
    Audience::TrackingClients,
);
pub(crate) fn marked(host: &dyn Host, entity: EntityRef) -> bool {
    // Query, never get(): this must not create a Borya marker on ordinary cats.
    host.attachment_query(BORYA.namespace, BORYA.name)
        .query(&BORYA)
        .ok()
        .and_then(|query| query.get(AttachmentHolder::Entity(entity)).ok().flatten())
        .is_some()
}

fn data(host: &dyn Host, entity: EntityRef) -> Option<Compound> {
    host.attachment_query(BORYA.namespace, BORYA.name)
        .query(&BORYA)
        .ok()?
        .get(AttachmentHolder::Entity(entity))
        .ok()
        .flatten()
}

pub(crate) fn bed_memory(host: &dyn Host, entity: EntityRef) -> Option<crate::home::BedMemory> {
    let data = data(host, entity)?;
    let Tag::Compound(nbt) = data.get(&"nbt".into())? else {
        return None;
    };
    Some(crate::home::BedMemory::load(nbt))
}

pub(crate) fn home_memory(host: &dyn Host, entity: EntityRef) -> Option<crate::home::HomeMemory> {
    let data = data(host, entity)?;
    let Tag::Compound(nbt) = data.get(&"nbt".into())? else {
        return None;
    };
    Some(crate::home::HomeMemory::load(nbt))
}

pub(crate) fn set_home_memory(
    host: &mut dyn ServerHost,
    entity: EntityRef,
    memory: &crate::home::HomeMemory,
) -> Result<(), String> {
    let mut data = data(host, entity).ok_or("Borya attachment unavailable")?;
    let Some(Tag::Compound(nbt)) = data.get_mut(&"nbt".into()) else {
        return Err("Borya NBT unavailable".into());
    };
    memory.save(nbt);
    BORYA
        .set(host, Holder::Entity(entity.id()), data)
        .map_err(|e| format!("{e:?}"))
}

pub(crate) fn set_bed_memory(
    host: &mut dyn ServerHost,
    entity: EntityRef,
    bed: crate::home::BedMemory,
) -> Result<(), String> {
    let mut data = data(host, entity).ok_or("Borya attachment unavailable")?;
    let Some(Tag::Compound(nbt)) = data.get_mut(&"nbt".into()) else {
        return Err("Borya NBT unavailable".into());
    };
    bed.save(nbt);
    BORYA
        .set(host, Holder::Entity(entity.id()), data)
        .map_err(|e| format!("{e:?}"))
}

pub(crate) fn sleep_state(host: &dyn Host, entity: EntityRef) -> Option<crate::home::SleepState> {
    let data = data(host, entity)?;
    let Tag::Compound(nbt) = data.get(&"nbt".into())? else {
        return None;
    };
    Some(crate::home::SleepState::load(nbt))
}

pub(crate) fn set_sleep_state(
    host: &mut dyn ServerHost,
    entity: EntityRef,
    sleep: crate::home::SleepState,
) -> Result<(), String> {
    let mut data = data(host, entity).ok_or("Borya attachment unavailable")?;
    let Some(Tag::Compound(nbt)) = data.get_mut(&"nbt".into()) else {
        return Err("Borya NBT unavailable".into());
    };
    sleep.save(nbt);
    BORYA
        .set(host, Holder::Entity(entity.id()), data)
        .map_err(|e| format!("{e:?}"))
}

pub(crate) fn sleep_yield_until(host: &dyn Host, entity: EntityRef) -> Option<i64> {
    let data = data(host, entity)?;
    let Tag::Compound(nbt) = data.get(&"nbt".into())? else {
        return None;
    };
    match nbt.get(&"hcaYieldUntil".into()) {
        Some(Tag::Long(tick)) => Some(*tick),
        _ => None,
    }
}

pub(crate) fn remember_sleep_yield(
    host: &mut dyn ServerHost,
    entity: EntityRef,
    until: i64,
) -> Result<(), String> {
    let mut data = data(host, entity).ok_or("Borya attachment unavailable")?;
    let Some(Tag::Compound(nbt)) = data.get_mut(&"nbt".into()) else {
        return Err("Borya NBT unavailable".into());
    };
    crate::home::SleepState::default().save(nbt);
    nbt.insert("hcaYieldUntil".into(), Tag::Long(until));
    BORYA
        .set(host, Holder::Entity(entity.id()), data)
        .map_err(|e| format!("{e:?}"))
}

fn follow_enabled(data: &Compound) -> bool {
    !matches!(data.get(&"follow".into()), Some(Tag::Byte(0)))
}

pub(crate) fn nearby_owned(host: &dyn ServerHost, player: mod_api::PlayerRef) -> Option<EntityRef> {
    let entity = player.entity();
    let level = entity.level(host)?;
    let pos = entity.position(host)?;
    let min = pos.map(|v| v - 128.0);
    let max = pos.map(|v| v + 128.0);
    level
        .entities_in(host, min, max)?
        .into_iter()
        .filter_map(|candidate| {
            let data = data(host, candidate)?;
            let Tag::LongArray(owner) = data.get(&"owner".into())? else {
                return None;
            };
            if owner.len() != 2
                || (((owner[0] as u64 as u128) << 64) | owner[1] as u64 as u128) != player.uuid()
            {
                return None;
            }
            let target = candidate.position(host)?;
            let distance = (0..3).map(|i| (pos[i] - target[i]).powi(2)).sum::<f64>();
            (distance <= 128.0 * 128.0).then_some((candidate, distance))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(entity, _)| entity)
}

pub(crate) fn follows(host: &dyn Host, entity: EntityRef) -> bool {
    data(host, entity).is_some_and(|data| follow_enabled(&data))
}

pub(crate) fn combat_active(host: &dyn Host, entity: EntityRef) -> bool {
    data(host, entity).is_some_and(
        |data| matches!(data.get(&"hcaCombat".into()), Some(Tag::Byte(value)) if *value != 0),
    )
}

pub(crate) fn set_combat_active(
    host: &mut dyn ServerHost,
    entity: EntityRef,
    active: bool,
) -> Result<(), String> {
    let mut data = data(host, entity).ok_or("Borya attachment unavailable")?;
    let was_active = matches!(data.get(&"hcaCombat".into()), Some(Tag::Byte(value)) if *value != 0);
    if was_active == active {
        return Ok(());
    }
    data.insert("hcaCombat".into(), Tag::Byte(i8::from(active)));
    BORYA
        .set(host, Holder::Entity(entity.id()), data)
        .map_err(|e| format!("{e:?}"))
}

fn wood_busy(host: &dyn Host, entity: EntityRef) -> bool {
    wood_request(host, entity).is_some_and(|request| {
        !request.tree_logs().is_empty()
            && matches!(request.step().as_deref(), Some("ИДТИ" | "РУБИТЬ"))
    })
}

pub(crate) fn wood_request(host: &dyn Host, entity: EntityRef) -> Option<crate::wood::Request> {
    let data = data(host, entity)?;
    let Tag::Compound(nbt) = data.get(&"nbt".into())? else {
        return None;
    };
    let Tag::Compound(request) = nbt.get(&"Дрова".into())? else {
        return None;
    };
    Some(crate::wood::Request::load(request.clone()))
}

pub(crate) fn mine_data(host: &dyn Host, entity: EntityRef) -> Option<Compound> {
    let data = data(host, entity)?;
    let Tag::Compound(nbt) = data.get(&"nbt".into())? else {
        return None;
    };
    let Tag::Compound(mine) = nbt.get(&"СвояШахта".into())? else {
        return None;
    };
    Some(mine.clone())
}

pub(crate) fn set_mine_data(
    host: &mut dyn ServerHost,
    entity: EntityRef,
    mine: Compound,
) -> Result<(), String> {
    let mut data = data(host, entity).ok_or("Borya attachment unavailable")?;
    let Some(Tag::Compound(nbt)) = data.get_mut(&"nbt".into()) else {
        return Err("Borya NBT unavailable".into());
    };
    nbt.insert("СвояШахта".into(), Tag::Compound(mine));
    BORYA
        .set(host, Holder::Entity(entity.id()), data)
        .map_err(|e| format!("{e:?}"))
}

pub(crate) fn set_wood_request(
    host: &mut dyn ServerHost,
    entity: EntityRef,
    request: &crate::wood::Request,
) -> Result<(), String> {
    let mut data = data(host, entity).ok_or("Borya attachment unavailable")?;
    let Some(Tag::Compound(nbt)) = data.get_mut(&"nbt".into()) else {
        return Err("Borya NBT unavailable".into());
    };
    nbt.insert("Дрова".into(), Tag::Compound(request.save()));
    BORYA
        .set(host, Holder::Entity(entity.id()), data)
        .map_err(|e| format!("{e:?}"))
}

pub(crate) fn set_follow(
    host: &mut dyn ServerHost,
    entity: EntityRef,
    enabled: bool,
) -> Result<(), String> {
    let mut data = data(host, entity).ok_or("Borya attachment unavailable")?;
    data.insert("follow".into(), Tag::Byte(i8::from(enabled)));
    BORYA
        .set(host, Holder::Entity(entity.id()), data)
        .map_err(|e| format!("{e:?}"))
}

fn initial_data(owner: u128) -> Compound {
    let mut tracked = Compound::new();
    // FACE and SAYS are NBT compounds in the Java DataTracker.
    // TODO: initialize the full Eyes.начало Face.CALM in the face group.
    tracked.insert("FACE".into(), Tag::Compound(Compound::new()));
    let mut says = Compound::new();
    says.insert("т".into(), Tag::String("".into()));
    says.insert("как".into(), Tag::String("спокойно".into()));
    says.insert("н".into(), Tag::Int(0));
    tracked.insert("SAYS".into(), Tag::Compound(says));
    tracked.insert("VEIN".into(), Tag::Int(0));
    tracked.insert("VEIN_HOLD".into(), Tag::Float(0f32.to_bits()));
    tracked.insert("LIE".into(), Tag::Int(-1));
    for key in ["SHOWS", "LOOKS", "TIGHT"] {
        tracked.insert(key.into(), Tag::Byte(0));
    }
    tracked.insert("HUNT".into(), Tag::Float(0f32.to_bits()));

    let mut nbt = Compound::new();
    // The rest of the original nested state is preserved here as it is ported
    // by the home, inventory, task, diary, face and talk groups.
    for key in [
        "Обморок",
        "Погиб",
        "ПроводыОтказ",
        "ПроводыБросили",
        "РазбудилиДоУтра",
        "РазбудилиБезСил",
        "ОбидаЗаСтену",
        "НораСтоя",
        "УДома",
        "ДомойПоКнопке",
        "ДомойРазошлись",
        "Поздороваться",
        "БылРядом",
        "ЗаМнойДалеко",
        "ПешкомПослеСмерти",
    ] {
        nbt.insert(key.into(), Tag::Byte(0));
    }
    nbt.insert("Проводы".into(), Tag::Int(0));
    nbt.insert("ТвоихСмертей".into(), Tag::Int(-1));
    nbt.insert("УдаровВоСне".into(), Tag::Int(0));
    nbt.insert("ЗаМнойС".into(), Tag::Long(0));
    for key in ["РазбудилиВ", "ОбиделсяДо", "УдарыВоСнеС"] {
        nbt.insert(key.into(), Tag::Long(-1));
    }
    nbt.insert("НораОткрыть".into(), Tag::LongArray(Vec::new()));
    nbt.insert("НораВход".into(), Tag::LongArray(Vec::new()));
    nbt.insert("ДроваОтказ".into(), Tag::String("".into()));
    // HomeMemory.save stores these in the entity NBT; Дом is absent until known.
    crate::home::HomeMemory::default().save(&mut nbt);
    nbt.insert("Инвентарь".into(), Tag::Compound(Compound::new()));
    nbt.insert("Выключатели".into(), Tag::Compound(Compound::new()));
    let mut data = Compound::new();
    data.insert(
        "owner".into(),
        Tag::LongArray(vec![(owner >> 64) as i64, owner as i64]),
    );
    data.insert("name".into(), Tag::String("Боря".into()));
    data.insert("nbt".into(), Tag::Compound(nbt));
    data.insert("tracked".into(), Tag::Compound(tracked));
    data
}

struct CatGoals;
#[mod_api::horizon_part]
impl EntityPart for CatGoals {
    fn register_goals(&self, goals: &mut GoalRegistrar<'_>) {
        // Construction has no per-instance attachment access; guard every use.
        // TODO(Fork): goal selector removal for this marked entity only.
        if let Some(goal) = FollowOwnerGoal::new(1.0, 4.0, 2.0) {
            goals.add_goal(
                0,
                BoryaFollow {
                    follow: goal,
                    tasks: crate::tasks::Scheduler::default(),
                },
            );
        }
    }
}

struct BoryaFollow {
    follow: FollowOwnerGoal,
    tasks: crate::tasks::Scheduler,
}
struct FollowTask<'a>(&'a mut FollowOwnerGoal);
impl<'a, 'world> crate::tasks::Task<GoalContext<'world>> for FollowTask<'a> {
    fn name(&self) -> &str {
        "Follow"
    }
    fn rank(&self) -> i32 {
        10
    }
    fn claims(&mut self, cx: &mut GoalContext<'world>) -> Result<bool, String> {
        Ok(!combat_active(cx.host(), cx.mob().entity())
            && !crate::mine::active(cx.host(), cx.mob().entity())
            && !crate::home::sleep_busy(cx.host(), cx.mob().entity())
            && !wood_busy(cx.host(), cx.mob().entity())
            && follows(cx.host(), cx.mob().entity())
            && self.0.can_use(cx))
    }
    fn begin(&mut self, cx: &mut GoalContext<'world>) -> Result<(), String> {
        self.0.start(cx);
        Ok(())
    }
    fn tick(&mut self, cx: &mut GoalContext<'world>) -> Result<(), String> {
        self.0.tick(cx);
        Ok(())
    }
    fn end(&mut self, cx: &mut GoalContext<'world>) -> Result<(), String> {
        self.0.stop(cx);
        Ok(())
    }
    fn done(&mut self, cx: &mut GoalContext<'world>) -> Result<bool, String> {
        Ok(combat_active(cx.host(), cx.mob().entity())
            || crate::mine::active(cx.host(), cx.mob().entity())
            || crate::home::sleep_busy(cx.host(), cx.mob().entity())
            || wood_busy(cx.host(), cx.mob().entity())
            || !follows(cx.host(), cx.mob().entity())
            || !self.0.can_continue(cx))
    }
}
impl Goal for BoryaFollow {
    fn flags(&self) -> GoalFlags {
        self.follow.flags()
    }
    fn can_use(&mut self, cx: &mut GoalContext<'_>) -> bool {
        marked(cx.host(), cx.mob().entity())
    }
    fn can_continue(&mut self, cx: &mut GoalContext<'_>) -> bool {
        marked(cx.host(), cx.mob().entity())
    }
    fn requires_update_every_tick(&self) -> bool {
        true
    }
    fn start(&mut self, _cx: &mut GoalContext<'_>) {
        // Scheduler begins the selected task on its first tick.
    }
    fn tick(&mut self, cx: &mut GoalContext<'_>) {
        let mut follow = FollowTask(&mut self.follow);
        if let Err(error) = self.tasks.tick(&mut [&mut follow], cx, false) {
            eprintln!("mcfriend: task scheduler: {error}");
        }
    }
    fn stop(&mut self, cx: &mut GoalContext<'_>) {
        let mut follow = FollowTask(&mut self.follow);
        if let Err(error) = self.tasks.interrupt(&mut [&mut follow], cx) {
            eprintln!("mcfriend: task interruption: {error}");
        }
    }
}

pub fn register(registrar: &mut dyn Registrar) {
    registrar.entity_part("minecraft:cat", CatGoals);
    ServerPlayConnectionEvents::JOIN.register(on_join);
    ALLOW_DEATH.register(on_death);
}

fn on_join(host: &mut dyn ServerHost, uuid: u128, _: &str) {
    crate::events::reset_join(uuid);
    // SavedData in 1.0.0 lives in the overworld, not once per player.
    if host.dimension() != "minecraft:overworld" {
        return;
    }
    let Ok(previous) = crate::state::read(host, crate::state::APPEARED) else {
        return;
    };
    if matches!(previous.0.get(&"решено".into()), Some(Tag::Byte(v)) if *v != 0) {
        return;
    }
    let Some(level) = host.level("minecraft:overworld") else {
        return;
    };
    let Some(time) = level.game_time(host) else {
        return;
    };
    let Some(player) = host.player(uuid) else {
        return;
    };
    let in_overworld = player.entity().level(host) == Some(level);
    let pos = player.entity().position(host);
    // 1.0.0 persists the decision even if spawning is not eligible or fails.
    let mut decided = Compound::new();
    decided.insert("решено".into(), Tag::Byte(1));
    if crate::state::write(host, crate::state::APPEARED, crate::state::State(decided)).is_err() {
        return;
    }
    if time >= 1200 || !in_overworld {
        return;
    }
    let Some(pos) = pos else { return };
    // TODO: Spots.near safe placement, initial inventory, greeting and the permanent
    // departure flag belong to their respective feature groups.
    let Some(entity) = level.spawn_mob(host, "minecraft:cat", pos, SpawnReason::Event) else {
        return;
    };
    let Some(living) = host.living(entity) else {
        entity.discard(host);
        return;
    };
    let Some(mob) = host.mob(entity) else {
        entity.discard(host);
        return;
    };
    if !mob.set_persistence_required(host)
        || TamableAnimal(living).tame(host, player).is_err()
        || BORYA
            .set(host, Holder::Entity(entity.id()), initial_data(uuid))
            .is_err()
    {
        entity.discard(host);
        return;
    }
    // Cat defaults are not WalkerEntity's defaults; set the supported live bases.
    if !living.set_attribute_base(host, "minecraft:max_health", 20.0)
        || !living.set_health(host, 20.0)
    {
        entity.discard(host);
        return;
    }
    if !living.set_attribute_base(host, "minecraft:movement_speed", 0.27738461538461534)
        || !living.set_attribute_base(host, "minecraft:step_height", 0.6)
    {
        eprintln!("mcfriend: cat refused a Borya movement attribute");
    }
    let _ = entity.set_custom_name(host, Some(Text::literal("Боря")));
}

fn on_death(host: &mut dyn ServerHost, event: &mut mod_api::LivingDeathEvent<'_>) -> bool {
    if event.kind != "minecraft:cat" {
        return true;
    }
    let Some(entity) = host.entity(event.entity) else {
        return true;
    };
    if !marked(host, entity) {
        return true;
    }
    // TODO(Library): damage-type tag query for BYPASSES_INVULNERABILITY; these
    // are the known vanilla bypasses, not a substitute for datapack tag lookup.
    if matches!(
        event.source.damage_type,
        "minecraft:generic_kill" | "minecraft:out_of_world"
    ) {
        return true;
    }
    let Some(living) = host.living(entity) else {
        return true;
    };
    let Ok(Some(mut data)) = BORYA.get_existing(host, Holder::Entity(entity.id())) else {
        return true;
    };
    if let Some(Tag::Compound(nbt)) = data.get_mut(&"nbt".into()) {
        nbt.insert("Погиб".into(), Tag::Byte(1));
    }
    if BORYA.set(host, Holder::Entity(entity.id()), data).is_err() {
        return true;
    }
    // Cancellation alone leaves health at zero: restore 1 first.
    !living.set_health(host, 1.0)
}

pub fn incoming_damage(
    level: &mut dyn mod_api::LevelRandomHost,
    event: &mut mod_api::LivingIncomingDamageEvent<'_>,
) {
    if event.kind != "minecraft:cat" || event.entity <= 0 {
        return;
    }
    if event.source.damage_type != "minecraft:magic"
        || event.source.causing != 0
        || event.container.new_damage() <= 1.0
    {
        return;
    }
    if !matches!(
        BORYA.get_existing(level.attachments(), Holder::Entity(event.entity as u32)),
        Ok(Some(_))
    ) {
        return;
    }
    // 1.0.0 divides attackerless magic > 1 by 2.5, before armor.
    // TODO: indirect magic is reduced only for potions/clouds; this hook has no
    // entity host to resolve the direct source's kind, so it is not approximated.
    let _ = event.container.scale_original(0.4);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initial_state_retains_owner_and_tracker_defaults() {
        let data = initial_data(0x1234);
        assert_eq!(
            data.get(&"owner".into()),
            Some(&Tag::LongArray(vec![0, 0x1234]))
        );
        let Some(Tag::Compound(tracked)) = data.get(&"tracked".into()) else {
            panic!("tracked")
        };
        assert_eq!(tracked.get(&"LIE".into()), Some(&Tag::Int(-1)));
        assert_eq!(tracked.get(&"SHOWS".into()), Some(&Tag::Byte(0)));
        assert_eq!(decode(&encode(&data).unwrap()).unwrap(), data);
        assert!(follow_enabled(&data));
        let mut stopped = data;
        stopped.insert("follow".into(), Tag::Byte(0));
        assert!(!follow_enabled(&stopped));
    }
}
