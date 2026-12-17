use mod_api::{RandomSource, Vec3};

/// One item entity produced by the vanilla container spill algorithm.
#[derive(Debug, Clone)]
pub struct DroppedPiece {
    pub pos: Vec3,
    pub count: u32,
    pub motion: [f64; 3],
}

/// Draw a vanilla container spill without accessing a level or spawning entities.
///
/// The position is floored and the three position draws occur even when `count`
/// is zero, matching the engine. Each piece uses one bounded integer followed by
/// six doubles. The final piece may contain fewer than ten items.
pub fn drop_stack_pieces(random: &mut impl RandomSource, pos: Vec3, count: u32) -> Vec<DroppedPiece> {
    let x = pos.x.floor() + random.next_double() * 0.75 + 0.125;
    let y = pos.y.floor() + random.next_double() * 0.75;
    let z = pos.z.floor() + random.next_double() * 0.75 + 0.125;
    let mut left = count;
    let mut pieces = Vec::new();
    while left > 0 {
        let piece = ((random.next_int_bound(21).unwrap_or(0) + 10) as u32).min(left);
        left -= piece;
        let deviation = 0.114_850_001_711_398_36;
        let motion = [
            random.triangle(0.0, deviation),
            random.triangle(0.2, deviation),
            random.triangle(0.0, deviation),
        ];
        pieces.push(DroppedPiece { pos: Vec3::new(x, y, z), count: piece, motion });
    }
    pieces
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::LegacyRandom;

    #[test]
    fn matches_vanilla_draw_order_and_preserves_total() {
        let mut actual = LegacyRandom::new(42);
        let mut expected = LegacyRandom::new(42);
        let pieces = drop_stack_pieces(&mut actual, Vec3::new(-1.2, 5.8, 7.4), 64);
        let x = -2.0 + expected.next_double() * 0.75 + 0.125;
        let y = 5.0 + expected.next_double() * 0.75;
        let z = 7.0 + expected.next_double() * 0.75 + 0.125;
        let mut left = 64;
        for piece in &pieces {
            let count = ((expected.next_int_bound(21).unwrap_or(0) + 10) as u32).min(left);
            left -= count;
            assert_eq!(piece.count, count);
            assert_eq!([piece.pos.x, piece.pos.y, piece.pos.z], [x, y, z]);
            let motion = [
                expected.triangle(0.0, 0.114_850_001_711_398_36),
                expected.triangle(0.2, 0.114_850_001_711_398_36),
                expected.triangle(0.0, 0.114_850_001_711_398_36),
            ];
            assert_eq!(piece.motion, motion);
        }
        assert_eq!(left, 0);
        assert_eq!(actual.next_double(), expected.next_double());
    }

    #[test]
    fn empty_count_still_draws_position() {
        let mut actual = LegacyRandom::new(1);
        let mut expected = LegacyRandom::new(1);
        assert!(drop_stack_pieces(&mut actual, Vec3::new(0.0, 0.0, 0.0), 0).is_empty());
        for _ in 0..3 { expected.next_double(); }
        assert_eq!(actual.next_double(), expected.next_double());
    }
}
