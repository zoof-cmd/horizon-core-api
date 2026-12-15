//! Item-specific lines from the Java items' `appendHoverText` methods.

const GRAY: u32 = 0xffaaaaaa;
const LINES: &[(&str, &str)] = &[
    ("adventure_token", "com.minecolonies.coremod.item.adventure.token.gui"),
    ("golden_bread", "com.minecolonies.coremod.item.golden.bread.gui"),
    ("milky_bread", "com.minecolonies.coremod.item.milky.bread.gui"),
    ("sugary_bread", "com.minecolonies.coremod.item.sugary.bread.gui"),
    ("chorus_bread", "com.minecolonies.coremod.item.chorus.bread.gui"),
];

struct Hint(&'static str);

#[mod_api::horizon_part]
impl mod_api::ItemPart for Hint {
    fn tooltip(&self, _: &dyn mod_api::ClientHost, event: &mut mod_api::TooltipEvent<'_>) {
        event.lines.push((mod_api::Text::translate(self.0, vec![]), GRAY));
    }
}

pub(super) fn register(registrar: &mut dyn mod_api::Registrar) {
    for &(item, translation) in LINES {
        let key = registrar.item_key(&format!("minecolonies:{item}"));
        registrar.item_part(key, Hint(translation));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn java_hint_keys_cover_each_item_once() {
        assert_eq!(LINES.len(), 5);
        for (i, (item, key)) in LINES.iter().enumerate() {
            assert!(key.starts_with("com.minecolonies.coremod.item."));
            assert!(!LINES[..i].iter().any(|(earlier, _)| earlier == item));
        }
        assert_eq!(LINES[0].1, "com.minecolonies.coremod.item.adventure.token.gui");
        assert_eq!(LINES[4].1, "com.minecolonies.coremod.item.chorus.bread.gui");
    }
}
