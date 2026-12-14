//! Per-level colony records. The compound layout follows the Java manager's
//! `colonies` list; Horizon stores it in its own level attachment file.

use mod_api::{AttachmentCodec, AttachmentError, AttachmentType, Compound, Holder, Tag};

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct ColonyManager {
    pub colonies: Vec<Compound>,
}

fn uuid_string(uuid: u128) -> String {
    let hex = format!("{uuid:032x}");
    format!("{}-{}-{}-{}-{}", &hex[0..8], &hex[8..12], &hex[12..16], &hex[16..20], &hex[20..32])
}

impl ColonyManager {
    /// Java's `Permissions.savePermissions` stores the owner's UUID as `ownerid`.
    pub(crate) fn has_owner(&self, uuid: u128) -> bool {
        let owner = uuid_string(uuid);
        self.colonies.iter().any(|colony| {
            matches!(colony.get(&"ownerid".into()), Some(Tag::String(value))
                if value.to_string_lossy() == owner)
        })
    }
}

fn encode(manager: &ColonyManager) -> Result<Compound, AttachmentError> {
    Ok([(
        "colonies".into(),
        Tag::List(manager.colonies.iter().cloned().map(Tag::Compound).collect()),
    )]
    .into())
}

fn decode(value: &Compound) -> Result<ColonyManager, AttachmentError> {
    let Some(Tag::List(colonies)) = value.get(&"colonies".into()) else {
        return Err(AttachmentError::Decode);
    };
    let colonies = colonies
        .iter()
        .map(|value| match value {
            Tag::Compound(colony) => Ok(colony.clone()),
            _ => Err(AttachmentError::Decode),
        })
        .collect::<Result<_, _>>()?;
    Ok(ColonyManager { colonies })
}

static COLONIES: AttachmentType<ColonyManager> = AttachmentType {
    namespace: "minecolonies",
    name: "colony_manager",
    default: ColonyManager::default,
    codec: Some(AttachmentCodec { encode, decode }),
    copy_on_death: false,
    sync: false,
};

pub(crate) fn read_level(host: &mut dyn mod_api::ServerHost) -> Result<ColonyManager, AttachmentError> {
    COLONIES.get(host, Holder::Level)
}

pub(crate) fn write_level(
    host: &mut dyn mod_api::ServerHost,
    manager: ColonyManager,
) -> Result<(), AttachmentError> {
    COLONIES.set(host, Holder::Level, manager)
}

/// A best-effort cross-dimension index for colonies founded through this port.
/// TODO(Port): reconcile on ownership transfer, deletion and pre-existing worlds;
/// until then this index cannot replace Java's scan of every loaded dimension.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct OwnedColony {
    pub dimension: String,
    pub id: i32,
}

fn encode_owner(owner: &OwnedColony) -> Result<Compound, AttachmentError> {
    Ok([
        ("dimension".into(), Tag::String(owner.dimension.as_str().into())),
        ("id".into(), Tag::Int(owner.id)),
    ].into())
}

fn decode_owner(value: &Compound) -> Result<OwnedColony, AttachmentError> {
    let (Some(Tag::String(dimension)), Some(Tag::Int(id))) =
        (value.get(&"dimension".into()), value.get(&"id".into()))
    else {
        return Err(AttachmentError::Decode);
    };
    Ok(OwnedColony { dimension: dimension.to_string_lossy(), id: *id })
}

static OWNER: AttachmentType<OwnedColony> = AttachmentType {
    namespace: "minecolonies",
    name: "owned_colony",
    default: OwnedColony::default,
    codec: Some(AttachmentCodec { encode: encode_owner, decode: decode_owner }),
    copy_on_death: true,
    sync: false,
};

pub(crate) fn read_owner(
    host: &mut dyn mod_api::ServerHost,
    player: mod_api::PlayerRef,
) -> Result<Option<OwnedColony>, AttachmentError> {
    OWNER.get_existing(host, Holder::Player(player.uuid()))
}

pub(crate) fn write_owner(
    host: &mut dyn mod_api::ServerHost,
    player: mod_api::PlayerRef,
    owner: OwnedColony,
) -> Result<(), AttachmentError> {
    OWNER.set(host, Holder::Player(player.uuid()), owner)
}

// TODO(Library): `Levels::list_levels` supplies the loaded LevelRefs, but
// `horizon-mod-runtime/src/attachments.rs::AttachmentType::get` accepts only
// `Holder::Level`, not `AttachmentHolder::Level(LevelRef)`. On the game side,
// `horizon-client/src/game/modding/mod_api_host.rs::Game::attachment_slot` uses
// `self.world` (the current level), while
// `horizon-client/src/game/modding/attachment_index/mod.rs::Game::attachment_query`
// queries only `self.dim`. Expose scoped attachment reads for a different
// LevelRef before checking `ColonyManager::getColonyByOwner` across all levels.

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codec_roundtrips_colonies_and_unknown_fields() {
        let colony: Compound = [
            ("id".into(), Tag::Int(7)),
            ("name".into(), Tag::String("Example".into())),
            ("unknown".into(), Tag::Long(42)),
        ]
        .into();
        let manager = ColonyManager { colonies: vec![colony] };
        assert_eq!(decode(&encode(&manager).unwrap()).unwrap(), manager);
    }

    #[test]
    fn malformed_colonies_are_not_silently_discarded() {
        let bad: Compound = [("colonies".into(), Tag::List(vec![Tag::Int(1)]))].into();
        assert!(decode(&bad).is_err());
    }

    #[test]
    fn owner_index_roundtrips_dimension_and_id() {
        let owner = OwnedColony { dimension: "minecraft:the_nether".into(), id: 42 };
        assert_eq!(decode_owner(&encode_owner(&owner).unwrap()).unwrap(), owner);
    }

    #[test]
    fn finds_java_owner_uuid_in_current_level() {
        let uuid = 0x00112233445566778899aabbccddeeff;
        let colony: Compound = [("ownerid".into(),
            Tag::String("00112233-4455-6677-8899-aabbccddeeff".into()))].into();
        let manager = ColonyManager { colonies: vec![colony] };
        assert!(manager.has_owner(uuid));
        assert!(!manager.has_owner(uuid + 1));
    }
}
