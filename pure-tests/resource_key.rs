use horizon_core_api_pure::resource_key::{
    BannerPattern, CatVariant, JukeboxSong, PaintingVariant, ResourceKey, TrimMaterial,
    TrimPattern, WolfVariant,
};

#[test]
fn each_data_registry_has_its_conventional_path() {
    macro_rules! check {
        ($kind:ty, $folder:literal) => {
            assert_eq!(
                ResourceKey::<$kind>::new("example:group/name").unwrap().data_path(),
                concat!("data/example/", $folder, "/group/name.json")
            );
        };
    }
    check!(PaintingVariant, "painting_variant");
    check!(JukeboxSong, "jukebox_song");
    check!(BannerPattern, "banner_pattern");
    check!(TrimMaterial, "trim_material");
    check!(TrimPattern, "trim_pattern");
    check!(WolfVariant, "wolf_variant");
    check!(CatVariant, "cat_variant");
}

#[test]
fn typed_keys_preserve_namespace_and_nested_path() {
    let key = ResourceKey::<PaintingVariant>::new("example:art/sun").unwrap();
    assert_eq!(key.id(), "example:art/sun");
    assert_eq!(key.data_path(), "data/example/painting_variant/art/sun.json");
    assert_eq!(ResourceKey::<TrimPattern>::new("example:spire").unwrap().data_path(), "data/example/trim_pattern/spire.json");
}

#[test]
fn rejects_invalid_or_unsafe_resource_locations() {
    for id in ["stone", ":x", "mod:", "MOD:x", "mod:a//b", "mod:../secret", "mod:a:b", "mod:a b"] {
        assert!(ResourceKey::<PaintingVariant>::new(id).is_err(), "{id}");
    }
}
