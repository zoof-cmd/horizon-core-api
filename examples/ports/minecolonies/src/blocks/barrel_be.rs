//! Compost barrel state transitions from `TileEntityBarrel`.
use mod_api::{Compound, HostBlockStates, HostTransaction, RandomSource, Tag};
use mod_api::serde_json;
use std::collections::HashMap;

const MAX_ITEMS: i32 = 64;
const TIMER_END: i32 = 24000 / 20;

/// Java CompatibilityManager::discoverCompostRecipes: weaker overlapping
/// recipes win. Inputs are already expanded from each recipe's ingredient.
fn discover_compost_recipes<'a>(
    recipes: impl IntoIterator<Item = (i32, Vec<&'a str>)>,
) -> HashMap<&'a str, i32> {
    let mut items = HashMap::new();
    for (strength, input) in recipes {
        for item in input {
            items.entry(item)
                .and_modify(|value: &mut i32| *value = (*value).min(strength))
                .or_insert(strength);
        }
    }
    items
}

fn food_ingredient_matches(host: &dyn mod_api::Host, id: &str, ingredient: &serde_json::Value) -> bool {
    let Some(key) = mod_api::Identifier::parse(id).ok().and_then(|id| host.item_key(&id)) else { return false };
    if host.recipe_ingredient("\"#minecolonies:excluded_food\"").ok().flatten()
        .is_some_and(|excluded| excluded.items.contains(id)) {
        return false;
    }
    let Some(Tag::Compound(food)) = host.item_default_component(key, "minecraft:food") else { return false };
    let Some(Tag::Int(nutrition)) = food.get(&"nutrition".into()) else { return false };
    let saturation = match food.get(&"saturation".into()) {
        Some(Tag::Float(value)) => f32::from_bits(*value),
        Some(Tag::Double(value)) => f64::from_bits(*value) as f32,
        Some(Tag::Int(value)) => *value as f32,
        _ => return false,
    };
    if *nutrition <= 0 { return false }
    let saturation = saturation / (2.0 * *nutrition as f32);
    if saturation <= 0.0 { return false }
    food_bounds(*nutrition, saturation, ingredient)
}

fn food_bounds(nutrition: i32, saturation: f32, ingredient: &serde_json::Value) -> bool {
    let lower = |name: &str, value: f64| ingredient.get(name).and_then(|v| v.as_f64()).is_none_or(|bound| value >= bound);
    let upper = |name: &str, value: f64| ingredient.get(name).and_then(|v| v.as_f64()).is_none_or(|bound| value < bound);
    let min_saturation = ingredient.get("min-saturation").and_then(|v| v.as_f64()).is_none_or(|v| saturation >= v as f32);
    let max_saturation = ingredient.get("max-saturation").and_then(|v| v.as_f64()).is_none_or(|v| saturation < v as f32);
    lower("min-healing", f64::from(nutrition))
        && upper("max-healing", f64::from(nutrition))
        && min_saturation
        && max_saturation
}

/// Find the weakest loaded compost recipe whose expanded ingredient contains
/// this item. Recipe JSON comes from the currently active server data packs.
fn compost_strength(host: &dyn mod_api::Host, item: &str) -> Option<i32> {
    let recipes = host.recipes_of_type("minecolonies:composting");
    let mut candidates = Vec::new();
    for recipe in recipes.iter() {
        let strength = recipe.json.get("strength").and_then(|v| v.as_i64()).unwrap_or(1);
        let Ok(strength) = i32::try_from(strength) else { continue };
        let Some(input) = recipe.json.get("input") else { continue };
        let inputs: Vec<_> = match input.as_array() {
            Some(values) => values.iter().collect(),
            None => vec![input],
        };
        for input in inputs {
            let ingredient = if let Some(tag) = input.get("tag").and_then(|v| v.as_str()) {
                serde_json::Value::String(format!("#{tag}"))
            } else if let Some(id) = input.get("item").and_then(|v| v.as_str()) {
                serde_json::Value::String(id.into())
            } else if input.get("type").and_then(|v| v.as_str()) == Some("minecolonies:food") {
                if food_ingredient_matches(host, item, input) {
                    candidates.push((strength, vec![item]));
                }
                // TODO(Library): host/items.rs::item_default_component cannot
                // query stack-dependent FoodProperties.getFoodProperties(stack, null).
                continue;
            } else if input.get("type").is_some() {
                // TODO(Library): host/recipes.rs::recipe_ingredient cannot enumerate
                // MineColonies' crop/stem-block ingredient.
                continue;
            } else {
                input.clone()
            };
            if host.recipe_ingredient(&ingredient.to_string()).ok().flatten()
                .is_some_and(|ingredient| ingredient.items.contains(item))
            {
                candidates.push((strength, vec![item]));
            }
        }
    }
    discover_compost_recipes(candidates).get(item).copied()
}

pub(super) fn register_recipes(registrar: &mut dyn mod_api::Registrar) {
    registrar.register_recipe_type("minecolonies:composting");
    registrar.register_raw_recipe_serializer("minecolonies:composting", "minecolonies:composting");
}

pub(crate) struct BarrelRuntime(pub(crate) mod_api::ParticleKey);

#[mod_api::horizon_part]
impl mod_api::BlockPart for BarrelRuntime {}

#[mod_api::horizon_part]
impl mod_api::BlockEntityPart for BarrelRuntime {
    fn block_entity_ticks(&self, _: &dyn mod_api::Host, event: &mut mod_api::BlockEntityTicksEvent<'_>) {
        if event.block == "minecolonies:barrel_block" {
            event.ticks = true;
        }
    }

    fn block_entity_tick(&self, host: &mut dyn mod_api::ServerHost, event: &mut mod_api::BlockEntityTickEvent<'_>) {
        *event.reply = mod_api::BlockEntityTickReply::Unchanged;
        let Some(level) = host.level(host.dimension()) else { return };
        let Some(time) = level.game_time(host) else { return };
        let Some(divisor) = level.with_random(host, |random| random.next_int_bound(40).ok().map(|n| n + 1)).flatten() else { return };
        if time % i64::from(divisor) != 0 { return; }
        let mut state = BarrelState::load(&event.entity.nbt);
        if state.items == MAX_ITEMS {
            state.tick();
            state.save(&mut event.entity.nbt);
            *event.reply = mod_api::BlockEntityTickReply::Changed;
            if state.done {
                update_variant(host, level, event.pos, &state);
            }
        }
        if state.done {
            let [x, y, z] = event.pos.map(f64::from);
            let _ = level.send_particles(host, &mod_api::ParticleOptions::simple(self.0), None,
                [x + 0.5, y + 1.5, z + 0.5], [0.2, 0.0, 0.2], 0.0, 1);
        }
    }
}

fn update_variant(host: &mut dyn mod_api::ServerHost, level: mod_api::LevelRef, pos: [i32; 3], barrel: &BarrelState) {
    let Some(state) = level.block_state(host, pos) else { return };
    if !host.block_state_string(state).is_some_and(|s| s.split('[').next() == Some("minecolonies:barrel_block")) {
        return;
    }
    let Ok(next) = state.with(&host.block_states(), "variant", barrel.variant()) else { return };
    let _ = level.set_block(host, pos, next, mod_api::BlockUpdateFlags::NEIGHBORS | mod_api::BlockUpdateFlags::CLIENTS);
}

/// The composter worker's `addItem`: updates the barrel and the passed stack.
pub(crate) fn add_item(
    host: &mut dyn mod_api::ServerHost,
    level: mod_api::LevelRef,
    pos: [i32; 3],
    stack: &mut Option<mod_api::ItemStack>,
) -> bool {
    let Some(item) = stack.as_ref() else { return false };
    let id = item.item().id(host);
    let Some(strength) = compost_strength(host, &id).filter(|v| *v > 0) else { return false };
    let Some(entity) = host.block_entity(level, pos) else { return false };
    let Some(data) = entity.data(host) else { return false };
    let mut state = BarrelState::load(&data);
    if state.items >= MAX_ITEMS { return false }
    let consumed = state.add(item.count() as i32, strength) as u32;
    let mut changed = Compound::new();
    state.save(&mut changed);
    if !matches!(entity.merge_data(host, changed), Ok(true)) { return false }
    if consumed > 0 {
        *stack = stack.take().and_then(|item| item.shrink(consumed));
    }
    update_variant(host, level, pos, &state);
    true
}

/// The composter worker's `retrieveCompost`; the worker owns the returned stack.
pub(crate) fn retrieve_compost(
    host: &mut dyn mod_api::ServerHost,
    level: mod_api::LevelRef,
    pos: [i32; 3],
    multiplier: f64,
) -> Option<mod_api::ItemStack> {
    let entity = host.block_entity(level, pos)?;
    let mut state = BarrelState::load(&entity.data(host)?);
    let count = state.retrieve(multiplier)?;
    let mut changed = Compound::new();
    state.save(&mut changed);
    if !matches!(entity.merge_data(host, changed), Ok(true)) { return None }
    update_variant(host, level, pos, &state);
    let key = host.item_key(&mod_api::Identifier::parse("minecolonies:compost").ok()?)?;
    mod_api::ItemStack::new(key, u32::try_from(count).ok()?)
}

pub(super) fn interact(host: &mut dyn mod_api::ServerHost, click: &mod_api::BlockClick<'_>) -> mod_api::InteractionResult {
    use mod_api::InteractionResult;
    let Some(player) = host.player(click.player) else { return InteractionResult::Success };
    let Some(level) = player.entity().level(host) else { return InteractionResult::Success };
    let Some(entity) = host.block_entity(level, click.pos) else { return InteractionResult::Success };
    let Some(data) = entity.data(host) else { return InteractionResult::Success };
    let mut state = BarrelState::load(&data);
    let mut drop = None;
    let mut consumed_stack = None;
    if state.done {
        let Some(item) = mod_api::Identifier::parse("minecolonies:compost").ok().and_then(|id| host.item_key(&id)) else { return InteractionResult::Success };
        let Some(stack) = mod_api::ItemStack::new(item, 6) else { return InteractionResult::Success };
        let [x, y, z] = click.pos.map(f64::from);
        let [dx, dy, dz] = click.hit.face.map(f64::from);
        drop = Some((stack, [x + 0.5, y + 1.75, z + 0.5], [dx / 5.0, dy / 5.0 + 0.2, dz / 5.0]));
        state.done = false;
    } else if let Some(slot) = player.selected_slot(host) {
        let Some((_, stack)) = player.inventory_slots(host).and_then(|slots| slots.into_iter().find(|(index, _)| *index == slot as u32)) else {
            update_variant(host, level, click.pos, &state);
            return InteractionResult::Success;
        };
        let id = stack.item().id(host);
        let Some(strength) = compost_strength(host, &id).filter(|s| *s > 0) else {
            update_variant(host, level, click.pos, &state);
            return InteractionResult::Success;
        };
        if state.items == MAX_ITEMS {
            let _ = player.tell(host, mod_api::Text::translate("entity.barrel.working", vec![]));
            update_variant(host, level, click.pos, &state);
            return InteractionResult::Success;
        }
        let consumed = state.add(stack.count() as i32, strength) as u32;
        if consumed > 0 {
            consumed_stack = Some((slot as u32, stack.shrink(consumed)));
        }
    }
    let mut changed = Compound::new();
    state.save(&mut changed);
    let dropping = drop.is_some();
    let result = host.transaction(|host, _| -> Result<(), ()> {
        if let Some((slot, stack)) = consumed_stack {
            player.set_inventory_slot(host, slot, stack).map_err(|_| ())?;
        }
        if !matches!(entity.merge_data(host, changed), Ok(true)) { return Err(()) }
        if let Some((stack, [x, y, z], motion)) = drop {
            if !matches!(level.spawn_item_with_motion(host, x, y, z, stack, motion, 0), Ok(Some(_))) {
                return Err(());
            }
        }
        Ok(())
    });
    if result.is_ok() {
        if dropping {
            let [x, y, z] = click.pos.map(f64::from);
            let _ = level.play_sound(host, "minecraft:entity.item_frame.remove_item", [x + 0.5, y + 0.5, z + 0.5], mod_api::SoundSource::Blocks, 1.0, 1.0);
        }
        update_variant(host, level, click.pos, &state);
    }
    InteractionResult::Success
}

#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct BarrelState {
    items: i32,
    timer: i32,
    done: bool,
}

impl BarrelState {
    fn variant(&self) -> &'static str {
        if self.done {
            return "done";
        }
        if self.items == MAX_ITEMS {
            return "working";
        }
        let metadata = ((f64::from(self.items) / 12.8) + 0.5).floor() as i32;
        match metadata {
            0 if self.items > 0 => "20perc",
            1 => "20perc",
            2 => "40perc",
            3 => "60perc",
            4 => "80perc",
            5 => "100perc",
            6 => "working",
            7 => "done",
            _ => "0perc",
        }
    }

    pub(crate) fn load(data: &Compound) -> Self {
        let integer = |key: &str| match data.get(&key.into()) {
            Some(Tag::Int(value)) => *value,
            _ => 0,
        };
        Self {
            items: integer("items"),
            timer: integer("timer"),
            done: matches!(data.get(&"done".into()), Some(Tag::Byte(value)) if *value != 0),
        }
    }

    pub(crate) fn get_items(&self) -> i32 { self.items }

    pub(crate) fn is_done(&self) -> bool { self.done }

    pub(crate) fn check_if_working(&self) -> bool { self.items == MAX_ITEMS }

    fn save(&self, data: &mut Compound) {
        data.insert("items".into(), Tag::Int(self.items));
        data.insert("timer".into(), Tag::Int(self.timer));
        data.insert("done".into(), Tag::Byte(i8::from(self.done)));
    }

    // Java divides after adding the strength, intentionally rounding the consumed
    // stack count down even when the remaining capacity is not a multiple.
    fn add(&mut self, count: i32, strength: i32) -> i32 {
        let added = MAX_ITEMS.wrapping_sub(self.items).min(count.wrapping_mul(strength));
        self.items = self.items.wrapping_add(added);
        added / strength
    }

    fn tick(&mut self) {
        if self.items == MAX_ITEMS {
            self.timer = self.timer.wrapping_add(1);
            if self.timer >= TIMER_END {
                self.timer = 0;
                self.items = 0;
                self.done = true;
            }
        }
    }

    fn retrieve(&mut self, multiplier: f64) -> Option<i32> {
        if !self.done {
            return None;
        }
        self.done = false;
        Some((6.0 * multiplier) as i32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn java_consumption_rounds_down_after_filling() {
        let mut barrel = BarrelState { items: 63, ..Default::default() };
        assert_eq!(barrel.add(1, 4), 0);
        assert_eq!(barrel.items, 64);
    }

    #[test]
    fn full_barrel_finishes_after_1200_accepted_ticks() {
        let mut barrel = BarrelState { items: 64, timer: 1199, done: false };
        barrel.tick();
        assert_eq!(barrel, BarrelState { items: 0, timer: 0, done: true });
        let mut data = Compound::new();
        barrel.save(&mut data);
        assert_eq!(BarrelState::load(&data), barrel);
    }

    #[test]
    fn overlapping_recipes_use_the_weakest_strength() {
        let recipes = discover_compost_recipes([(8, vec!["apple", "carrot"]), (2, vec!["apple"])]);
        assert_eq!(recipes.get("apple"), Some(&2));
        assert_eq!(recipes.get("carrot"), Some(&8));
        assert_eq!(recipes.get("stone"), None);
    }

    #[test]
    fn fullness_matches_java_state_selection() {
        let mut state = BarrelState::default();
        assert_eq!(state.variant(), "0perc");
        state.items = 1;
        assert_eq!(state.variant(), "20perc");
        state.items = 32;
        assert_eq!(state.variant(), "60perc");
        state.items = 64;
        assert_eq!(state.variant(), "working");
        state.done = true;
        assert_eq!(state.variant(), "done");
    }

    #[test]
    fn retrieving_compost_clears_done_and_scales_the_yield() {
        let mut state = BarrelState { done: true, ..Default::default() };
        assert_eq!(state.retrieve(1.5), Some(9));
        assert_eq!(state.retrieve(1.5), None);
    }

    #[test]
    fn food_recipe_bounds_are_lower_inclusive_upper_exclusive() {
        let ingredient = serde_json::json!({"min-saturation": 0.5, "max-saturation": 1.0});
        assert!(!food_bounds(4, 0.49, &ingredient));
        assert!(food_bounds(4, 0.5, &ingredient));
        assert!(!food_bounds(4, 1.0, &ingredient));
    }
}
