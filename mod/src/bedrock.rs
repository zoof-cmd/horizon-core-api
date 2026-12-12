//! Blockbench/GeckoLib models and animations on Horizon's `ModelPart`.
//!
//! Parse with [`geo::parse_geo`] and [`animation::parse`] (best inside a client reload listener,
//! so resource packs can replace the files), bake once with [`bake_model`], and pose each frame
//! with [`apply_animation`] after `reset_all_poses`. Conversions are documented in
//! `pure::bedrock::bake`; animation values use the same axes as the bones they move.
pub use crate::pure::bedrock::{animation, bake, geo, molang};
use animation::Animation;
use mod_api::{ModelPart, ModelPolygon, ModelVertex, PartPose};
use molang::MolangContext;

/// Bake a parsed geometry into a model part tree rooted at a part named `root`.
pub fn bake_model(geometry: &geo::Geometry) -> Result<ModelPart, bake::BakeError> {
    bake::bake(geometry).map(|part| to_model_part(&part))
}

fn to_model_part(part: &bake::BakedPart) -> ModelPart {
    let polygons = part.quads.iter().map(|q| {
        ModelPolygon::new(q.vertices.clone().map(|v| ModelVertex::new(v.pos, v.u, v.v)), q.normal)
    }).collect();
    let children = part.children.iter().map(|c| (c.name.clone(), to_model_part(c))).collect();
    let [x, y, z] = part.pose.pos;
    let [rx, ry, rz] = part.pose.rot;
    ModelPart::new(polygons, children, PartPose::offset_and_rotation(x, y, z, rx, ry, rz))
}

fn find<'a>(part: &'a mut ModelPart, name: &str) -> Option<&'a mut ModelPart> {
    // Breadth first, as `ModelPart.createPartLookup` resolves names.
    if part.get_child(name).is_some() {
        return part.get_child_mut(name);
    }
    for (_, child) in part.children_mut() {
        if let Some(found) = find(child, name) {
            return Some(found);
        }
    }
    None
}

/// Add the animation's pose at animation time `t` (seconds) to the parts named by its bones.
/// Call after `reset_all_poses`. Rotation is in degrees in the file and becomes radians; position
/// flips Y as the bone pivots do; scale multiplies. Bones the model lacks are skipped.
pub fn apply_animation(root: &mut ModelPart, animation: &Animation, t: f32, ctx: &mut dyn MolangContext) {
    for (name, bone) in &animation.bones {
        let Some(part) = find(root, name) else { continue };
        if let Some(c) = &bone.rotation {
            part.offset_rotation(c.sample_with(t, ctx).map(f32::to_radians));
        }
        if let Some(c) = &bone.position {
            let [x, y, z] = c.sample_with(t, ctx);
            part.offset_pos([x, -y, z]);
        }
        if let Some(c) = &bone.scale {
            let [x, y, z] = c.sample_with(t, ctx);
            part.x_scale *= x;
            part.y_scale *= y;
            part.z_scale *= z;
        }
    }
}
