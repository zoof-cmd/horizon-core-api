//! `MaterialTextureData`: which material block textures each component, stored as the
//! `textureData` compound on the block entity and on the item.

use std::collections::{BTreeMap, HashMap};

use fastnbt::Value;

use crate::{Block, Error, parse_rl};

pub const TEXTURE_DATA: &str = "textureData";

/// Component id (`minecraft:block/oak_planks`) → material block id.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MaterialTextureData(pub BTreeMap<String, String>);

impl MaterialTextureData {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// `serializeNBT`: one string per component.
    pub fn to_nbt(&self) -> HashMap<String, Value> {
        self.0
            .iter()
            .map(|(k, v)| (k.clone(), Value::String(v.clone())))
            .collect()
    }

    /// `deserializeNBT`: keys and values are resource locations (an invalid one throws in Java);
    /// entries whose block isn't registered (air in Java) are dropped. A value that isn't a
    /// string reads as `""`, i.e. `minecraft:`, which isn't a block either.
    pub fn from_nbt(
        nbt: &HashMap<String, Value>,
        is_block: &dyn Fn(&str) -> bool,
    ) -> Result<Self, Error> {
        let mut out = BTreeMap::new();
        for (k, v) in nbt {
            let name = match v {
                Value::String(s) => parse_rl(s)?,
                _ => "minecraft:".to_owned(),
            };
            if name != "minecraft:air" && is_block(&name) {
                out.insert(parse_rl(k)?, name);
            }
        }
        Ok(Self(out))
    }

    /// `MateriallyTexturedBlockEntity.load`: reads `textureData` (when it's a compound) and keeps
    /// only the keys that are components of `block`.
    pub fn from_block_entity(
        be: &HashMap<String, Value>,
        block: Option<&Block>,
        is_block: &dyn Fn(&str) -> bool,
    ) -> Result<Self, Error> {
        let Some(Value::Compound(c)) = be.get(TEXTURE_DATA) else {
            return Ok(Self::default());
        };
        let mut data = Self::from_nbt(c, is_block)?;
        if let Some(b) = block.filter(|b| b.is_textured()) {
            data.0
                .retain(|k, _| b.components.iter().any(|comp| &comp.id == k));
        }
        Ok(data)
    }

    /// The material of the block's main component (decides hardness, tool and sound).
    pub fn main_material(&self, block: &Block) -> Option<&str> {
        let c = block.main_component()?;
        self.0.get(&c.id).map(String::as_str)
    }

    /// `ModBlocks.process`: every component set to its default material.
    pub fn defaults(block: &Block) -> Self {
        Self(
            block
                .components
                .iter()
                .map(|c| (c.id.clone(), c.default.clone()))
                .collect(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::block;

    #[test]
    fn round_trip_and_filtering() {
        let tf = block("domum_ornamentum:plain").unwrap();
        let d = MaterialTextureData::defaults(tf);
        assert_eq!(d.main_material(tf), Some("minecraft:white_terracotta"));
        let nbt = d.to_nbt();
        assert_eq!(MaterialTextureData::from_nbt(&nbt, &|_| true).unwrap(), d);
        let mut raw: HashMap<String, Value> = HashMap::new();
        raw.insert(
            "block/oak_planks".into(),
            Value::String("spruce_planks".into()),
        );
        raw.insert(
            "minecraft:block/other".into(),
            Value::String("minecraft:stone".into()),
        );
        raw.insert(
            "minecraft:block/glowstone".into(),
            Value::String("minecraft:air".into()),
        );
        raw.insert("minecraft:block/x".into(), Value::Int(3));
        let mut be = HashMap::new();
        be.insert(TEXTURE_DATA.to_owned(), Value::Compound(raw.clone()));
        let read = MaterialTextureData::from_block_entity(&be, Some(tf), &|_| true).unwrap();
        assert_eq!(
            read.0,
            BTreeMap::from([(
                "minecraft:block/oak_planks".to_owned(),
                "minecraft:spruce_planks".to_owned()
            )])
        );
        let all =
            MaterialTextureData::from_nbt(&raw, &|b| b != "minecraft:stone" && b != "minecraft:")
                .unwrap();
        assert_eq!(all.0.len(), 1);
        raw.insert("Bad Key".into(), Value::String("minecraft:stone".into()));
        assert!(MaterialTextureData::from_nbt(&raw, &|_| true).is_err());
    }
}
