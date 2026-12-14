//! Domum Ornamentum without a game: the materially textured blocks and their components, the
//! `textureData` they carry, block tags of valid materials, and the architect's cutter (its
//! recipes and menu logic). Models and rendering belong to the platform.

pub mod blocks;
pub mod cutter;
/// `TagParser` (shared with the other crates).
pub use structurize_blueprint_domum::snbt;
pub mod tags;
pub mod texture;

pub use blocks::{Block, Component, Kind, all_blocks, block, max_component_count};
pub use cutter::{CutterMenu, CutterRecipe, ItemGroups, ItemStack, item_groups, load_recipes};
pub use tags::{TagFiles, Tags};
pub use texture::MaterialTextureData;

pub const MOD_ID: &str = "domum_ornamentum";

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum Error {
    #[error("snbt: {0}")]
    Snbt(String),
    #[error("bad resource location: {0}")]
    Resource(String),
    #[error("json: {0}")]
    Json(String),
    #[error("{0}")]
    Io(String),
    #[error("no cutter group selected (a null lookup in Java)")]
    NoGroup,
}

/// `new ResourceLocation(s).toString()`: adds the `minecraft` namespace.
pub fn rl(s: &str) -> String {
    if s.contains(':') {
        s.to_owned()
    } else {
        format!("minecraft:{s}")
    }
}

/// `ResourceLocation` validation: `[a-z0-9_.-]` namespace, `[a-z0-9/._-]` path.
pub fn parse_rl(s: &str) -> Result<String, Error> {
    let (ns, path) = s.split_once(':').unwrap_or(("minecraft", s));
    let ok_ns = ns
        .bytes()
        .all(|c| matches!(c, b'a'..=b'z' | b'0'..=b'9' | b'_' | b'.' | b'-'));
    let ok_path = path
        .bytes()
        .all(|c| matches!(c, b'a'..=b'z' | b'0'..=b'9' | b'_' | b'.' | b'-' | b'/'));
    if ok_ns && ok_path {
        Ok(format!(
            "{}:{path}",
            if ns.is_empty() { "minecraft" } else { ns }
        ))
    } else {
        Err(Error::Resource(s.to_owned()))
    }
}

/// What the cutter needs to know about the game: which item places which block, which blocks
/// exist and which block tags hold them.
pub trait Registry {
    /// `item instanceof BlockItem ? getBlock() : null`.
    fn block_of_item(&self, item: &str) -> Option<String>;
    /// `defaultBlockState().is(tag)`.
    fn has_tag(&self, block: &str, tag: &str) -> bool;
}

/// A registry where every item except air places the block of the same name, with tags from
/// resolved tag files.
#[derive(Debug, Clone, Default)]
pub struct SimpleRegistry {
    pub tags: Tags,
}

impl Registry for SimpleRegistry {
    fn block_of_item(&self, item: &str) -> Option<String> {
        (item != cutter::AIR).then(|| item.to_owned())
    }

    fn has_tag(&self, block: &str, tag: &str) -> bool {
        self.tags.contains(tag, block)
    }
}

impl From<snbt::Error> for Error {
    fn from(e: snbt::Error) -> Self {
        Error::Snbt(e.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resource_locations() {
        assert_eq!(rl("block/oak_planks"), "minecraft:block/oak_planks");
        assert_eq!(parse_rl("Bad").unwrap_err(), Error::Resource("Bad".into()));
        assert_eq!(parse_rl(":x").unwrap(), "minecraft:x");
        assert_eq!(parse_rl("a:b/c").unwrap(), "a:b/c");
        assert!(parse_rl("a/b:c").is_err());
    }
}
