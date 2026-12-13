//! Validated, game-independent representation of a stored enchantment map.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level { Integer(i64), Invalid }

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ItemEnchantments(Vec<(String, u32)>);

impl ItemEnchantments {
    pub fn parse(entries: impl IntoIterator<Item = (String, Level)>) -> Result<Self, ()> {
        let mut result = Self::default();
        for (id, level) in entries {
            let Level::Integer(level @ 1..=255) = level else { return Err(()) };
            if result.0.iter().any(|(key, _)| key == &id) { return Err(()); }
            result.0.push((id, level as u32));
        }
        Ok(result)
    }
    pub fn get_level(&self, id: &str) -> u32 {
        self.0.iter().find(|(key, _)| key == id).map_or(0, |(_, level)| *level)
    }
    pub fn keys(&self) -> impl Iterator<Item = &str> {
        self.0.iter().map(|(key, _)| key.as_str())
    }
    pub fn size(&self) -> usize { self.0.len() }
    pub fn is_empty(&self) -> bool { self.0.is_empty() }
    pub fn upgrade(&mut self, id: &str, level: u32) -> Result<(), ()> {
        if !(1..=255).contains(&level) { return Err(()); }
        if let Some((_, old)) = self.0.iter_mut().find(|(key, _)| key == id) {
            *old = (*old).max(level);
        } else {
            self.0.push((id.to_owned(), level));
        }
        Ok(())
    }
}
