//! Built-in CitizenNameFile resources; unknown styles use Java's default.
use minecolonies_data::names::NameStyle;
use mod_api::{Compound, Tag};

fn resource(style: &str) -> Option<&'static str> {
    Some(match style {
        "default" => include_str!("../../data/minecolonies/citizennames/default.json"),
        "ancient-greek" => include_str!("../../data/minecolonies/citizennames/ancient-greek.json"),
        "chinese" => include_str!("../../data/minecolonies/citizennames/chinese.json"),
        "chinese-simplified" => include_str!("../../data/minecolonies/citizennames/chinese-simplified.json"),
        "dutch" => include_str!("../../data/minecolonies/citizennames/dutch.json"),
        "dwarven" => include_str!("../../data/minecolonies/citizennames/dwarven.json"),
        "elf" => include_str!("../../data/minecolonies/citizennames/elf.json"),
        "english" => include_str!("../../data/minecolonies/citizennames/english.json"),
        "french" => include_str!("../../data/minecolonies/citizennames/french.json"),
        "german" => include_str!("../../data/minecolonies/citizennames/german.json"),
        "irish_gaelic" => include_str!("../../data/minecolonies/citizennames/irish_gaelic.json"),
        "italian" => include_str!("../../data/minecolonies/citizennames/italian.json"),
        "japanese" => include_str!("../../data/minecolonies/citizennames/japanese.json"),
        "japanese-kanji" => include_str!("../../data/minecolonies/citizennames/japanese-kanji.json"),
        "norse" => include_str!("../../data/minecolonies/citizennames/norse.json"),
        "norwegian" => include_str!("../../data/minecolonies/citizennames/norwegian.json"),
        "portuguese" => include_str!("../../data/minecolonies/citizennames/portuguese.json"),
        "scottish" => include_str!("../../data/minecolonies/citizennames/scottish.json"),
        "shire" => include_str!("../../data/minecolonies/citizennames/shire.json"),
        "spacewars" => include_str!("../../data/minecolonies/citizennames/spacewars.json"),
        "spanish" => include_str!("../../data/minecolonies/citizennames/spanish.json"),
        "welsh" => include_str!("../../data/minecolonies/citizennames/welsh.json"),
        _ => return None,
    })
}

pub(crate) fn for_colony(colony: &Compound) -> Option<NameStyle> {
    let style = match colony.get(&"namestyle".into()) {
        Some(Tag::String(style)) => style.to_string_lossy(),
        _ => "default".to_owned(),
    };
    let source = resource(&style).or_else(|| resource("default"))?;
    NameStyle::parse(&serde_json::from_str(source).ok()?).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use minecolonies_data::rand::JavaRandom;

    #[test]
    fn unknown_style_falls_back_to_default() {
        let unknown: Compound = [("namestyle".into(), Tag::String("unknown".into()))].into();
        let default = for_colony(&Compound::default()).unwrap();
        let fallback = for_colony(&unknown).unwrap();
        let mut a = JavaRandom::new(42);
        let mut b = JavaRandom::new(42);
        assert_eq!(default.generate(&mut a, true, &|_| false), fallback.generate(&mut b, true, &|_| false));
    }

    #[test]
    fn every_builtin_name_file_is_parseable() {
        for style in ["default", "ancient-greek", "chinese", "chinese-simplified", "dutch",
            "dwarven", "elf", "english", "french", "german", "irish_gaelic", "italian",
            "japanese", "japanese-kanji", "norse", "norwegian", "portuguese", "scottish",
            "shire", "spacewars", "spanish", "welsh"] {
            let colony: Compound = [("namestyle".into(), Tag::String(style.into()))].into();
            assert!(for_colony(&colony).is_some(), "{style}");
        }
    }
}
