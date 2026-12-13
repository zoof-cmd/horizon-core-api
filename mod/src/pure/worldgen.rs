//! Typed pack references. A valid ID does not imply that a pack supplies the entry.
use std::marker::PhantomData;

pub trait Registry {
    const DIRECTORY: &'static str;
    const EXTENSION: &'static str = "json";
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ResourceKey<T> {
    id: String,
    kind: PhantomData<T>,
}

impl<T: Registry> ResourceKey<T> {
    pub fn new(id: &str) -> Result<Self, &'static str> {
        let (ns, path) = id.split_once(':').ok_or("expected namespace:path")?;
        let valid = |part: &str| !matches!(part, "" | "." | "..") && part.bytes().all(|b|
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'.' | b'_' | b'-'));
        if !valid(ns) || !path.split('/').all(valid) { return Err("invalid resource location"); }
        Ok(Self { id: id.into(), kind: PhantomData })
    }
    pub fn location(&self) -> &str { &self.id }
    pub fn data_path(&self) -> String {
        let (ns, path) = self.id.split_once(':').expect("validated resource location");
        format!("data/{ns}/{}/{path}.{}", T::DIRECTORY, T::EXTENSION)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ConfiguredFeature {}
impl Registry for ConfiguredFeature { const DIRECTORY: &'static str = "worldgen/feature"; }
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PlacedFeature {}
impl Registry for PlacedFeature { const DIRECTORY: &'static str = "worldgen/placed_feature"; }
