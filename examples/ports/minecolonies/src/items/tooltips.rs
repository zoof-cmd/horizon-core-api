//! Item-specific lines from the Java items' `appendHoverText` methods.

const GRAY: u32 = 0xffaaaaaa;
const LINES: &[(&str, &str, Option<u8>)] = &[
    ("adventure_token", "com.minecolonies.coremod.item.adventure.token.gui", None),
    ("golden_bread", "com.minecolonies.coremod.item.golden.bread.gui", Some(1)),
    ("milky_bread", "com.minecolonies.coremod.item.milky.bread.gui", Some(1)),
    ("sugary_bread", "com.minecolonies.coremod.item.sugary.bread.gui", Some(1)),
    ("chorus_bread", "com.minecolonies.coremod.item.chorus.bread.gui", Some(2)),
];

struct Hint {
    key: &'static str,
    tier: Option<u8>,
}

#[mod_api::horizon_part]
impl mod_api::ItemPart for Hint {
    fn tooltip(&self, _: &dyn mod_api::ClientHost, event: &mut mod_api::TooltipEvent<'_>) {
        event.lines.push((mod_api::Text::translate(self.key, vec![]), GRAY));
        if let Some(tier) = self.tier {
            // TODO(Port): suppress this line in WindowCitizenInventory when that window exists.
            event.lines.push((mod_api::Text::translate(format!("com.minecolonies.core.item.food.tooltip.tier.{tier}"), vec![]), u32::MAX));
        }
    }
}

pub(super) fn register(registrar: &mut dyn mod_api::Registrar) {
    for &(item, translation, tier) in LINES {
        let key = registrar.item_key(&format!("minecolonies:{item}"));
        registrar.item_part(key, Hint { key: translation, tier });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn java_hint_keys_cover_each_item_once() {
        assert_eq!(LINES.len(), 5);
        for (i, (item, key, _)) in LINES.iter().enumerate() {
            assert!(key.starts_with("com.minecolonies.coremod.item."));
            assert!(!LINES[..i].iter().any(|(earlier, _, _)| earlier == item));
        }
        assert_eq!(LINES[0].1, "com.minecolonies.coremod.item.adventure.token.gui");
        assert_eq!(LINES[4].1, "com.minecolonies.coremod.item.chorus.bread.gui");
        assert_eq!(LINES.iter().map(|entry| entry.2).collect::<Vec<_>>(), vec![None, Some(1), Some(1), Some(1), Some(2)]);
    }
}
