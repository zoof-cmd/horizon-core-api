//! Chunk selection for Java's building claim rules.

fn claim_radius(kind: &str, level: i32, towers_at_least_four: bool) -> i32 {
    match kind {
        "minecolonies:barrackstower" => 0,
        "minecolonies:barracks" if level > 0 => if towers_at_least_four { 3 } else { 2 },
        "minecolonies:barracks" => 0,
        "minecolonies:townhall" => match level { 1 | 2 => 1, 3 => 2, 4 => 3, 5 => 5, _ => 0 },
        "minecolonies:guardtower" => match level { 1 => 2, 2 | 3 => 3, 4 => 4, 5 => 5, _ => 0 },
        "minecolonies:gatehouse" => match level { 1 | 2 => 1, 3 => 2, _ => 0 },
        _ => match level { 1..=3 => 1, 4 | 5 => 2, _ => 0 },
    }
}

fn chunks(
    anchor: [i32; 3],
    radius: i32,
    corners: Option<([i32; 3], [i32; 3])>,
    colony_center: [i32; 3],
    max_size: i32,
) -> Result<std::collections::BTreeSet<[i32; 2]>, &'static str> {
    if !(0..=250).contains(&max_size) || !(0..=5).contains(&radius) {
        return Err("invalid claim range");
    }
    let mut result = std::collections::BTreeSet::new();
    let center = [colony_center[0].div_euclid(16), colony_center[2].div_euclid(16)];
    for chunk in crate::colony_creation::claim_chunks(anchor, radius) {
        let dx = i128::from(chunk[0]) - i128::from(center[0]);
        let dz = i128::from(chunk[1]) - i128::from(center[1]);
        if max_size == 0 || dx * dx + dz * dz <= i128::from(max_size).pow(2) {
            result.insert(chunk);
        }
    }
    if let Some((a, b)) = corners {
        let a = [a[0].div_euclid(16), a[2].div_euclid(16)];
        let b = [b[0].div_euclid(16), b[2].div_euclid(16)];
        let mut min = [a[0].min(b[0]), a[1].min(b[1])];
        let mut max = [a[0].max(b[0]), a[1].max(b[1])];
        if max_size != 0 {
            for axis in 0..2 {
                min[axis] = min[axis].max(center[axis] - max_size - 1);
                max[axis] = max[axis].min(center[axis] + max_size + 1);
            }
        }
        let width = (i64::from(max[0]) - i64::from(min[0]) + 1).max(0);
        let height = (i64::from(max[1]) - i64::from(min[1]) + 1).max(0);
        if width * height > 1_000_000 { return Err("claim box too large"); }
        for x in min[0]..=max[0] {
            for z in min[1]..=max[1] {
                let dx = i128::from(x) * 16 - i128::from(colony_center[0]);
                let dz = i128::from(z) * 16 - i128::from(colony_center[2]);
                if max_size == 0 || dx * dx + dz * dz <= (i128::from(max_size) * 16).pow(2) {
                    result.insert([x, z]);
                }
            }
        }
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn building_types_use_java_level_radii() {
        assert_eq!(claim_radius("minecolonies:builder", 0, true), 0);
        assert_eq!(claim_radius("minecolonies:builder", 3, true), 1);
        assert_eq!(claim_radius("minecolonies:builder", 4, true), 2);
        assert_eq!(claim_radius("minecolonies:townhall", 5, true), 5);
        assert_eq!(claim_radius("minecolonies:guardtower", 2, true), 3);
        assert_eq!(claim_radius("minecolonies:gatehouse", 3, true), 2);
        assert_eq!(claim_radius("minecolonies:barrackstower", 5, true), 0);
        assert_eq!(claim_radius("minecolonies:barracks", 1, false), 2);
        assert_eq!(claim_radius("minecolonies:barracks", 1, true), 3);
    }

    #[test]
    fn chunks_union_square_and_corners_with_negative_coordinates() {
        let selected = chunks([-1, 64, 0], 1, Some(([-33, 1, 0], [0, 90, 16])), [0, 64, 0], 20).unwrap();
        assert!(selected.contains(&[-3, 0]));
        assert!(selected.contains(&[-1, -1]));
        assert!(selected.contains(&[0, 1]));
        assert_eq!(selected.len(), 11);
    }
}
