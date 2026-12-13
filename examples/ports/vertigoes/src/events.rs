//! VertigoesEventHandler adapters; unavailable event fields are documented in the trial.
use horizon_core_api::components::DataComponentType;
use horizon_core_api::forge::{event::entity::living::LivingDeathEvent, NeoForge};
use mod_api::{Compound, ItemStack, ServerHost, Tag};
use std::sync::{Once, OnceLock};

static FORCE: OnceLock<mod_api::ItemKey> = OnceLock::new();

static CUSTOM_DATA: DataComponentType<Compound> = DataComponentType::new(
    "minecraft:custom_data",
    |tag| match tag { Tag::Compound(value) => Some(value.clone()), _ => None },
    Tag::Compound,
);

fn key(host: &dyn mod_api::Host, id: &str) -> Option<mod_api::ItemKey> {
    host.item_key(&mod_api::Identifier::parse(id).ok()?)
}

fn progress(host: &mut dyn ServerHost, player: mod_api::PlayerRef, tag: &str, target: &str, required: i32) {
    let (Some(primal), Some(result), Some(slots)) = (
        key(host, "vertigoes:primal_pearl"), key(host, target), player.inventory_slots(host)
    ) else { return };
    for (slot, mut stack) in slots {
        if slot > 40 || stack.item() != primal { continue; }
        let mut data = stack.get(&CUSTOM_DATA).unwrap_or_default();
        let previous = match data.get(&tag.into()) { Some(Tag::Int(n)) => Some(*n), _ => None };
        // Upstream initializes a missing counter to 1 without checking the threshold.
        let next = previous.unwrap_or(0).saturating_add(1);
        if previous.is_some() && next >= required {
            let _ = player.set_inventory_slot(host, slot, Some(ItemStack::of(result)));
        } else {
            data.insert(tag.into(), Tag::Int(next));
            if stack.set(&CUSTOM_DATA, data).is_ok() {
                let _ = player.set_inventory_slot(host, slot, Some(stack));
            }
        }
    }
}

fn disable_animal(host: &mut dyn ServerHost, player: mod_api::PlayerRef) {
    if !crate::config::get().animal_can_disable.get() { return; }
    let (Some(animal), Some(primal), Some(slots)) = (
        key(host, "vertigoes:animal_pearl"), key(host, "vertigoes:primal_pearl"),
        player.inventory_slots(host)
    ) else { return };
    for (slot, stack) in slots {
        if slot <= 40 && stack.item() == animal {
            let _ = player.set_inventory_slot(host, slot, Some(ItemStack::of(primal)));
        }
    }
}

fn plant_on_drowning(host: &mut dyn ServerHost, player: mod_api::PlayerRef) {
    let (Some(level), Some([x, y, z])) = (player.level(host), player.entity().position(host)) else { return };
    // Java casts coordinates to integers (towards zero).
    let Some(biome) = level.biome_at(host, [x as i32, y as i32, z as i32]) else { return };
    if level.biome_in_tag(host, &biome, "c:is_swamp") != Some(true) { return; }
    let (Some(primal), Some(plant), Some(slots)) = (
        key(host, "vertigoes:primal_pearl"), key(host, "vertigoes:plant_pearl"),
        player.inventory_slots(host)
    ) else { return };
    for (slot, stack) in slots {
        if slot <= 40 && stack.item() == primal {
            let _ = player.set_inventory_slot(host, slot, Some(ItemStack::of(plant)));
        }
    }
}

pub fn register(registrar: &mut dyn mod_api::Registrar) {
    let _ = FORCE.set(registrar.item_key("vertigoes:unstoppable_force"));
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        NeoForge::EVENT_BUS.add_listener::<LivingDeathEvent>(|event| {
            if event.kind == "minecraft:player" && event.source.damage_type == "minecraft:drown" {
                if let Some(victim) = event.host.entity(event.entity) {
                    if let Some(player) = event.host.players().server_players().into_iter()
                        .find(|player| player.entity() == victim)
                    {
                        plant_on_drowning(event.host, player);
                    }
                }
            }
            let Ok(causing) = u32::try_from(event.source.causing) else { return };
            let Some(attacker) = event.host.entity(causing) else { return };
            let Some(player) = event.host.players().server_players().into_iter()
                .find(|player| player.entity() == attacker) else { return };
            match event.kind {
                "minecraft:villager" => {
                    disable_animal(event.host, player);
                    progress(event.host, player, "vertigoes.deathprogress", "vertigoes:death_pearl",
                        crate::config::get().death_req.get());
                }
                "minecraft:drowned" => progress(event.host, player, "vertigoes.aquaticprogress",
                    "vertigoes:aquatic_pearl", crate::config::get().aquatic_req.get()),
                _ => {}
            }
        });
    });
}

pub fn knockback(event: &mut mod_api::LivingKnockbackEvent<'_>) -> mod_api::Flow {
    if event.source.causing != 0
        && event.attacker == event.source.causing
        && event.attacker_main.is_some_and(|stack| Some(&stack.item()) == FORCE.get())
        && event.strength < 2.0
    {
        event.strength = 2.0;
    }
    mod_api::Flow::Continue
}

pub fn breeding(host: &mut dyn ServerHost, event: &mut mod_api::BabyEntitySpawnEvent<'_>) -> mod_api::Flow {
    if let Some(player) = event.player.and_then(|id| host.player(id)) {
        progress(host, player, "vertigoes.animalprogress", "vertigoes:animal_pearl",
            crate::config::get().animal_req.get());
    }
    mod_api::Flow::Continue
}
