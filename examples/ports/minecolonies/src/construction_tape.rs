//! ConstructionTapeHelper.removeConstructionTape for saved building corners.
use mod_api::{LevelRef, ServerHost};

pub(crate) fn known_corners(a: [i32; 3], b: [i32; 3]) -> bool {
    a != [0, 0, 0] && b != [0, 0, 0]
}

fn columns(a: [i32; 3], b: [i32; 3]) -> Option<(Vec<[i32; 2]>, i32, i32)> {
    let x1 = a[0].checked_sub(1)?;
    let x2 = b[0].checked_add(1)?;
    let z1 = a[2].checked_sub(1)?;
    let z2 = b[2].checked_add(1)?;
    let min_y = a[1].min(b[1]).checked_sub(5)?;
    let max_y = a[1].max(b[1]).checked_add(1)?;
    let x_min = x1.min(x2);
    let x_max = x1.max(x2);
    let z_min = z1.min(z2);
    let z_max = z1.max(z2);
    let x_count = i64::from(x_max) - i64::from(x_min) + 1;
    let z_count = i64::from(z_max) - i64::from(z_min) + 1;
    let height = i64::from(max_y) - i64::from(min_y) + 1;
    if (2 * (x_count + z_count) + 4).checked_mul(height)? > 100_000 {
        return None;
    }
    let mut result = Vec::new();
    for x in x_min..=x_max {
        result.push([x, z1]);
        result.push([x, z2]);
    }
    for z in z_min..=z_max {
        result.push([x1, z]);
        result.push([x2, z]);
    }
    result.extend([[x1, z1], [x1, z2], [x2, z1], [x2, z2]]);
    Some((result, min_y, max_y))
}

pub(crate) fn remove(
    host: &mut dyn ServerHost,
    level: LevelRef,
    a: [i32; 3],
    b: [i32; 3],
) -> Result<(), String> {
    let (columns, min_y, max_y) = columns(a, b).ok_or("invalid or excessive tape bounds")?;
    let air = host
        .block_state_id("minecraft:air")
        .ok_or("air state unavailable")?;
    for [x, z] in columns {
        for y in min_y..=max_y {
            let pos = [x, y, z];
            let state = level
                .block_state(host, pos)
                .ok_or("tape chunk unavailable")?;
            let id = host
                .block_state_string(state)
                .ok_or("unknown block state")?;
            if id.split('[').next() == Some("minecolonies:blockconstructiontape") {
                let flags =
                    mod_api::BlockUpdateFlags::NEIGHBORS | mod_api::BlockUpdateFlags::CLIENTS;
                if !matches!(level.set_block(host, pos, air, flags), Ok(true)) {
                    return Err("could not remove construction tape".into());
                }
                break;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn perimeter_and_height_follow_java_expansion() {
        let (coords, min_y, max_y) = columns([2, 60, 3], [4, 64, 5]).unwrap();
        assert_eq!((min_y, max_y), (55, 65));
        assert!(coords.contains(&[1, 2]));
        assert!(coords.contains(&[5, 6]));
        assert!(coords.contains(&[3, 2]));
        assert!(!coords.contains(&[3, 4]));
    }

    #[test]
    fn excessive_and_overflowing_bounds_fail_closed() {
        assert!(columns([i32::MIN, 0, 0], [0, 1, 1]).is_none());
        assert!(columns([0, 0, 0], [1_000_000, 1000, 3]).is_none());
    }

    #[test]
    fn zero_corner_means_java_requires_lazy_recalculation() {
        assert!(!known_corners([0, 0, 0], [2, 64, 3]));
        assert!(!known_corners([2, 64, 3], [0, 0, 0]));
        assert!(known_corners([0, 64, 0], [2, 64, 3]));
    }
}
