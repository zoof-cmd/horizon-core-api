//! Item behavior and item declaration helpers over the SDK.
/// SDK's native item-scoped trait, for ports that need the full SDK surface.
pub use mod_api::ItemPart;
pub use crate::pure::item_properties::{Properties, Rarity, FoodBuilder, FoodComponent, FoodProperties, StatusEffectInstance};

impl FoodProperties {
    /// Append independent rolls to the consumable declaration. Reject incompatible NBT before
    /// touching the item, retaining custom animations, sounds, durations and previous effects.
    pub fn apply(&self, item: &mut mod_api::Item) -> Result<(), &'static str> {
        use mod_api::Tag;
        let key = "minecraft:consumable";
        let mut settings = match item.components.iter().rev().find(|(id, _)| id == key) {
            Some((_, Some(Tag::Compound(value)))) => value.clone(),
            Some((_, Some(_))) => return Err("expected consumable compound"),
            _ => mod_api::Compound::default(),
        };
        if !self.effects().is_empty() {
            let mut effects = match settings.get(&"on_consume_effects".into()) {
                Some(Tag::List(values)) => values.clone(),
                Some(_) => return Err("expected on_consume_effects list"),
                None => Vec::new(),
            };
            for (instance, probability) in self.effects() {
                let effect = Tag::compound([
                    ("id", Tag::String(instance.id.as_str().into())),
                    ("duration", Tag::Int(instance.duration)),
                    ("amplifier", Tag::Int(instance.amplifier.into())),
                ]);
                effects.push(Tag::compound([
                    ("type", Tag::String("minecraft:apply_effects".into())),
                    ("probability", Tag::Float(probability.to_bits())),
                    ("effects", Tag::List(vec![effect])),
                ]));
            }
            settings.insert("on_consume_effects".into(), Tag::List(effects));
        }
        self.properties().apply(item)?;
        set_component(item, key, Tag::Compound(settings));
        Ok(())
    }
}

/// Java-shaped item behavior. `None` delegates to the next Part or vanilla.
pub trait Item: Send + Sync + 'static {
    fn r#use(&self, _host: mod_api::HostSide<'_>, _event: &mut mod_api::UseItemEvent<'_>) -> Option<mod_api::InteractionResult> { None }
    fn use_on(&self, _host: mod_api::HostSide<'_>, _event: &mut mod_api::UseOnEvent<'_>) -> Option<mod_api::InteractionResult> { None }
    fn inventory_tick(&self, _host: &mut dyn mod_api::ServerHost, _event: &mut mod_api::InventoryTickEvent<'_>) {}
    fn hurt_enemy(&self, _host: &mut dyn mod_api::ServerHost, _event: &mut mod_api::HurtEnemyEvent<'_>) {}
    fn get_use_duration(&self, _host: &dyn mod_api::Host, _event: &mut mod_api::UseDurationEvent<'_>) {}
    fn append_hover_text(&self, _host: &dyn mod_api::ClientHost, _event: &mut mod_api::TooltipEvent<'_>) {}
}

struct ItemAdapter<P>(P);
#[mod_api::horizon_part]
impl<P: Item> ItemPart for ItemAdapter<P> {
    fn use_item(&self, host: mod_api::HostSide<'_>, event: &mut mod_api::UseItemEvent<'_>) -> Option<mod_api::InteractionResult> {
        self.0.r#use(host, event)
    }
    fn use_on(&self, host: mod_api::HostSide<'_>, event: &mut mod_api::UseOnEvent<'_>) -> Option<mod_api::InteractionResult> {
        self.0.use_on(host, event)
    }
    fn inventory_tick(&self, host: &mut dyn mod_api::ServerHost, event: &mut mod_api::InventoryTickEvent<'_>) {
        self.0.inventory_tick(host, event);
    }
    fn hurt_enemy(&self, host: &mut dyn mod_api::ServerHost, event: &mut mod_api::HurtEnemyEvent<'_>) {
        self.0.hurt_enemy(host, event);
    }
    fn use_duration(&self, host: &dyn mod_api::Host, event: &mut mod_api::UseDurationEvent<'_>) {
        self.0.get_use_duration(host, event);
    }
    fn tooltip(&self, host: &dyn mod_api::ClientHost, event: &mut mod_api::TooltipEvent<'_>) {
        self.0.append_hover_text(host, event);
    }
}

/// Attach a Java-shaped item behavior in the consumer's registration hook.
pub fn register<P: Item>(registrar: &mut dyn mod_api::Registrar, id: &str, item: P) {
    register_part(registrar, id, ItemAdapter(item));
}

/// Attach an SDK ItemPart without the Java-shaped adapter.
pub fn register_part<P: ItemPart>(registrar: &mut dyn mod_api::Registrar, id: &str, item: P) {
    let key = registrar.item_key(id);
    registrar.item_part(key, item);
}

/// Replace one declaration component with an SDK NBT value.
/// This is a low-level route for tool/armor components, not a material codec.
pub fn set_component(item: &mut mod_api::Item, id: impl Into<String>, value: mod_api::Tag) {
    let id = id.into();
    item.components.retain(|(existing, _)| existing != &id);
    item.components.push((id, Some(value)));
}

/// A tool's explicit SDK component values. No Java tier rules are inferred.
pub struct ToolMaterial {
    pub durability: u32,
    pub tool: mod_api::Tag,
    pub attribute_modifiers: Option<mod_api::Tag>,
    pub repairable: Option<mod_api::Tag>,
}
pub type Tier = ToolMaterial;
impl ToolMaterial {
    pub fn apply(self, item: &mut mod_api::Item) -> Result<(), &'static str> {
        Properties::new().durability(self.durability).apply(item)?;
        set_component(item, "minecraft:tool", self.tool);
        if let Some(value) = self.attribute_modifiers { set_component(item, "minecraft:attribute_modifiers", value); }
        if let Some(value) = self.repairable { set_component(item, "minecraft:repairable", value); }
        Ok(())
    }
}

/// A single armor item's explicit SDK component values.
pub struct ArmorMaterial {
    pub durability: u32,
    pub equippable: mod_api::Tag,
    pub attribute_modifiers: Option<mod_api::Tag>,
    pub repairable: Option<mod_api::Tag>,
}
impl ArmorMaterial {
    pub fn apply(self, item: &mut mod_api::Item) -> Result<(), &'static str> {
        Properties::new().durability(self.durability).apply(item)?;
        set_component(item, "minecraft:equippable", self.equippable);
        if let Some(value) = self.attribute_modifiers { set_component(item, "minecraft:attribute_modifiers", value); }
        if let Some(value) = self.repairable { set_component(item, "minecraft:repairable", value); }
        Ok(())
    }
}

impl Properties {
    /// Apply to an SDK declaration; SDK admission validates the resulting values.
    pub fn apply(&self, item: &mut mod_api::Item) -> Result<(), &'static str> {
        self.validate()?;
        if let Some(size) = self.max_stack_size { item.max_stack_size = Some(size); }
        if let Some(rarity) = self.rarity {
            item.rarity = Some(match rarity {
                Rarity::Common => mod_api::Rarity::Common,
                Rarity::Uncommon => mod_api::Rarity::Uncommon,
                Rarity::Rare => mod_api::Rarity::Rare,
                Rarity::Epic => mod_api::Rarity::Epic,
            });
        }
        if let Some(damage) = self.durability {
            item.components.retain(|(id, _)| id != "minecraft:max_damage");
            item.components.push(("minecraft:max_damage".into(), Some(mod_api::Tag::Int(damage as i32))));
        }
        if self.fire_resistant {
            item.components.retain(|(id, _)| id != "minecraft:damage_resistant");
            item.components.push(("minecraft:damage_resistant".into(), Some(mod_api::Tag::compound([
                ("types", mod_api::Tag::String("#minecraft:is_fire".into())),
            ]))));
        }
        if let Some((nutrition, saturation, always_eat)) = self.food {
            item.components.retain(|(id, _)| id != "minecraft:food");
            item.components.push(("minecraft:food".into(), Some(mod_api::Tag::compound([
                ("nutrition", mod_api::Tag::Int(nutrition as i32)),
                ("saturation", mod_api::Tag::Float(saturation.to_bits())),
                ("can_always_eat", mod_api::Tag::Byte(i8::from(always_eat))),
            ]))));
        }
        Ok(())
    }
}
