//! Geometry of `home/Zones.java`: connected placed blocks and merged hulls.
use std::collections::{HashSet, VecDeque};

#[derive(Clone, Debug, PartialEq)]
pub struct Zone {
    pub polygon: Vec<[f64; 2]>,
    pub low: i32,
    pub high: i32,
    pub cells: usize,
}

fn cross(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> f64 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

fn hull(mut points: Vec<[f64; 2]>) -> Vec<[f64; 2]> {
    points.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    if points.len() < 2 {
        return points;
    }
    let mut result = Vec::new();
    for &point in &points {
        while result.len() >= 2
            && cross(result[result.len() - 2], result[result.len() - 1], point) <= 0.0
        {
            result.pop();
        }
        result.push(point);
    }
    let lower = result.len() + 1;
    for &point in points[..points.len() - 1].iter().rev() {
        while result.len() >= lower
            && cross(result[result.len() - 2], result[result.len() - 1], point) <= 0.0
        {
            result.pop();
        }
        result.push(point);
    }
    result.pop();
    result
}

fn separated(a: &Zone, b: &Zone) -> bool {
    for i in 0..a.polygon.len() {
        let p = a.polygon[i];
        let q = a.polygon[(i + 1) % a.polygon.len()];
        let axis = [q[1] - p[1], p[0] - q[0]];
        let projection = |zone: &Zone| {
            zone.polygon
                .iter()
                .map(|p| p[0] * axis[0] + p[1] * axis[1])
                .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), x| {
                    (lo.min(x), hi.max(x))
                })
        };
        let (a_min, a_max) = projection(a);
        let (b_min, b_max) = projection(b);
        if a_max < b_min - 1e-9 || b_max < a_min - 1e-9 {
            return true;
        }
    }
    false
}

fn intersects(a: &Zone, b: &Zone) -> bool {
    a.low <= b.high && b.low <= a.high && !separated(a, b) && !separated(b, a)
}

/// The input is the set of player-placed blocks already selected by HomeGuess.
/// Connected components include diagonal neighbours, and their horizontal
/// columns gain the original one-block margin before their convex hull.
pub fn zones(cells: impl IntoIterator<Item = [i32; 3]>) -> Vec<Zone> {
    let mut remaining: HashSet<_> = cells.into_iter().collect();
    let mut result = Vec::new();
    while let Some(start) = remaining.iter().next().copied() {
        remaining.remove(&start);
        let mut queue = VecDeque::from([start]);
        let mut group = Vec::new();
        while let Some(p) = queue.pop_front() {
            group.push(p);
            for dx in -1i32..=1 {
                for dy in -1i32..=1 {
                    for dz in -1i32..=1 {
                        let (Some(x), Some(y), Some(z)) = (
                            p[0].checked_add(dx),
                            p[1].checked_add(dy),
                            p[2].checked_add(dz),
                        ) else {
                            continue;
                        };
                        let neighbour = [x, y, z];
                        if remaining.remove(&neighbour) {
                            queue.push_back(neighbour);
                        }
                    }
                }
            }
        }
        let mut points = Vec::with_capacity(group.len() * 4);
        let mut low = i32::MAX;
        let mut high = i32::MIN;
        for &[x, y, z] in &group {
            low = low.min(y);
            high = high.max(y.saturating_add(1));
            let (x, z) = (f64::from(x), f64::from(z));
            points.extend([
                [x - 1.0, z - 1.0],
                [x + 2.0, z - 1.0],
                [x + 2.0, z + 2.0],
                [x - 1.0, z + 2.0],
            ]);
        }
        result.push(Zone {
            polygon: hull(points),
            low,
            high,
            cells: group.len(),
        });
    }
    loop {
        let mut pair = None;
        'search: for i in 0..result.len() {
            for j in i + 1..result.len() {
                if intersects(&result[i], &result[j]) {
                    pair = Some((i, j));
                    break 'search;
                }
            }
        }
        let Some((i, j)) = pair else { break };
        let other = result.remove(j);
        let zone = &mut result[i];
        zone.polygon.extend(other.polygon);
        zone.polygon = hull(std::mem::take(&mut zone.polygon));
        zone.low = zone.low.min(other.low);
        zone.high = zone.high.max(other.high);
        zone.cells += other.cells;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn joins_diagonal_cells_and_extends_columns() {
        let zones = zones([[0, 64, 0], [1, 65, 1]]);
        assert_eq!(zones.len(), 1);
        assert_eq!((zones[0].low, zones[0].high, zones[0].cells), (64, 66, 2));
        assert!(zones[0].polygon.contains(&[-1.0, -1.0]));
        assert!(zones[0].polygon.contains(&[3.0, 3.0]));
    }

    #[test]
    fn merges_touching_margins_but_not_distant_zones() {
        let mut zones = zones([[0, 64, 0], [3, 64, 0], [20, 64, 0]]);
        zones.sort_by_key(|z| z.cells);
        assert_eq!(zones.len(), 2);
        assert_eq!(zones[0].cells, 1);
        assert_eq!(zones[1].cells, 2);
    }

    #[test]
    fn does_not_merge_horizontal_overlap_across_distant_heights() {
        assert_eq!(zones([[0, 0, 0], [0, 10, 0]]).len(), 2);
    }
}
