//! Per-level colony records. The compound layout follows the Java manager's
//! `colonies` list; Horizon stores it in its own level attachment file.

use mod_api::{AttachmentCodec, AttachmentError, AttachmentType, Compound, Holder, Tag};

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct ColonyManager {
    pub colonies: Vec<Compound>,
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

// TODO(Library): Levels::list_levels returns LevelRef handles, but
// ModStateHost::attachments and runtime attachments::Holder::Level address only
// the current host dimension. Add scoped attachment reads for another LevelRef
// before implementing ColonyManager::getColonyByOwner across all levels.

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
}
