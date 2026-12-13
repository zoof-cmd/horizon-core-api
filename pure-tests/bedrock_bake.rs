use horizon_core_api_pure::bedrock::bake::{Vertex, bake};
use horizon_core_api_pure::bedrock::geo::{Bone, Cube, Face, Faces, Geometry, Uv};

fn bone(name: &str, parent: Option<&str>, pivot: [f32; 3]) -> Bone {
    Bone {
        name: name.into(),
        parent: parent.map(str::to_owned),
        pivot,
        rotation: [0.; 3],
        mirror: false,
        inflate: 0.,
        cubes: vec![],
        poly_mesh: vec![],
        locators: vec![],
    }
}
fn cube() -> Cube {
    Cube {
        origin: [-4., 12., -2.],
        size: [8., 12., 4.],
        inflate: None,
        mirror: None,
        pivot: None,
        rotation: None,
        uv: Uv::Box { offset: [16., 16.] },
    }
}
fn geometry(bones: Vec<Bone>) -> Geometry {
    Geometry {
        identifier: "test".into(),
        texture_width: 64.,
        texture_height: 64.,
        visible_bounds: None,
        bones,
    }
}
fn single(cube: Cube) -> Geometry {
    let mut b = bone("bone", None, [0., 24., 0.]);
    b.cubes.push(cube);
    geometry(vec![b])
}
fn face(x: f32, y: f32, w: f32, h: f32) -> Option<Face> {
    Some(Face {
        uv: [x, y],
        uv_size: [w, h],
        uv_rotation: 0,
        material_instance: None,
    })
}

#[test]
fn per_face_uv_rotations() {
    for (angle, expected) in [
        (0, [[3., 2.], [1., 2.], [1., 6.], [3., 6.]]),
        (90, [[1., 2.], [1., 6.], [3., 6.], [3., 2.]]),
        (180, [[1., 6.], [3., 6.], [3., 2.], [1., 2.]]),
        (270, [[3., 6.], [3., 2.], [1., 2.], [1., 6.]]),
    ] {
        let json = format!(r#"{{"format_version":"1.12.0","minecraft:geometry":[{{"description":{{"identifier":"g","texture_width":1,"texture_height":1}},"bones":[{{"name":"b","cubes":[{{"size":[1,1,1],"uv":{{"north":{{"uv":[1,2],"uv_size":[2,4],"uv_rotation":{angle}}}}}}}]}}]}}]}}"#);
        let g = horizon_core_api_pure::bedrock::geo::parse_geo(&json).unwrap();
        let baked = bake(&g[0]).unwrap();
        assert_eq!(baked.children[0].quads[0].vertices.each_ref().map(|v| [v.u, v.v]), expected);
    }
}

#[test]
fn poly_mesh_tri_quad_and_uv_units() {
    for normalized in [true, false] {
        let uv = if normalized { "[[0,0],[1,0],[1,1],[0,1]]" } else { "[[0,0],[64,0],[64,64],[0,64]]" };
        let json = format!(r#"{{"format_version":"1.12.0","minecraft:geometry":[{{"description":{{"identifier":"g"}},"bones":[{{"name":"b","pivot":[0,24,0],"poly_mesh":{{"normalized_uvs":{normalized},"positions":[[0,24,0],[1,24,0],[1,23,0],[0,23,0]],"normals":[[0,0,1]],"uvs":{uv},"polys":[[[0,0,0],[1,0,1],[2,0,2]],[[0,0,0],[1,0,1],[2,0,2],[3,0,3]]]}}}}]}}]}}"#);
        let g = horizon_core_api_pure::bedrock::geo::parse_geo(&json).unwrap();
        let baked = bake(&g[0]).unwrap();
        let quads = &baked.children[0].quads;
        assert_eq!(quads.len(), 2);
        assert_eq!(quads[0].vertices[0], quads[0].vertices[1]);
        assert_eq!((quads[1].vertices[0].u, quads[1].vertices[0].v), (0., 1.));
        assert_eq!(quads[1].vertices[0].pos, [0., 1., 0.]);
        assert_eq!(quads[1].normal, [0., -0., 1.]);
    }
}

#[test]
fn bone_poses() {
    let parent = bone("parent", None, [0., 24., 0.]);
    let mut child = bone("child", Some("parent"), [2., 20., -1.]);
    child.rotation = [90., 0., 0.];
    let root = bake(&geometry(vec![child, parent])).unwrap();
    assert_eq!(root.pose.pos, [0.; 3]);
    assert!(root.quads.is_empty());
    assert_eq!(root.children[0].pose.pos, [0.; 3]);
    let child = &root.children[0].children[0];
    // [2-0, -(20-24), -1-0] and 90° = π/2.
    assert_eq!(child.pose.pos, [2., 4., -1.]);
    assert_eq!(child.pose.rot, [std::f32::consts::FRAC_PI_2, 0., 0.]);
}

#[test]
fn box_north_vertices_and_uv() {
    let root = bake(&single(cube())).unwrap();
    let quads = &root.children[0].quads;
    assert_eq!(quads.len(), 6);
    // Start [-4, -(12+12)+24, -2] = [-4,0,-2], end [4,12,2].
    // North: u1=16+4=20, u2=28, v1=20, v2=32.
    assert_eq!(quads[3].normal, [0., 0., -1.]);
    assert_eq!(
        quads[3].vertices,
        [
            Vertex {
                pos: [4., 0., -2.],
                u: 28. / 64.,
                v: 20. / 64.
            },
            Vertex {
                pos: [-4., 0., -2.],
                u: 20. / 64.,
                v: 20. / 64.
            },
            Vertex {
                pos: [-4., 12., -2.],
                u: 20. / 64.,
                v: 32. / 64.
            },
            Vertex {
                pos: [4., 12., -2.],
                u: 28. / 64.,
                v: 32. / 64.
            },
        ]
    );
}

#[test]
fn box_and_per_face_layout_agree() {
    let a = cube();
    let mut b = a.clone();
    // u=v=16, w=8, h=12, d=4. These are the per-face rectangles Blockbench writes when a box-UV
    // cube is converted: `down` starts at (u+d+w, v+d) = (28, 20) with size (w, -d) = (8, -4).
    b.uv = Uv::PerFace(Faces {
        up: face(20., 16., 8., 4.),
        down: face(28., 20., 8., -4.),
        east: face(16., 20., 4., 12.),
        north: face(20., 20., 8., 12.),
        west: face(28., 20., 4., 12.),
        south: face(32., 20., 8., 12.),
    });
    assert_eq!(bake(&single(a)).unwrap(), bake(&single(b)).unwrap());
}

#[test]
fn mirror_swaps_x_reverses_vertices_and_inverts_normal_x() {
    let normal = bake(&single(cube())).unwrap();
    let mut c = cube();
    c.mirror = Some(true);
    let mirrored = bake(&single(c)).unwrap();
    for (a, b) in normal.children[0]
        .quads
        .iter()
        .zip(&mirrored.children[0].quads)
    {
        assert_eq!(b.normal, [-a.normal[0], a.normal[1], a.normal[2]]);
        for i in 0..4 {
            let original = &a.vertices[3 - i];
            let actual = &b.vertices[i];
            assert_eq!(
                actual.pos,
                [-original.pos[0], original.pos[1], original.pos[2]]
            );
            assert_eq!((actual.u, actual.v), (original.u, original.v));
        }
    }
}

#[test]
fn inflate_expands_positions_without_changing_uv() {
    let normal = bake(&single(cube())).unwrap();
    let mut c = cube();
    c.inflate = Some(1.);
    let inflated = bake(&single(c)).unwrap();
    let a = &normal.children[0].quads[3].vertices;
    let b = &inflated.children[0].quads[3].vertices;
    // North z=-2 becomes -3; x=-4/4 becomes -5/5; y=0/12 becomes -1/13.
    assert_eq!(b[0].pos, [5., -1., -3.]);
    assert_eq!(b[2].pos, [-5., 13., -3.]);
    for i in 0..4 {
        assert_eq!((a[i].u, a[i].v), (b[i].u, b[i].v));
    }
}

#[test]
fn rotated_cube_has_child_pose() {
    let mut c = cube();
    c.pivot = Some([2., 20., -1.]);
    c.rotation = Some([90., 0., 0.]);
    let root = bake(&single(c)).unwrap();
    let b = &root.children[0];
    assert!(b.quads.is_empty());
    let child = &b.children[0];
    assert_eq!(child.name, "bone_r1");
    // [2-0, -(20-24), -1-0].
    assert_eq!(child.pose.pos, [2., 4., -1.]);
    assert_eq!(child.pose.rot, [std::f32::consts::FRAC_PI_2, 0., 0.]);
    assert_eq!(child.quads.len(), 6);
}

#[test]
fn negative_size_has_identical_bounds() {
    let a = cube();
    let mut b = a.clone();
    b.origin = [4., 24., 2.];
    b.size = [-8., -12., -4.];
    assert_eq!(bake(&single(a)).unwrap(), bake(&single(b)).unwrap());
}

#[test]
fn depth_limit_includes_root_and_rotated_parts() {
    let bones: Vec<_> = (0..14)
        .map(|i| {
            let name = format!("b{i}");
            let parent = (i > 0).then(|| format!("b{}", i - 1));
            bone(&name, parent.as_deref(), [0.; 3])
        })
        .collect();
    assert!(bake(&geometry(bones.clone())).is_ok());
    let mut too_deep = bones.clone();
    too_deep.push(bone("b14", Some("b13"), [0.; 3]));
    assert_eq!(bake(&geometry(too_deep)).unwrap_err().bone, "b14");
    let mut with_rotation = bones;
    let mut c = cube();
    c.rotation = Some([0., 1., 0.]);
    with_rotation[13].cubes.push(c);
    assert_eq!(bake(&geometry(with_rotation)).unwrap_err().bone, "b13");
}
