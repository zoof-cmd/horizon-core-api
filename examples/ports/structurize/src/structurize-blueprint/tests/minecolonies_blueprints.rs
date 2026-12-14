//! Reads every blueprint shipped with MineColonies and checks a write/read round trip.
//! Runs only when `MINECOLONIES_BLUEPRINTS` points at
//! `minecolonies/src/main/resources/blueprints`; otherwise it is skipped.

use structurize_blueprint::Blueprint;

#[test]
fn all_minecolonies_blueprints_round_trip() {
    let Ok(dir) = std::env::var("MINECOLONIES_BLUEPRINTS") else {
        eprintln!("MINECOLONIES_BLUEPRINTS not set, skipping");
        return;
    };
    let mut stack = vec![std::path::PathBuf::from(dir)];
    let mut count = 0;
    while let Some(d) = stack.pop() {
        for entry in std::fs::read_dir(&d).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().is_some_and(|e| e == "blueprint") {
                let bp = Blueprint::read_file(&path)
                    .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
                let back = Blueprint::from_bytes(&bp.to_bytes().unwrap()).unwrap();
                let mut expected = bp.clone();
                expected.stored_primary_offset = Some(bp.primary_offset());
                assert_eq!(back, expected, "{}", path.display());
                count += 1;
            }
        }
    }
    assert!(count > 0, "no blueprints found");
    eprintln!("checked {count} blueprints");
}

/// Four quarter turns and two mirrors must give back the original blueprint.
#[test]
fn all_minecolonies_blueprints_transform_back() {
    use structurize_blueprint::{Rotation, RotationMirror};
    let Ok(dir) = std::env::var("MINECOLONIES_BLUEPRINTS") else {
        eprintln!("MINECOLONIES_BLUEPRINTS not set, skipping");
        return;
    };
    let mut stack = vec![std::path::PathBuf::from(dir)];
    let (mut count, mut with_void, mut with_entities) = (0, 0, 0);
    while let Some(d) = stack.pop() {
        for entry in std::fs::read_dir(&d).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            if path.extension().is_none_or(|e| e != "blueprint") {
                continue;
            }
            let original = Blueprint::read_file(&path).unwrap();
            if original
                .palette
                .iter()
                .any(|s| s.name == "minecraft:structure_void")
            {
                // structure void positions are dropped by rotation, as in Structurize
                with_void += 1;
                continue;
            }
            if !original.entities.is_empty() {
                with_entities += 1;
            }

            let mut bp = original.clone();
            for _ in 0..4 {
                bp.transform_relative(RotationMirror::new(Rotation::Clockwise90, false));
            }
            assert_eq!(bp.rotation_mirror, RotationMirror::NONE);
            assert_same(&original, &bp, &path, "4 x 90°");

            let mut bp = original.clone();
            bp.set_rotation_mirror(RotationMirror::new(Rotation::Clockwise90, true));
            bp.set_rotation_mirror(RotationMirror::NONE);
            // decoration controllers and plantation fields only ever set `mirror=true`
            let mut expected = original.clone();
            for s in &mut expected.palette {
                if matches!(
                    s.name.as_str(),
                    "minecolonies:decorationcontroller" | "minecolonies:blockhutplantationfield"
                ) && let Some(m) = s.properties.get_mut("mirror")
                {
                    *m = "true".into();
                }
            }
            // vanilla stair mirroring is not an involution for corner shapes; ignore `shape` there
            let rules = structurize_blueprint::DefaultBlockTransform::default();
            let strip = |b: &mut Blueprint| {
                for s in &mut b.palette {
                    if s.properties.contains_key("half")
                        && s.properties
                            .get("shape")
                            .is_some_and(|v| v.contains("left") || v.contains("right"))
                    {
                        s.properties.remove("shape");
                    }
                    // blocks whose class does not mirror end up turned around, as in Structurize
                    if rules.kind(&s.name) != structurize_blueprint::TransformKind::Vanilla {
                        s.properties.remove("facing");
                    }
                }
            };
            strip(&mut bp);
            strip(&mut expected);
            assert_same(&expected, &bp, &path, "mirror + rotate and back");
            count += 1;
        }
    }
    assert!(count > 0, "no blueprints found");
    eprintln!(
        "checked {count} blueprints ({with_entities} with entities), skipped {with_void} with structure_void"
    );
}

fn assert_same(a: &Blueprint, b: &Blueprint, path: &std::path::Path, what: &str) {
    let p = path.display();
    assert_eq!(a.size(), b.size(), "{p}: {what}: size");
    for (i, (x, y)) in a.palette.iter().zip(&b.palette).enumerate() {
        assert_eq!(x, y, "{p}: {what}: palette #{i}");
    }
    assert_eq!(
        a.palette.len(),
        b.palette.len(),
        "{p}: {what}: palette size"
    );
    let (sx, sy, sz) = a.size();
    for y in 0..sy {
        for z in 0..sz {
            for x in 0..sx {
                assert_eq!(
                    a.palette_index_at(x, y, z),
                    b.palette_index_at(x, y, z),
                    "{p}: {what}: block at {x},{y},{z}"
                );
            }
        }
    }
    assert_eq!(
        a.primary_offset(),
        b.primary_offset(),
        "{p}: {what}: anchor"
    );
    // Files store te x/y/z as shorts; Structurize rewrites them as ints, like this port.
    let norm = |tes: &[structurize_blueprint::Compound]| -> Vec<structurize_blueprint::Compound> {
        tes.iter()
            .map(|te| {
                let mut te = te.clone();
                if let Some(pos) = structurize_blueprint::te_pos(&te) {
                    for (k, v) in [("x", pos.x), ("y", pos.y), ("z", pos.z)] {
                        te.insert(k.into(), fastnbt::Value::Int(v));
                    }
                }
                te
            })
            .collect()
    };
    let (ta, tb) = (norm(&a.tile_entities), norm(&b.tile_entities));
    for (i, (x, y)) in ta.iter().zip(&tb).enumerate() {
        assert_eq!(x, y, "{p}: {what}: tile entity #{i}");
    }
    assert_eq!(ta.len(), tb.len(), "{p}: {what}: tile entity count");
    assert_eq!(
        a.entities.len(),
        b.entities.len(),
        "{p}: {what}: entity count"
    );
    for (ea, eb) in a.entities.iter().zip(&b.entities) {
        // hanging entities get their yaw recomputed from their facing when loaded
        let hanging = ea.contains_key("Facing") || ea.contains_key("facing");
        for (k, va) in ea {
            if hanging && k == "Rotation" {
                continue;
            }
            assert!(
                approx_eq(va, &eb[k]),
                "{p}: {what}: entity field {k}: {va:?} vs {:?}",
                eb[k]
            );
        }
    }
}

fn approx_eq(a: &fastnbt::Value, b: &fastnbt::Value) -> bool {
    use fastnbt::Value::*;
    match (a, b) {
        (Double(x), Double(y)) => (x - y).abs() < 1e-9,
        (Float(x), Float(y)) => {
            let d = (x - y).rem_euclid(360.0);
            !(1e-3..=360.0 - 1e-3).contains(&d)
        }
        (List(x), List(y)) => x.len() == y.len() && x.iter().zip(y).all(|(a, b)| approx_eq(a, b)),
        _ => a == b,
    }
}
