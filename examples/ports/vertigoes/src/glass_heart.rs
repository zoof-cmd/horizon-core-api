//! Adaptation of GlassHeartBlock and GlassHeartBlockEntity from Vertigoes.
use horizon_core_api::block_entity::{BlockEntity, BlockEntityType};
use horizon_core_api::world::{AABB, Level, LivingEntity, MobEffectInstance};
use mod_api::{BlockPart, Compound, InteractionResult, Registrar, ServerHost, Tag, UseItemOnEvent};

const EFFECT: &str = "vertigoes.effect";

pub fn register(registrar: &mut dyn Registrar) {
    BlockEntityType::Builder::of(|_| Some(Compound::new()), &["glass_heart"])
        .ticker(GlassHeartBlockEntity::server_tick)
        .build(registrar, "glass_heart")
        .expect("register glass heart block entity");
    let key = registrar.block_key("vertigoes:glass_heart");
    registrar.block_part(key, GlassHeartBlock);
}

struct GlassHeartBlock;

#[mod_api::horizon_part]
impl BlockPart for GlassHeartBlock {
    fn use_item_on(&self, host: &mut dyn ServerHost, event: &mut UseItemOnEvent<'_>) -> Option<InteractionResult> {
        let player = host.player(event.click.player)?;
        let level = player.level(host)?;
        let stack = host.living(player.entity())?.hand_item(host, event.click.hand)?;
        let potion_id = mod_api::Identifier::parse("minecraft:lingering_potion").ok()?;
        if stack.item() != host.item_key(&potion_id)? { return None; }
        let contents = stack.components()?.as_nbt();
        let Tag::Compound(potion) = contents.get(&"minecraft:potion_contents".into())? else { return None };
        // TODO(Fork): resolve the base potion's registry effects before custom_effects,
        // as PotionContents.getAllEffects does; the SDK exposes only the component patch.
        if potion.contains_key(&"potion".into()) { return None; }
        let Tag::List(effects) = potion.get(&"custom_effects".into())? else { return None };
        let Tag::Compound(effect) = effects.first()? else { return None };
        let Tag::Int(duration) = effect.get(&"duration".into())? else { return None };
        if *duration <= 0 { return None; }
        let entity = host.block_entity(level, event.click.pos)?;
        let mut payload = Compound::new();
        payload.insert(EFFECT.into(), Tag::Compound(effect.clone()));
        match entity.merge_data(host, payload) {
            Ok(_) => Some(InteractionResult::Success),
            Err(_) => None,
        }
    }
}

struct GlassHeartBlockEntity;

impl GlassHeartBlockEntity {
    fn server_tick(host: &mut dyn ServerHost, entity: &mut BlockEntity<'_>) {
        let Some(level) = host.level(host.dimension()) else { return };
        let pos = entity.pos;
        let (time, entities) = {
            let level_view = Level::server(host, level);
            let Some(time) = level_view.get_game_time() else { return };
            if time % 40 != 0 { return; }
            // TODO(Library): connect the original ModConfigSpec glassHeartRadius;
            // use its upstream default until configuration is ported.
            let min = pos.map(|v| f64::from(v) - 4.0);
            let max = pos.map(|v| f64::from(v) + 5.0);
            (time, level_view.get_entities(AABB::new(min, max), |_| true))
        };
        let _ = time;
        let Some(entities) = entities else { return };
        let Some(players) = level.online_players(host) else { return };
        let stored = match entity.load_additional().get(&EFFECT.into()) {
            Some(Tag::Compound(effect)) => Some(effect),
            _ => None,
        };
        let id = match stored.and_then(|e| e.get(&"id".into())) {
            Some(Tag::String(id)) => id.to_string_lossy().to_string(),
            _ => "minecraft:regeneration".to_owned(),
        };
        let amplifier = match stored.and_then(|e| e.get(&"amplifier".into())) {
            Some(Tag::Int(n)) => *n,
            Some(Tag::Byte(n)) => i32::from(*n),
            _ if stored.is_some() => 0,
            _ => 1,
        };
        let Some(key) = host.effect_key(&id) else { return };
        // TODO(Fork): expose current tick rate; upstream uses 10 * tickrate.
        let effect = MobEffectInstance::new(key, 200, amplifier, true, true, true);
        for player in players {
            if entities.contains(&player.entity()) {
                if let Some(living) = host.living(player.entity()) {
                    LivingEntity::new(host, living).add_effect(&effect);
                }
            }
        }
    }
}
