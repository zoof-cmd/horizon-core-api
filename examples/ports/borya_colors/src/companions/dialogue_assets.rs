//! Built-in dialogue and the user's per-locale overrides.
use horizon_core_api::json::{self, Value};
use std::{collections::HashMap, fs, io, path::Path};

pub type Lines = HashMap<String, Vec<String>>;
pub type Languages = HashMap<String, Lines>;

const DEFAULTS: [(&str, &str); 3] = [
    (
        "en_us",
        include_str!("../../assets/borya_colors/dialogue/en_us.json"),
    ),
    (
        "ru_ru",
        include_str!("../../assets/borya_colors/dialogue/ru_ru.json"),
    ),
    (
        "uk_ua",
        include_str!("../../assets/borya_colors/dialogue/uk_ua.json"),
    ),
];

fn parse(input: &str) -> Result<Lines, String> {
    let Value::Object(entries) = json::parse(input).map_err(|e| e.to_string())? else {
        return Err("dialogue root must be an object".into());
    };
    let mut lines = Lines::new();
    for (key, value) in entries {
        let Value::Array(values) = value else {
            continue;
        };
        let values = values
            .into_iter()
            .filter_map(|value| match value {
                Value::String(text) => Some(text),
                _ => None,
            })
            .collect();
        lines.insert(key, values);
    }
    Ok(lines)
}

fn merge_overrides(destination: &mut Lines, input: &str) -> Result<(), String> {
    for (key, lines) in parse(input)? {
        let safe: Vec<_> = lines
            .into_iter()
            .map(|line| line.trim().to_owned())
            .filter(|line| {
                !line.is_empty() && line.encode_utf16().count() <= 240 && !line.contains('\n')
            })
            .collect();
        let required = match key.as_str() {
            "dye_general" => 8,
            "dye_color" => 16,
            _ => 0,
        };
        if !safe.is_empty() && (required == 0 || safe.len() == required) {
            destination.insert(key, safe);
        }
    }
    Ok(())
}

fn override_locale(filename: &str) -> Option<&str> {
    let locale = filename.strip_prefix("dialogue.")?.strip_suffix(".json")?;
    let (language, region) = locale.split_once('_')?;
    if (2..=3).contains(&language.len())
        && (2..=8).contains(&region.len())
        && language.bytes().all(|b| b.is_ascii_lowercase())
        && region.bytes().all(|b| b.is_ascii_lowercase())
    {
        Some(locale)
    } else {
        None
    }
}

/// `config_dir` is the loader's config directory, not the game directory.
pub fn load(config_dir: &Path) -> Result<Languages, String> {
    let mut languages = Languages::new();
    for (locale, text) in DEFAULTS {
        languages.insert(locale.to_owned(), parse(text)?);
    }
    let dir = config_dir.join("borya-companions");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let base = dir.join("dialogue.json");
    match fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&base)
    {
        Ok(mut file) => {
            use io::Write;
            file.write_all(DEFAULTS[1].1.as_bytes())
                .map_err(|e| e.to_string())?;
        }
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
        Err(error) => return Err(error.to_string()),
    }
    let mut apply = |path: &Path, locale: &str| {
        let result = fs::read_to_string(path)
            .map_err(|e| e.to_string())
            .and_then(|text| {
                merge_overrides(languages.entry(locale.to_owned()).or_default(), &text)
            });
        if let Err(error) = result {
            eprintln!("borya_colors: invalid dialogue {}: {error}", path.display());
        }
    };
    apply(&base, "ru_ru");
    for entry in fs::read_dir(&dir).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        if !entry.file_type().map_err(|e| e.to_string())?.is_file() {
            continue;
        }
        let filename = entry.file_name();
        if let Some(locale) = filename.to_str().and_then(override_locale) {
            apply(&entry.path(), locale);
        }
    }
    Ok(languages)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overrides_are_sanitized_and_dye_counts_are_enforced() {
        let mut map = parse(r#"{"dye_general":["original"],"hello":["old"]}"#).unwrap();
        merge_overrides(
            &mut map,
            r#"{"hello":["  new  ","","bad\nline"],"dye_general":["bad"]}"#,
        )
        .unwrap();
        assert_eq!(map["hello"], ["new"]);
        assert_eq!(map["dye_general"], ["original"]);
        assert_eq!(override_locale("dialogue.en_us.json"), Some("en_us"));
        assert_eq!(override_locale("dialogue.en-US.json"), None);
    }
}
