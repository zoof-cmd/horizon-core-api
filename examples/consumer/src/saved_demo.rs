use horizon_core_api::attachments::AttachmentError;
use horizon_core_api::saved::{Factory, LevelData, SavedData};
use mod_api::{Compound, Registrar, ServerHost, Tag, Text};
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::sync::{Arc, Mutex};

#[derive(Clone)]
struct Visits(i32);
impl SavedData for Visits {
    fn save(&self, tag: &mut Compound) -> Result<(), AttachmentError> {
        tag.insert("count".into(), Tag::Int(self.0));
        Ok(())
    }
}
fn load(tag: &Compound) -> Result<Visits, AttachmentError> {
    match tag.get(&"count".into()) {
        Some(Tag::Int(n)) => Ok(Visits(*n)),
        _ => Err(AttachmentError::Decode),
    }
}
static PENDING: AtomicI32 = AtomicI32::new(0);
static TICKED: AtomicBool = AtomicBool::new(false);
static CRITERION: AtomicBool = AtomicBool::new(false);
static PLAYER: Mutex<Option<u128>> = Mutex::new(None);

struct Always;
impl mod_api::CriterionTest for Always {
    fn test(&self, _: &dyn mod_api::CriterionContext) -> Result<bool, mod_api::CriterionTestError> {
        CRITERION.store(true, Ordering::Release);
        Ok(true)
    }
}

struct ScheduleProbe;
#[mod_api::horizon_part]
impl mod_api::BlockPart for ScheduleProbe {
    fn neighbor_changed(&self, level: &mut dyn mod_api::LevelTicksHost, event: &mut mod_api::NeighborChangedEvent) {
        use horizon_core_api::ticks::ScheduledTicks;
        level.schedule_tick([event.pos.x, event.pos.y, event.pos.z], event.state.block(), 2);
    }
}

pub fn register(registrar: &mut dyn Registrar) {
    use horizon_core_api::rules::{BooleanValue, Category, GameRules};
    registrar.game_rule_category("game_test").expect("game test category");
    GameRules::register(registrar, "game_test_enabled", Category("hca_consumer:game_test"), BooleanValue::create(true))
        .expect("game test rule");
    let key = registrar.block_key("hca_consumer:tick_probe");
    registrar.block_part(key, ScheduleProbe);
    registrar.block_part(key, horizon_core_api::ticks::Block(|_, _| {
        TICKED.store(true, Ordering::Release);
        mod_api::Flow::Continue
    }));
}

pub fn join(host: &mut dyn ServerHost, player: u128) -> Result<(), AttachmentError> {
    let mut entry = host.get_data_storage().compute_if_absent(
        Factory(|| Visits(0), load), "hca_consumer:game_test_visits")?;
    entry.value.0 = entry.value.0.saturating_add(1);
    entry.set_dirty()?;
    PENDING.store(entry.value.0, Ordering::Release);
    *PLAYER.lock().unwrap() = Some(player);
    Ok(())
}
pub fn tick(host: &mut dyn ServerHost) {
    if let Some(uuid) = PLAYER.lock().unwrap().take() {
        if let Some(player) = host.player(uuid) {
            let id = mod_api::Identifier::parse("hca_consumer:game_test_trigger").expect("trigger id");
            let trigger = horizon_core_api::progress::CriteriaTriggers::register(id);
            if let Err(error) = trigger.trigger(host, player, Arc::new(Always)) {
                let _ = host.messages().broadcast(Text::literal(format!("hca_consumer: gameplay trigger error={error:?}")));
            }
        }
    }
    if CRITERION.swap(false, Ordering::AcqRel) {
        let _ = host.messages().broadcast(Text::literal("hca_consumer: gameplay trigger predicate"));
    }
    if TICKED.swap(false, Ordering::AcqRel) {
        let _ = host.messages().broadcast(Text::literal("hca_consumer: gameplay scheduled_tick"));
    }
    let count = PENDING.swap(0, Ordering::AcqRel);
    if count > 0 {
        let _ = host.messages().broadcast(Text::literal(format!("hca_consumer: saveddata visits={count}")));
    }
}
