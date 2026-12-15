//! ItemBlockHut's level and colony hover text.
use mod_api::{ClientHost, Compound, ItemPart, Registrar, Tag, Text, TooltipEvent};

pub(crate) const HUTS: &[&str] = &[
    "blockhutalchemist", "blockhutarchery", "blockhutbaker", "blockhutbarracks",
    "blockhutbarrackstower", "blockhutbeekeeper", "blockhutblacksmith", "blockhutbuilder",
    "blockhutchickenherder", "blockhutcitizen", "blockhutcombatacademy", "blockhutcomposter",
    "blockhutconcretemixer", "blockhutcook",
    "blockhutcowboy", "blockhutcrusher", "blockhutdeliveryman", "blockhutdyer",
    "blockhutenchanter", "blockhutfarmer", "blockhutfisherman", "blockhutfletcher",
    "blockhutflorist", "blockhutgatehouse", "blockhutglassblower", "blockhutgraveyard",
    "blockhutguardtower", "blockhuthospital",
    "blockhutkitchen", "blockhutlibrary", "blockhutlumberjack", "blockhutmechanic",
    "blockhutminer", "blockhutmysticalsite", "blockhutnetherworker", "blockhutplantation",
    "blockhutrabbithutch", "blockhutsawmill", "blockhutschool", "blockhutshepherd",
    "blockhutsifter", "blockhutsmeltery",
    "blockhutstable", "blockhutstonemason", "blockhutstonesmeltery", "blockhutswineherder",
    "blockhuttavern", "blockhuttownhall", "blockhutuniversity", "blockhutwarehouse",
    "mediumquarry", "simplequarry", "blockpostbox", "blockstash",
];

// CompoundTag.contains/getInt: a present non-number reads as zero.
fn int_tag(data: &Compound, key: &str) -> Option<i32> {
    Some(match data.get(&key.into())? {
        Tag::Byte(n) => i32::from(*n),
        Tag::Short(n) => i32::from(*n),
        Tag::Int(n) => *n,
        Tag::Long(n) => *n as i32,
        Tag::Float(n) => f32::from_bits(*n).floor() as i32,
        Tag::Double(n) => f64::from_bits(*n).floor() as i32,
        _ => 0,
    })
}

fn level_line(level: i32) -> Text {
    let mut level = Text::literal(level.to_string());
    level.style.color = Some("gold".into());
    Text::translate("item.minecolonies.hut.level", vec![level])
}

fn colony_line(name: Option<&str>) -> Text {
    let name = name.map(Text::literal)
        .unwrap_or_else(|| Text::translate("item.minecolonies.hut.unknowncolony", vec![]));
    let mut line = Text::translate("item.minecolonies.hut.colony", vec![name]);
    line.style.italic = Some(true);
    line
}

struct Hut;

#[mod_api::horizon_part]
impl ItemPart for Hut {
    fn tooltip(&self, host: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        let Some(components) = event.stack.components() else { return };
        let nbt = components.as_nbt();
        let Some(Tag::Compound(data)) = nbt.get(&"minecraft:custom_data".into()) else { return };
        if let Some(level) = int_tag(data, "otherLevel") {
            event.lines.push((level_line(level), 0xff55ff55));
        }
        if let Some(id) = int_tag(data, "colony") {
            let dimension = host.local_player()
                .and_then(|player| player.entity().level(host))
                .and_then(|level| level.dimension().id(host));
            if let Some(dimension) = dimension {
                let colony = crate::colony_view::colony_view(&dimension, id);
                event.lines.push((colony_line(colony.as_ref().map(|c| c.name.as_str())), u32::MAX));
            }
        }
    }
}

pub(super) fn register(registrar: &mut dyn Registrar) {
    for name in HUTS {
        let item = registrar.item_key(&format!("minecolonies:{name}"));
        registrar.item_part(item, Hut);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn java_tags_and_colony_fallback_are_preserved() {
        let data: Compound = [
            ("otherLevel".into(), Tag::Int(3)),
            ("colony".into(), Tag::String("not a number".into())),
        ].into();
        assert_eq!(int_tag(&data, "otherLevel"), Some(3));
        assert_eq!(int_tag(&data, "colony"), Some(0));
        assert_eq!(int_tag(&data, "missing"), None);
        assert_eq!(level_line(3).content, Text::translate(
            "item.minecolonies.hut.level",
            vec![{ let mut value = Text::literal("3"); value.style.color = Some("gold".into()); value }],
        ).content);
        assert_eq!(colony_line(None).style.italic, Some(true));
        assert_eq!(HUTS.len(), 54);
        assert_eq!(HUTS.iter().copied().collect::<std::collections::HashSet<_>>().len(), HUTS.len());
    }
}
