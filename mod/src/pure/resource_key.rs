//! Typed resource identities; a key by itself does not register content.
use std::marker::PhantomData;

/// A registry and a namespaced entry identity.
#[derive(Debug, PartialEq, Eq, Hash)]
pub struct ResourceKey<T> {
    namespace: String,
    path: String,
    marker: PhantomData<fn() -> T>,
}
impl<T> Clone for ResourceKey<T> {
    fn clone(&self) -> Self { Self { namespace: self.namespace.clone(), path: self.path.clone(), marker: PhantomData } }
}
impl<T> ResourceKey<T> {
    /// Parse a canonical `namespace:path`; reject invalid resource locations.
    pub fn new(id: &str) -> Result<Self, &'static str> {
        let (namespace, path) = id.split_once(':').ok_or("missing namespace")?;
        if namespace.is_empty() || path.is_empty()
            || !namespace.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || b"_.-".contains(&c))
            || !path.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || b"_.-/".contains(&c))
            || path.split('/').any(|part| part.is_empty() || part == "." || part == "..")
        { return Err("invalid resource location"); }
        Ok(Self { namespace: namespace.into(), path: path.into(), marker: PhantomData })
    }
    pub fn namespace(&self) -> &str { &self.namespace }
    pub fn path(&self) -> &str { &self.path }
    pub fn id(&self) -> String { format!("{}:{}", self.namespace, self.path) }
}

/// A marker describing the corresponding vanilla data registry folder.
pub trait DataRegistry { const FOLDER: &'static str; }
impl<T: DataRegistry> ResourceKey<T> {
    pub fn data_path(&self) -> String {
        format!("data/{}/{}/{}.json", self.namespace, T::FOLDER, self.path)
    }
}
macro_rules! registries {
    ($($name:ident => $folder:literal),* $(,)?) => {$(
        #[derive(Debug, PartialEq, Eq, Hash)]
        pub enum $name {}
        impl DataRegistry for $name { const FOLDER: &'static str = $folder; }
    )*};
}
registries! {
    PaintingVariant => "painting_variant",
    JukeboxSong => "jukebox_song",
    BannerPattern => "banner_pattern",
    TrimMaterial => "trim_material",
    TrimPattern => "trim_pattern",
    WolfVariant => "wolf_variant",
    CatVariant => "cat_variant",
}
