//! Bake Bedrock geometry into Java model parts.
//!
//! Coordinate conversions follow Blockbench's `bedrock.js` import (lines
//! 696–770) and `java/modded_entity.ts` export (lines 553–604). Box faces
//! follow the vanilla `ModelPart.Cube` algorithm, as in Horizon SDK's
//! `CubeDefinition::bake_into` (LGPL-3.0-or-later).

use super::geo::{Bone, Cube, Geometry, Uv};

/// A vertex in texels with normalized texture coordinates.
#[derive(Debug, Clone, PartialEq)]
pub struct Vertex {
    pub pos: [f32; 3],
    pub u: f32,
    pub v: f32,
}

/// A quad with four vertices and a face normal.
#[derive(Debug, Clone, PartialEq)]
pub struct Quad {
    pub vertices: [Vertex; 4],
    pub normal: [f32; 3],
}

/// A part's translation in texels and rotation in radians.
#[derive(Debug, Clone, PartialEq)]
pub struct Pose {
    pub pos: [f32; 3],
    pub rot: [f32; 3],
}

/// A baked model part and its children.
#[derive(Debug, Clone, PartialEq)]
pub struct BakedPart {
    pub name: String,
    pub pose: Pose,
    pub quads: Vec<Quad>,
    pub children: Vec<BakedPart>,
}

/// A geometry baking error associated with a bone.
#[derive(Debug, Clone, PartialEq)]
pub struct BakeError {
    pub bone: String,
    pub message: String,
}

fn error(bone: &str, message: &str) -> BakeError {
    BakeError {
        bone: bone.to_owned(),
        message: message.to_owned(),
    }
}

/// Bake a geometry model into a synthetic root part.
pub fn bake(geo: &Geometry) -> Result<BakedPart, BakeError> {
    let mut root = BakedPart {
        name: "root".into(),
        pose: Pose {
            pos: [0.; 3],
            rot: [0.; 3],
        },
        quads: Vec::new(),
        children: Vec::new(),
    };
    // Geometry can also be constructed directly, so reject invalid hierarchies.
    for (i, bone) in geo.bones.iter().enumerate() {
        if geo.bones[..i].iter().any(|b| b.name == bone.name) {
            return Err(error(&bone.name, "duplicate bone name"));
        }
        if let Some(parent) = &bone.parent {
            if !geo.bones.iter().any(|b| &b.name == parent) {
                return Err(error(&bone.name, "parent bone does not exist"));
            }
        }
    }
    if geo.bones_parent_first().len() != geo.bones.len() {
        let bone = geo
            .bones
            .iter()
            .find(|b| b.parent.is_some())
            .map_or("", |b| b.name.as_str());
        return Err(error(bone, "bone hierarchy contains a cycle"));
    }
    for bone in geo.bones.iter().filter(|b| b.parent.is_none()) {
        root.children.push(bake_bone(geo, bone, None, 2)?);
    }
    Ok(root)
}

fn relative(p: [f32; 3], q: [f32; 3]) -> [f32; 3] {
    [p[0] - q[0], q[1] - p[1], p[2] - q[2]]
}

fn bake_bone(
    geo: &Geometry,
    bone: &Bone,
    parent: Option<[f32; 3]>,
    depth: usize,
) -> Result<BakedPart, BakeError> {
    if depth > 15 {
        return Err(error(&bone.name, "part tree depth exceeds 15"));
    }
    let mut part = BakedPart {
        name: bone.name.clone(),
        pose: Pose {
            pos: parent.map_or([bone.pivot[0], 24. - bone.pivot[1], bone.pivot[2]], |p| {
                relative(bone.pivot, p)
            }),
            rot: bone.rotation.map(f32::to_radians),
        },
        quads: Vec::new(),
        children: Vec::new(),
    };
    let mut rotated = 0;
    for cube in &bone.cubes {
        if let Some(rotation) = cube.rotation.filter(|r| r.iter().any(|&v| v != 0.)) {
            if depth + 1 > 15 {
                return Err(error(&bone.name, "part tree depth exceeds 15"));
            }
            rotated += 1;
            let pivot = cube.pivot.unwrap_or(bone.pivot);
            part.children.push(BakedPart {
                name: format!("{}_r{rotated}", bone.name),
                pose: Pose {
                    pos: relative(pivot, bone.pivot),
                    rot: rotation.map(f32::to_radians),
                },
                quads: bake_cube(geo, bone, cube, pivot),
                children: Vec::new(),
            });
        } else {
            part.quads.extend(bake_cube(geo, bone, cube, bone.pivot));
        }
    }
    // Bedrock poly_mesh stores per-vertex indices and optionally normalized UVs
    // (GeckoLib `GeometryPolyMesh`). Reflect Y as for cube positions; reverse
    // winding to preserve the outward normal after the reflection.
    for poly in &bone.poly_mesh {
        if !(3..=4).contains(&poly.positions.len()) || poly.positions.len() != poly.uvs.len() {
            return Err(error(&bone.name, "poly_mesh must contain triangles or quads with matching UVs"));
        }
        let mut vertices: Vec<_> = poly.positions.iter().zip(&poly.uvs).map(|(&pos, &uv)| Vertex {
            pos: relative(pos, bone.pivot),
            u: if poly.normalized_uvs { uv[0] } else { uv[0] / geo.texture_width },
            v: if poly.normalized_uvs { uv[1] } else { uv[1] / geo.texture_height },
        }).collect();
        if vertices.len() == 3 { vertices.push(vertices[2].clone()); }
        vertices.reverse();
        part.quads.push(Quad {
            vertices: vertices.try_into().map_err(|_| error(&bone.name, "invalid polygon"))?,
            normal: [poly.normal[0], -poly.normal[1], poly.normal[2]],
        });
    }
    for child in geo
        .bones
        .iter()
        .filter(|b| b.parent.as_deref() == Some(&bone.name))
    {
        part.children
            .push(bake_bone(geo, child, Some(bone.pivot), depth + 1)?);
    }
    Ok(part)
}

fn bake_cube(geo: &Geometry, bone: &Bone, cube: &Cube, pivot: [f32; 3]) -> Vec<Quad> {
    let (min, max) = cube.bounds();
    let [w, h, d] = [0, 1, 2].map(|i| max[i] - min[i]);
    let g = cube.effective_inflate(bone);
    let (mut x0, mut x1) = (min[0] - pivot[0] - g, max[0] - pivot[0] + g);
    let (y0, y1) = (pivot[1] - max[1] - g, pivot[1] - min[1] + g);
    let (z0, z1) = (min[2] - pivot[2] - g, max[2] - pivot[2] + g);
    let mirror = cube.effective_mirror(bone);
    if mirror {
        std::mem::swap(&mut x0, &mut x1);
    }
    let corners = [
        [x0, y0, z0],
        [x1, y0, z0],
        [x1, y1, z0],
        [x0, y1, z0],
        [x0, y0, z1],
        [x1, y0, z1],
        [x1, y1, z1],
        [x0, y1, z1],
    ];
    let rectangles: [Option<[f32; 4]>; 6] = match &cube.uv {
        Uv::Box { offset: [u, v] } => {
            let (u1, u2, u3, u4, u5) = (
                u + d,
                u + d + w,
                u + d + w + w,
                u + d + w + d,
                u + d + w + d + w,
            );
            let (v1, v2) = (v + d, v + d + h);
            [
                Some([u1, *v, u2, v1]),
                Some([u2, v1, u3, *v]),
                Some([*u, v1, u1, v2]),
                Some([u1, v1, u2, v2]),
                Some([u2, v1, u4, v2]),
                Some([u4, v1, u5, v2]),
            ]
        }
        Uv::PerFace(f) => {
            let rect = |face: &Option<super::geo::Face>| {
                face.as_ref().map(|f| {
                    [
                        f.uv[0],
                        f.uv[1],
                        f.uv[0] + f.uv_size[0],
                        f.uv[1] + f.uv_size[1],
                    ]
                })
            };
            // Rectangles are used as written. Blockbench stores `up` and `down` with the corner and
            // a signed size (bedrock.js, codec export: `uv += uv_size; uv_size *= -1`), so the
            // vertical flip vanilla gives the Java Up face already arrives as a negative `uv_size`.
            [
                rect(&f.up),
                rect(&f.down),
                rect(&f.east),
                rect(&f.north),
                rect(&f.west),
                rect(&f.south),
            ]
        }
    };
    let indices = [
        [5, 4, 0, 1],
        [2, 3, 7, 6],
        [0, 4, 7, 3],
        [1, 0, 3, 2],
        [5, 1, 2, 6],
        [4, 5, 6, 7],
    ];
    let normals = [
        [0., -1., 0.],
        [0., 1., 0.],
        [-1., 0., 0.],
        [0., 0., -1.],
        [1., 0., 0.],
        [0., 0., 1.],
    ];
    let mut quads = Vec::new();
    let rotations = match &cube.uv {
        Uv::Box { .. } => [0; 6],
        Uv::PerFace(f) => [&f.up, &f.down, &f.east, &f.north, &f.west, &f.south]
            .map(|face| face.as_ref().map_or(0, |f| f.uv_rotation)),
    };
    for i in 0..6 {
        if let Some([ua, va, ub, vb]) = rectangles[i] {
            // GeckoLib `UvFaceRotation::createRotatedUvs`: rotate the four UV corners, not positions.
            let mut uv = [[ub, va], [ua, va], [ua, vb], [ub, vb]];
            uv.rotate_left(((rotations[i] / 90) % 4) as usize);
            let mut vertices = std::array::from_fn(|k| Vertex {
                pos: corners[indices[i][k]],
                u: uv[k][0] / geo.texture_width,
                v: uv[k][1] / geo.texture_height,
            });
            let mut normal = normals[i];
            if mirror {
                vertices.reverse();
                normal[0] = -normal[0];
            }
            quads.push(Quad { vertices, normal });
        }
    }
    quads
}
