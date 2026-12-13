//! Typed resource identities; a key by itself does not register content.
pub use super::worldgen::ResourceKey;
impl<T> ResourceKey<T> {
    pub fn namespace(&self) -> &str { self.location().split_once(':').expect("validated resource location").0 }
    pub fn path(&self) -> &str { self.location().split_once(':').expect("validated resource location").1 }
    pub fn id(&self) -> String { self.location().to_owned() }
}

/// A marker describing the corresponding vanilla data registry folder.
pub trait DataRegistry { const FOLDER: &'static str; }
impl<T: DataRegistry> super::worldgen::Registry for T {
    const DIRECTORY: &'static str = T::FOLDER;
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
