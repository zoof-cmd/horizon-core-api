//! Client-language lookup of original Borya captions and wheel labels.
use super::sha256;
use horizon_core_api::json::{self, Value};
use mod_api::ClientHost;
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

type Dictionary = HashMap<String, String>;
static CATALOGUES: LazyLock<Mutex<HashMap<(String, bool), Dictionary>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

fn dictionary(input: &str) -> Dictionary {
    let Ok(Value::Object(entries)) = json::parse(input) else {
        return Dictionary::new();
    };
    entries
        .into_iter()
        .filter_map(|(key, value)| match value {
            Value::String(value) => Some((key, value)),
            _ => None,
        })
        .collect()
}

fn valid_locale(locale: &str) -> bool {
    let Some((language, region)) = locale.split_once('_') else {
        return false;
    };
    (2..=3).contains(&language.len())
        && (2..=8).contains(&region.len())
        && language.bytes().all(|c| c.is_ascii_lowercase())
        && region.bytes().all(|c| c.is_ascii_lowercase())
}

fn load(host: &dyn ClientHost, locale: &str, wheel: bool) -> Dictionary {
    if locale == "ru_ru" {
        return Dictionary::new();
    }
    // Expanded byte-for-byte from the packaged .json.gz files; regenerate with
    // tools/pawbound-unpack-captions.py when the upstream assets change.
    let source = match (wheel, locale == "uk_ua") {
        (false, false) => include_str!("../../assets/borya_colors/native_dialogue/en_us.json"),
        (false, true) => include_str!("../../assets/borya_colors/native_dialogue/uk_ua.json"),
        (true, false) => include_str!("../../assets/borya_colors/native_ui/en_us.json"),
        (true, true) => include_str!("../../assets/borya_colors/native_ui/uk_ua.json"),
    };
    let mut result = dictionary(source);
    if !wheel && valid_locale(locale) {
        let path = host
            .instance_dir()
            .join("config/borya-companions")
            .join(format!("native.{locale}.json"));
        if path.is_file() {
            match std::fs::read_to_string(&path) {
                Ok(input) => {
                    for (key, value) in dictionary(&input) {
                        let (key, value) = (key.trim(), value.trim());
                        if !key.is_empty()
                            && !value.is_empty()
                            && value.encode_utf16().count() <= 480
                        {
                            result.insert(sha256::hex(key), value.to_owned());
                        }
                    }
                }
                Err(error) => eprintln!("borya_colors: cannot read {}: {error}", path.display()),
            }
        }
    }
    result
}

fn translate(host: &dyn ClientHost, original: &str, wheel: bool) -> String {
    if !original
        .chars()
        .any(|c| ('\u{0400}'..='\u{04ff}').contains(&c))
    {
        return original.to_owned();
    }
    let Some(mut locale) = host.client_session().client_language() else {
        return original.to_owned();
    };
    if !valid_locale(&locale) {
        locale = "en_us".into();
    }
    let mut catalogues = CATALOGUES.lock().unwrap_or_else(|e| e.into_inner());
    let dictionary = catalogues
        .entry((locale.clone(), wheel))
        .or_insert_with(|| load(host, &locale, wheel));
    dictionary
        .get(&sha256::hex(original.trim()))
        .cloned()
        .unwrap_or_else(|| original.to_owned())
    // TODO(port mcfriend): enumerate Lines templates and substitute {где},
    // {вещь}, {руда}, {кирка}; the base port does not expose its catalogue.
}

pub fn caption(host: &dyn ClientHost, original: &str) -> String {
    translate(host, original, false)
}
pub fn wheel(host: &dyn ClientHost, original: &str) -> String {
    translate(host, original, true)
}
// TODO(Fork): WheelNoticeLanguageMixin needs an overlay-message interception hook;
// TODO(port mcfriend): apply wheel() when its wheel UI is ported.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn catalogue_and_locale_validation() {
        assert!(valid_locale("uk_ua"));
        assert!(!valid_locale("../secrets"));
        let data = dictionary(include_str!("../../assets/borya_colors/native_ui/en_us.json"));
        assert_eq!(data.len(), 122);
    }
}
