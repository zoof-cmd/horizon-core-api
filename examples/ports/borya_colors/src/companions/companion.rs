//! Companion fields stored alongside the mcfriend Borya marker.
use horizon_core_api::attachments::{
    self, AttachmentCodec, AttachmentError, AttachmentType, Audience, Holder,
};
use mod_api::{AttachmentHolder, Compound, EntityRef, Host, ServerHost, Tag};
use std::collections::HashSet;

type Uuid = u128;

fn empty() -> Compound {
    Compound::new()
}
fn copy(value: &Compound) -> Result<Compound, AttachmentError> {
    Ok(value.clone())
}

pub(crate) static BORYA: AttachmentType<Compound> = attachments::saved(
    "mcfriend",
    "borya",
    empty,
    AttachmentCodec {
        encode: copy,
        decode: copy,
    },
    false,
    Audience::TrackingClients,
);

/// Query, rather than create, the marker: ordinary cats must remain ordinary cats.
pub(crate) fn companion_data(host: &dyn Host, entity: EntityRef) -> Option<Compound> {
    host.attachment_query(BORYA.namespace, BORYA.name)
        .query(&BORYA)
        .ok()?
        .get(AttachmentHolder::Entity(entity))
        .ok()?
}

pub(crate) fn set_companion_data(
    host: &mut dyn ServerHost,
    entity: EntityRef,
    data: Compound,
) -> bool {
    BORYA.set(host, Holder::Entity(entity.id()), data).is_ok()
}

const OWNER_KEY: &str = "owner";
const ACTION_KEY: &str = "buddy_action";
const ACTION_START_KEY: &str = "buddy_action_start";
const FRIENDS_KEY: &str = "buddy_friends";
const PLAYERS_KEY: &str = "buddy_players";

fn read_uuid(data: &Compound, key: &str) -> Option<Uuid> {
    let Tag::LongArray(parts) = data.get(&key.into())? else {
        return None;
    };
    let [high, low] = parts.as_slice() else {
        return None;
    };
    Some(((*high as u64 as u128) << 64) | (*low as u64 as u128))
}

fn read_set(data: &Compound, key: &str) -> HashSet<Uuid> {
    let Some(Tag::LongArray(parts)) = data.get(&key.into()) else {
        return HashSet::new();
    };
    parts
        .chunks_exact(2)
        .map(|pair| ((pair[0] as u64 as u128) << 64) | (pair[1] as u64 as u128))
        .collect()
}

fn insert_set(data: &mut Compound, key: &str, value: Uuid) {
    let mut entries = read_set(data, key);
    entries.insert(value);
    let parts = entries
        .into_iter()
        .flat_map(|value| [(value >> 64) as i64, value as i64])
        .collect();
    data.insert(key.into(), Tag::LongArray(parts));
}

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
        read_uuid(&companion_data(host, *self)?, OWNER_KEY)
    }
    fn set_buddy_owner(&self, host: &mut dyn ServerHost, owner: Option<Uuid>) -> bool {
        let Some(mut data) = companion_data(host, *self) else {
            return false;
        };
        if let Some(value) = owner {
            data.insert(
                OWNER_KEY.into(),
                Tag::LongArray(vec![(value >> 64) as i64, value as i64]),
            );
        } else {
            data.remove(&OWNER_KEY.into());
        }
        set_companion_data(host, *self, data)
    }
    fn buddy_action(&self, host: &dyn Host) -> i32 {
        match companion_data(host, *self).and_then(|data| data.get(&ACTION_KEY.into()).cloned()) {
            Some(Tag::Int(value)) => value,
            _ => 0,
        }
    }
    fn set_buddy_action(&self, host: &mut dyn ServerHost, action: i32) -> bool {
        let Some(mut data) = companion_data(host, *self) else {
            return false;
        };
        data.insert(ACTION_KEY.into(), Tag::Int(action));
        set_companion_data(host, *self, data)
    }
    fn buddy_action_start(&self, host: &dyn Host) -> i64 {
        match companion_data(host, *self)
            .and_then(|data| data.get(&ACTION_START_KEY.into()).cloned())
        {
            Some(Tag::Long(value)) => value,
            _ => -1,
        }
    }
    fn set_buddy_action_start(&self, host: &mut dyn ServerHost, start: i64) -> bool {
        let Some(mut data) = companion_data(host, *self) else {
            return false;
        };
        data.insert(ACTION_START_KEY.into(), Tag::Long(start));
        set_companion_data(host, *self, data)
    }
    fn buddy_friends(&self, host: &dyn Host) -> HashSet<Uuid> {
        companion_data(host, *self)
            .map(|data| read_set(&data, FRIENDS_KEY))
            .unwrap_or_default()
    }
    fn add_buddy_friend(&self, host: &mut dyn ServerHost, friend: Uuid) -> bool {
        let Some(mut data) = companion_data(host, *self) else {
            return false;
        };
        insert_set(&mut data, FRIENDS_KEY, friend);
        set_companion_data(host, *self, data)
    }
    fn buddy_players(&self, host: &dyn Host) -> HashSet<Uuid> {
        companion_data(host, *self)
            .map(|data| read_set(&data, PLAYERS_KEY))
            .unwrap_or_default()
    }
    fn add_buddy_player(&self, host: &mut dyn ServerHost, player: Uuid) -> bool {
        let Some(mut data) = companion_data(host, *self) else {
            return false;
        };
        insert_set(&mut data, PLAYERS_KEY, player);
        set_companion_data(host, *self, data)
    }
    fn buddy_animate(
        &self,
        host: &mut dyn ServerHost,
        action: crate::companions::action::Action,
    ) -> bool {
        let Some(now) = self.level(host).and_then(|level| level.game_time(host)) else {
            return false;
        };
        let Some(mut data) = companion_data(host, *self) else {
            return false;
        };
        data.insert(ACTION_KEY.into(), Tag::Int(action as i32));
        data.insert(ACTION_START_KEY.into(), Tag::Long(now));
        set_companion_data(host, *self, data)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uuids_keep_sign_bits_and_sets_are_unique() {
        let uuid = 0xfedc_ba98_7654_3210_8123_4567_89ab_cdef;
        let mut data = Compound::new();
        data.insert(
            OWNER_KEY.into(),
            Tag::LongArray(vec![(uuid >> 64) as i64, uuid as i64]),
        );
        assert_eq!(read_uuid(&data, OWNER_KEY), Some(uuid));
        insert_set(&mut data, FRIENDS_KEY, uuid);
        insert_set(&mut data, FRIENDS_KEY, uuid);
        assert_eq!(read_set(&data, FRIENDS_KEY), HashSet::from([uuid]));
    }
}
