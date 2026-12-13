use horizon_core_api::attachments::AttachmentError;
use horizon_core_api::saved::{Factory, LevelData, SavedData};
use mod_api::{Compound, Registrar, ServerHost, Tag, Text};
use std::sync::atomic::{AtomicI32, Ordering};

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

pub fn register(registrar: &mut dyn Registrar) {
    use horizon_core_api::rules::{BooleanValue, Category, GameRules};
    registrar.game_rule_category("game_test").expect("game test category");
    GameRules::register(registrar, "game_test_enabled", Category("hca_consumer:game_test"), BooleanValue::create(true))
        .expect("game test rule");
}

pub fn join(host: &mut dyn ServerHost) -> Result<(), AttachmentError> {
    let mut entry = host.get_data_storage().compute_if_absent(
        Factory(|| Visits(0), load), "hca_consumer:game_test_visits")?;
    entry.value.0 = entry.value.0.saturating_add(1);
    entry.set_dirty()?;
    PENDING.store(entry.value.0, Ordering::Release);
    Ok(())
}
pub fn tick(host: &mut dyn ServerHost) {
    let count = PENDING.swap(0, Ordering::AcqRel);
    if count > 0 {
        let _ = host.messages().broadcast(Text::literal(format!("hca_consumer: saveddata visits={count}")));
    }
}
