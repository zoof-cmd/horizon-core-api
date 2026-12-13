//! Typed pack references. A valid ID does not imply that a pack supplies the entry.
use std::marker::PhantomData;

pub trait Registry {
    const DIRECTORY: &'static str;
    const EXTENSION: &'static str = "json";
}

#[derive(Debug, PartialEq, Eq, Hash)]
pub struct ResourceKey<T> {
    id: String,
    kind: PhantomData<fn() -> T>,
}

impl<T> Clone for ResourceKey<T> {
    fn clone(&self) -> Self { Self { id: self.id.clone(), kind: PhantomData } }
}
impl<T> ResourceKey<T> {
    pub fn new(id: &str) -> Result<Self, &'static str> {
        let (ns, path) = id.split_once(':').ok_or("expected namespace:path")?;
        let valid = |part: &str| !matches!(part, "" | "." | "..") && part.bytes().all(|b|
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'.' | b'_' | b'-'));
        if !valid(ns) || !path.split('/').all(valid) { return Err("invalid resource location"); }
        Ok(Self { id: id.into(), kind: PhantomData })
    }
    pub fn location(&self) -> &str { &self.id }
}
impl<T: Registry> ResourceKey<T> {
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

/// SDK holder set: biome IDs and `#` tags, resolved at pack load.
#[derive(Debug, Clone)]
pub struct BiomeSelector(Vec<String>);
impl BiomeSelector {
    pub fn matching<'a>(names: impl IntoIterator<Item = &'a str>) -> Result<Self, &'static str> {
        let mut ids = Vec::new();
        for name in names {
            ResourceKey::<Biome>::new(name.strip_prefix('#').unwrap_or(name))?;
            ids.push(name.to_owned());
        }
        if ids.is_empty() { return Err("empty biome selector"); }
        Ok(Self(ids))
    }
    pub fn into_ids(self) -> Vec<String> { self.0 }
}
pub enum Biome {}
impl Registry for Biome { const DIRECTORY: &'static str = "worldgen/biome"; }

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Structure {}
impl Registry for Structure { const DIRECTORY: &'static str = "worldgen/structure"; }
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TemplatePool {}
impl Registry for TemplatePool { const DIRECTORY: &'static str = "worldgen/template_pool"; }
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Level {}
impl Registry for Level { const DIRECTORY: &'static str = "dimension"; }
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum DimensionType {}
impl Registry for DimensionType { const DIRECTORY: &'static str = "dimension_type"; }

pub fn finite_destination(pos: [f64; 3], rotation: Option<[f32; 2]>) -> bool {
    pos.into_iter().all(f64::is_finite) && rotation.is_none_or(|r| r.into_iter().all(f32::is_finite))
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum StructureTemplate {}
impl Registry for StructureTemplate {
    const DIRECTORY: &'static str = "structure";
    const EXTENSION: &'static str = "nbt";
}

/// Visit the SDK snapshot in its original placement order. Stop on the first failed write.
pub fn place_snapshot<B, E>(blocks: impl IntoIterator<Item = B>, mut write: impl FnMut(B) -> Result<bool, E>)
    -> Result<usize, E> {
    let mut changed = 0;
    for block in blocks { changed += usize::from(write(block)?); }
    Ok(changed)
}
