use horizon_core_api_pure::bedrock::geo::{Uv, parse_geo};

fn document(bones: &str) -> String {
    format!(
        r#"{{"format_version":"1.12.0","minecraft:geometry":[{{"description":{{"identifier":"geometry.test"}},"bones":{bones}}}]}}"#
    )
}

#[test]
fn box_uv_inheritance_and_locators() {
    let models = parse_geo(&document(r#"[{"name":"root","inflate":2,"mirror":true,"locators":{"simple":[1,2,3],"object":{"offset":[4,5,6],"rotation":[0,90,0]}},"cubes":[{"size":[2,3,4],"uv":[7,8]},{"inflate":0,"mirror":false}]}]"#)).unwrap();
    let b = &models[0].bones[0];
    assert_eq!(b.cubes[0].uv, Uv::Box { offset: [7., 8.] });
    assert_eq!(b.cubes[0].effective_inflate(b), 2.);
    assert!(b.cubes[0].effective_mirror(b));
    assert_eq!(b.cubes[1].effective_inflate(b), 0.);
    assert!(!b.cubes[1].effective_mirror(b));
    assert_eq!(b.locators[1].1, [4., 5., 6.]);
    assert_eq!(b.locators[0].1, [1., 2., 3.]);
}
#[test]
fn faces_and_order() {
    let m = parse_geo(&document(r#"[{"name":"child","parent":"root","cubes":[{"size":[2,3,4],"uv":{"north":{"uv":[1,2]},"up":{"uv":[3,4],"uv_size":[-2,4],"material_instance":"test"}}}]},{"name":"root"},{"name":"other"}]"#)).unwrap();
    assert_eq!(m[0].bones_parent_first(), vec![1, 0, 2]);
    let Uv::PerFace(f) = &m[0].bones[0].cubes[0].uv else {
        panic!("expected faces")
    };
    assert_eq!(f.north.as_ref().unwrap().uv_size, [2., 3.]);
    assert_eq!(f.up.as_ref().unwrap().uv_size, [-2., 4.]);
    assert!(f.south.is_none());
    assert!(horizon_core_api_pure::bedrock::geo::find(&m, "geometry.test").is_some());
}
#[test]
fn failures_have_paths() {
    let cases = [
        (
            r#"[{"name":"x","parent":"missing"}]"#,
            "minecraft:geometry[0].bones[0].parent",
        ),
        (
            r#"[{"name":"x"},{"name":"x"}]"#,
            "minecraft:geometry[0].bones[1].name",
        ),
        (
            r#"[{"name":"x","inflate":"bad"}]"#,
            "minecraft:geometry[0].bones[0].inflate",
        ),
        (
            r#"[{"name":"x","poly_mesh":{}}]"#,
            "minecraft:geometry[0].bones[0].poly_mesh.positions",
        ),
        (
            r#"[{"name":"x","texture_meshes":[]}]"#,
            "minecraft:geometry[0].bones[0].texture_meshes",
        ),
    ];
    for (bones, path) in cases {
        assert_eq!(parse_geo(&document(bones)).unwrap_err().path, path);
    }
    assert!(
        parse_geo(&document(
            r#"[{"name":"x","parent":"y"},{"name":"y","parent":"x"}]"#
        ))
        .unwrap_err()
        .message
        .contains("cycle")
    );
    assert!(parse_geo("{").unwrap_err().path.contains("line"));
}

#[test]
fn legacy_geometry() {
    let models = parse_geo(r#"{"format_version":"1.8.0","geometry.old":{"texturewidth":128,"textureheight":32,"bones":[{"name":"root","pivot":[1,2,3],"rotation":[4,5,6],"mirror":true,"cubes":[{"origin":[0,0,0],"size":[1,2,3],"uv":[4,5]}]}]},"geometry.second":{"bones":[]}}"#).unwrap();
    assert_eq!(models.len(), 2);
    assert_eq!(models[0].identifier, "geometry.old");
    assert_eq!((models[0].texture_width, models[0].texture_height), (128., 32.));
    let b = &models[0].bones[0];
    assert_eq!(b.pivot, [1.,2.,3.]);
    assert_eq!(b.rotation, [4.,5.,6.]);
    assert!(b.mirror);
    assert_eq!(b.cubes[0].uv, Uv::Box { offset: [4.,5.] });
}

#[test]
fn mesh_rejects_different_vertex_normals_with_path() {
    let data = document(r#"[{"name":"b","poly_mesh":{"positions":[[0,0,0]],"normals":[[0,0,1],[0,1,0]],"uvs":[[0,0]],"polys":[[[0,0,0],[0,1,0],[0,0,0]]]}}]"#);
    assert_eq!(parse_geo(&data).unwrap_err().path, "minecraft:geometry[0].bones[0].poly_mesh.polys[0][1]");
}

#[test]
fn negative_extent_is_normalised() {
    let m = parse_geo(&document(r#"[{"name":"x","cubes":[{"origin":[2,0,0],"size":[-2,1,3]}]}]"#)).unwrap();
    assert_eq!(m[0].bones[0].cubes[0].bounds(), ([0., 0., 0.], [2., 1., 3.]));
}
