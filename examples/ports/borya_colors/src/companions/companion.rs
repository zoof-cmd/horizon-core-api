//! Companion trait — marks an entity as a Borya companion with owner, action, friends.
use horizon_core_api::attachments::{
    AttachmentCodec, AttachmentError, AttachmentType, Audience, Holder,
};
use horizon_core_api::fabric::AttachmentRegistry;
use mod_api::{AttachmentHolder, Compound, EntityRef, Host, ServerHost, Tag};
use std::collections::HashSet;
use std::sync::OnceLock;

type Uuid = u128;
// The companion data is stored inside the mcfriend:borya attachment compound
// under specific keys. We use the same attachment as mcfriend.

static BORYA_ATTACHMENT: OnceLock<AttachmentType<Compound>> = OnceLock::new();

fn borya_attachment() -> &'static AttachmentType<Compound> {
    BORYA_ATTACHMENT.get_or_init(|| {
        AttachmentRegistry::saved(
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
    })
}

/// Get the mutable companion data compound for an entity.
fn companion_data_mut(host: &mut dyn ServerHost, entity: EntityRef) -> Option<Compound> {
    let attachment = borya_attachment();
    attachment
        .get_existing(host.attachments(), Holder::Entity(entity.id()))
        .ok()
        .flatten()
}

/// Get the companion data compound for an entity (read-only).
fn companion_data(host: &dyn Host, entity: EntityRef) -> Option<Compound> {
    let attachment = borya_attachment();
    attachment
        .get_existing(host.attachments(), Holder::Entity(entity.id()))
        .ok()
        .flatten()
}

/// Set the companion data compound for an entity.
fn set_companion_data(host: &mut dyn ServerHost, entity: EntityRef, data: Compound) -> bool {
    let attachment = borya_attachment();
    attachment
        .set(host, Holder::Entity(entity.id()), data)
        .is_ok()
}

/// Keys used in the companion compound
const OWNER_KEY: &str = "owner";
const ACTION_KEY: &str = "buddy_action";
const ACTION_START_KEY: &str = "buddy_action_start";
const FRIENDS_KEY: &str = "buddy_friends";
const PLAYERS_KEY: &str = "buddy_players";

/// Trait-like functions for Companion behavior.
/// In Rust we use free functions with the entity reference.
pub trait CompanionExt {
    fn buddy_owner(&self, host: &dyn Host) -> Option<Uuid>;
    fn set_buddy_owner(&self, host: &mut dyn ServerHost, owner: Option<Uuid>) -> bool;
    fn buddy_action(&self, host: &dyn Host) -> i32;
    fn set_buddy_action(&self, host: &mut dyn ServerHost, action: i32) -> bool;
    fn buddy_action_start(&self, host: &dyn Host) -> i64;
    fn set_buddy_action_start(&self, host: &mut dyn ServerHost, start: i64) -> bool;
    fn buddy_friends(&self, host: &dyn Host) -> HashSet<Uuid>;
    fn add_buddy_friend(&self, host: &mut dyn ServerHost, friend: Uuid) -> bool;
    fn buddy_players(&self, host: &dyn Host) -> HashSet<Uuid>;
    fn add_buddy_player(&self, host: &mut dyn ServerHost, player: Uuid) -> bool;
    fn buddy_animate(
        &self,
        host: &mut dyn ServerHost,
        action: crate::companions::action::Action,
    ) -> bool;
}

impl CompanionExt for EntityRef {
    fn buddy_owner(&self, host: &dyn Host) -> Option<Uuid> {
        companion_data(host, *self)
            .and_then(|c| c.get(OWNER_KEY).and_then(Tag::as_long_array))
            .and_then(|arr| {
                if arr.len() == 2 {
                    Some(((arr[0] as u128) << 64) | (arr[1] as u128 & 0xFFFF_FFFF_FFFF_FFFF))
                } else {
                    None
                }
            })
    }

    fn set_buddy_owner(&self, host: &mut dyn ServerHost, owner: Option<Uuid>) -> bool {
        let Some(mut data) = companion_data_mut(host, *self) else {
            return false;
        };
        if let Some(u) = owner {
            let high = (u >> 64) as i64;
            let low = (u & 0xFFFF_FFFF_FFFF_FFFF) as i64;
            data.insert(OWNER_KEY.into(), Tag::LongArray(vec![high, low]));
        } else {
            data.remove(OWNER_KEY);
        }
        set_companion_data(host, *self, data)
    }

    fn buddy_action(&self, host: &dyn Host) -> i32 {
        companion_data(host, *self)
            .and_then(|c| c.get(ACTION_KEY).and_then(Tag::as_int))
            .unwrap_or(0)
    }

    fn set_buddy_action(&self, host: &mut dyn ServerHost, action: i32) -> bool {
        let Some(mut data) = companion_data_mut(host, *self) else {
            return false;
        };
        data.insert(ACTION_KEY.into(), Tag::Int(action));
        set_companion_data(host, *self, data)
    }

    fn buddy_action_start(&self, host: &dyn Host) -> i64 {
        companion_data(host, *self)
            .and_then(|c| c.get(ACTION_START_KEY).and_then(Tag::as_long))
            .unwrap_or(-1)
    }

    fn set_buddy_action_start(&self, host: &mut dyn ServerHost, start: i64) -> bool {
        let Some(mut data) = companion_data_mut(host, *self) else {
            return false;
        };
        data.insert(ACTION_START_KEY.into(), Tag::Long(start));
        set_companion_data(host, *self, data)
    }

    fn buddy_friends(&self, host: &dyn Host) -> HashSet<Uuid> {
        companion_data(host, *self)
            .and_then(|c| c.get(FRIENDS_KEY).and_then(Tag::as_long_array))
            .map(|arr| {
                arr.chunks_exact(2)
                    .filter_map(|chunk| {
                        if chunk.len() == 2 {
                            Some(
                                ((chunk[0] as u128) << 64)
                                    | (chunk[1] as u128 & 0xFFFF_FFFF_FFFF_FFFF),
                            )
                        } else {
                            None
                        }
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    fn add_buddy_friend(&self, host: &mut dyn ServerHost, friend: Uuid) -> bool {
        let Some(mut data) = companion_data_mut(host, *self) else {
            return false;
        };
        let mut friends = self.buddy_friends(host);
        friends.insert(friend);
        let arr: Vec<i64> = friends
            .iter()
            .flat_map(|u| vec![(u >> 64) as i64, (u & 0xFFFF_FFFF_FFFF_FFFF) as i64])
            .collect();
        data.insert(FRIENDS_KEY.into(), Tag::LongArray(arr));
        set_companion_data(host, *self, data)
    }

    fn buddy_players(&self, host: &dyn Host) -> HashSet<Uuid> {
        companion_data(host, *self)
            .and_then(|c| c.get(PLAYERS_KEY).and_then(Tag::as_long_array))
            .map(|arr| {
                arr.chunks_exact(2)
                    .filter_map(|chunk| {
                        if chunk.len() == 2 {
                            Some(
                                ((chunk[0] as u128) << 64)
                                    | (chunk[1] as u128 & 0xFFFF_FFFF_FFFF_FFFF),
                            )
                        } else {
                            None
                        }
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    fn add_buddy_player(&self, host: &mut dyn ServerHost, player: Uuid) -> bool {
        let Some(mut data) = companion_data_mut(host, *self) else {
            return false;
        };
        let mut players = self.buddy_players(host);
        players.insert(player);
        let arr: Vec<i64> = players
            .iter()
            .flat_map(|u| vec![(u >> 64) as i64, (u & 0xFFFF_FFFF_FFFF_FFFF) as i64])
            .collect();
        data.insert(PLAYERS_KEY.into(), Tag::LongArray(arr));
        set_companion_data(host, *self, data)
    }

    fn buddy_animate(
        &self,
        host: &mut dyn ServerHost,
        action: crate::companions::action::Action,
    ) -> bool {
        let action_id = action as i32;
        self.set_buddy_action(host, action_id)
            && self.set_buddy_action_start(
                host,
                host.level(self.level(host).unwrap_or_default())
                    .and_then(|l| l.game_time(host))
                    .unwrap_or(0),
            )
    }
}
