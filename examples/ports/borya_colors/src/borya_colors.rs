//! BoryaColors — dye interaction and color state for marked Borya cats.
// TODO(Fork): EntityInteractEvent exposes the target and held stack, but not
// the interacting player. Ownership checks and name-tag consumption cannot be
// implemented safely until the event identifies the actor; guessing a nearby
// player can let another player rename or dye somebody else's companion.
use horizon_core_api::attachments::{
    self, AttachmentCodec, AttachmentError, AttachmentType, Audience, Holder,
};
use horizon_core_api::fabric::{UseEntityCallback, UseEntityCallbackEvent};
use mod_api::{
    AttachmentHolder, Compound, EntityRef, Host, Item, ItemStack, Registrar, ServerHost, Tag, Text,
};

use crate::companions::{Companion, CompanionManager, Names};

/// Attachment key for color state on the Borya attachment (mcfriend:borya).
/// Stored as extra keys inside the same compound to avoid a second attachment.
const COLOR_KEY: &str = "borya_colors:color";
const COLOR_START_KEY: &str = "borya_colors:color_start";
const PREVIEW_COLOR_KEY: &str = "borya_colors:preview_color";

const REVEAL_TICK: i32 = 24;
const DURATION: i32 = 52;

pub fn register(registrar: &mut dyn Registrar) {
    // The mcfriend port registers the BORYA attachment on minecraft:cat.
    // We hook the entity interaction callback for dye/name tag handling.
    UseEntityCallback::register(on_use_entity);
    eprintln!("borya_colors: registered UseEntityCallback");
}

fn on_use_entity(
    host: &mut dyn ServerHost,
    event: &mut UseEntityCallbackEvent<'_>,
) -> mod_api::Flow {
    let player = event.player;
    let entity = event.entity;
    let hand = event.hand;
    let world = host
        .level(entity.level(host).unwrap_or_default())
        .ok()
        .flatten();
    let is_server = !world.as_ref().map(|l| l.is_client(host)).unwrap_or(true);

    // First check if the entity is a Companion (has mcfriend:borya attachment with owner)
    if let Ok(Some(buddy)) = host.entity(entity) {
        if let Ok(Some(compound)) = get_borya_compound(host, buddy.id()) {
            if let Some(owner_uuid) = compound.get("owner").and_then(Tag::as_long_array) {
                if owner_uuid.len() == 2 {
                    let owner = ((owner_uuid[0] as u128) << 64)
                        | (owner_uuid[1] as u128 & 0xFFFF_FFFF_FFFF_FFFF);
                    let player_uuid = player.uuid(host).unwrap_or_default();
                    if owner != player_uuid {
                        if is_server {
                            let entity_name = entity.custom_name(host).unwrap_or_default();
                            player.send_message(
                                host,
                                Text::translate(
                                    "borya_colors.interaction.other_owner",
                                    [entity_name],
                                ),
                                true,
                            );
                        }
                        return mod_api::Flow::Fail;
                    }

                    // Check if player has a pending naming
                    if is_server && CompanionManager::pending(host, player_uuid) {
                        return mod_api::Flow::Fail;
                    }

                    // Handle name tag rename
                    let stack = player.held_item(host, hand);
                    if stack.is_item(host, Item::by_id("minecraft:name_tag").unwrap_or_default()) {
                        if let Some(name_tag) = stack.data_component(host, "minecraft:custom_name")
                        {
                            if let Tag::String(name) = name_tag {
                                if is_server {
                                    if CompanionManager::rename(host, player_uuid, &name) {
                                        if !player.is_creative(host) {
                                            stack.set_count(
                                                host,
                                                stack.count(host).saturating_sub(1),
                                            );
                                        }
                                    }
                                }
                                return mod_api::Flow::Pass;
                            }
                        }
                    }
                }
            }
        }
    }

    // Check for dye interaction on a ColorState entity (marked cat)
    if !entity.is_alive(host) {
        return mod_api::Flow::Continue;
    }

    let stack = player.held_item(host, hand);
    let Some(dye_item) = stack.item(host) else {
        return mod_api::Flow::Continue;
    };

    // Check if the item is a dye
    if !dye_item.has_tag(host, "minecraft:dyes") {
        return mod_api::Flow::Continue;
    }

    if player.is_sneaking(host) || !entity.is_alive(host) {
        return mod_api::Flow::Fail;
    }

    if !is_server {
        return mod_api::Flow::Pass;
    }

    // Get the dye color
    let dye_color = match dye_item.dye_color(host) {
        Some(c) => c as i32,
        None => return mod_api::Flow::Continue,
    };

    // Begin color animation on the entity's attachment
    if begin_color(host, entity, dye_color) {
        if !player.is_creative(host) {
            stack.set_count(host, stack.count(host).saturating_sub(1));
        }
        // Play sound
        if let Some(level) = world {
            level.play_sound(
                host,
                None,
                entity.position(host),
                "minecraft:entity.cat.purr",
                mod_api::SoundCategory::Neutral,
                0.9,
                1.15,
            );
        }
        mod_api::Flow::Pass
    } else {
        mod_api::Flow::Fail
    }
}

fn get_borya_compound(
    host: &dyn Host,
    entity: EntityRef,
) -> Result<Option<Compound>, AttachmentError> {
    // Query the mcfriend:borya attachment
    static BORYA_ATTACHMENT: std::sync::OnceLock<AttachmentType<Compound>> =
        std::sync::OnceLock::new();
    let attachment = BORYA_ATTACHMENT.get_or_init(|| {
        attachments::saved(
            "mcfriend",
            "borya",
            || Compound::new(),
            AttachmentCodec {
                encode: |v| Ok(v.clone()),
                decode: |v| Ok(v.clone()),
            },
            false,
            Audience::TrackingClients,
        )
    });

    attachment.get_existing(host.attachments(), Holder::Entity(entity.id()))
}

fn begin_color(host: &mut dyn ServerHost, entity: EntityRef, color: i32) -> bool {
    let Ok(Some(mut compound)) = get_borya_compound(host, entity) else {
        return false;
    };

    let game_time = host
        .level(entity.level(host).unwrap_or_default())
        .and_then(|l| l.game_time(host))
        .unwrap_or(0);

    compound.insert(COLOR_KEY.into(), Tag::Int(color));
    compound.insert(COLOR_START_KEY.into(), Tag::Long(game_time));
    compound.insert(PREVIEW_COLOR_KEY.into(), Tag::Int(-1));

    // Trigger DyeRemarks speech
    if let Ok(Some(buddy)) = host.entity(entity) {
        if let Ok(Some(comp)) = get_borya_compound(host, buddy.id()) {
            if let Some(owner_uuid) = comp.get("owner").and_then(Tag::as_long_array) {
                if owner_uuid.len() == 2 {
                    let owner = ((owner_uuid[0] as u128) << 64)
                        | (owner_uuid[1] as u128 & 0xFFFF_FFFF_FFFF_FFFF);
                    if let Some(player) = host.player(owner) {
                        let previous = comp.get(COLOR_KEY).and_then(Tag::as_int).unwrap_or(-1);
                        let remark_index = DyeRemarks::speak(host, &player, color, previous);
                        // Store the remark index to avoid repetition
                        compound.insert("borya_colors:last_remark".into(), Tag::Int(remark_index));
                    }
                }
            }
        }
    }

    attachment_set(host, entity, compound)
}

fn attachment_set(host: &mut dyn ServerHost, entity: EntityRef, compound: Compound) -> bool {
    static BORYA_ATTACHMENT: std::sync::OnceLock<AttachmentType<Compound>> =
        std::sync::OnceLock::new();
    let attachment = BORYA_ATTACHMENT.get_or_init(|| {
        attachments::saved(
            "mcfriend",
            "borya",
            || Compound::new(),
            AttachmentCodec {
                encode: |v| Ok(v.clone()),
                decode: |v| Ok(v.clone()),
            },
            false,
            Audience::TrackingClients,
        )
    });

    attachment
        .set(host, Holder::Entity(entity.id()), compound)
        .is_ok()
}

/// ColorState trait implementation — exposed as functions on the attachment compound.
pub mod color_state {
    use super::*;

    pub fn get_color(host: &dyn Host, entity: EntityRef) -> i32 {
        get_borya_compound(host, entity)
            .ok()
            .flatten()
            .and_then(|c| c.get(COLOR_KEY).and_then(Tag::as_int))
            .unwrap_or(-1)
    }

    pub fn get_start(host: &dyn Host, entity: EntityRef) -> i64 {
        get_borya_compound(host, entity)
            .ok()
            .flatten()
            .and_then(|c| c.get(COLOR_START_KEY).and_then(Tag::as_long))
            .unwrap_or(-1)
    }

    pub fn set_preview_color(host: &mut dyn ServerHost, entity: EntityRef, color: i32) -> bool {
        let Ok(Some(mut compound)) = get_borya_compound(host, entity) else {
            return false;
        };
        compound.insert(PREVIEW_COLOR_KEY.into(), Tag::Int(color));
        attachment_set(host, entity, compound)
    }
}

/// DyeRemarks — speech lines when Borya is dyed.
pub mod dye_remarks {
    use super::*;
    use crate::companions::{Action, Dialogue};

    const GENERAL: usize = 8;

    pub fn line(locale: &str, color: i32, index: usize) -> String {
        if index < GENERAL {
            Dialogue::entries(locale, "dye_general")
                .get(index)
                .cloned()
                .unwrap_or_default()
        } else {
            Dialogue::entries(locale, "dye_color")
                .get(color as usize)
                .cloned()
                .unwrap_or_default()
        }
    }

    pub fn speak(
        host: &mut dyn ServerHost,
        owner: &mod_api::Player,
        color: i32,
        previous: i32,
    ) -> usize {
        use rand::Rng;
        let mut rng = rand::rng();
        let choices = 10; // 8 general + 16 color-specific, but we pick from 0..10 for general+color

        let locale = Dialogue::locale(owner);
        let mut index;
        loop {
            index = rng.random_range(0..choices);
            if previous < 0
                || (index != previous as usize
                    && !(index >= GENERAL && previous as usize >= GENERAL))
            {
                break;
            }
        }

        let text = line(&locale, color, index);
        let phrase = crate::companions::dialogue::Phrase::new(
            vec![crate::companions::dialogue::Piece::new(
                text,
                Action::of(index as i32).face,
                "спокойно",
            )],
            Action::of(index as i32).face,
            "спокойно",
        );

        // TODO: Send phrase to client via bubble packet when BubbleHud is ported
        // For now, log it
        eprintln!(
            "Borya dye remark: {} (color={}, index={})",
            text,
            color,
            index
        );

        index
    }
}
