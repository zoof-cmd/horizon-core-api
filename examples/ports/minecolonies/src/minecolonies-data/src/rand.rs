//! Random numbers, as `java.util.Random` is used by the ported code.

/// The calls the ported code makes on `java.util.Random`.
pub trait Rand {
    /// `nextInt(bound)`: `0..bound`.
    fn next_int(&mut self, bound: u32) -> u32;
    fn next_bool(&mut self) -> bool {
        self.next_int(2) == 1
    }
    /// `nextDouble()`: `[0, 1)`.
    fn next_double(&mut self) -> f64 {
        f64::from(self.next_int(1 << 26)) * (1u64 << 27) as f64 / (1u64 << 53) as f64
            + f64::from(self.next_int(1 << 27)) / (1u64 << 53) as f64
    }
    /// `nextGaussian()`: standard normal.
    fn next_gaussian(&mut self) -> f64 {
        polar(self)
    }
}

/// The polar method `java.util.Random.nextGaussian` uses (without its cached second value).
fn polar<R: Rand + ?Sized>(r: &mut R) -> f64 {
    loop {
        let v1 = 2.0 * r.next_double() - 1.0;
        let v2 = 2.0 * r.next_double() - 1.0;
        let s = v1 * v1 + v2 * v2;
        if s < 1.0 && s != 0.0 {
            return v1 * (-2.0 * s.ln() / s).sqrt();
        }
    }
}

/// `java.util.Random` (48-bit LCG), so seeded runs give the same numbers as Java.
#[derive(Debug, Clone)]
pub struct JavaRandom {
    seed: u64,
    next_next_gaussian: Option<f64>,
}

const MULT: u64 = 0x5_DEEC_E66D;
const MASK: u64 = (1 << 48) - 1;

impl JavaRandom {
    pub fn new(seed: i64) -> Self {
        Self {
            seed: (seed as u64 ^ MULT) & MASK,
            next_next_gaussian: None,
        }
    }

    fn next(&mut self, bits: u32) -> i32 {
        self.seed = (self.seed.wrapping_mul(MULT).wrapping_add(0xB)) & MASK;
        (self.seed >> (48 - bits)) as i64 as i32
    }

    pub fn next_int_java(&mut self, bound: i32) -> i32 {
        assert!(bound > 0);
        if bound & -bound == bound {
            return ((bound as i64 * self.next(31) as i64) >> 31) as i32;
        }
        loop {
            let bits = self.next(31);
            let val = bits % bound;
            if bits - val + (bound - 1) >= 0 {
                return val;
            }
        }
    }

    pub fn next_boolean(&mut self) -> bool {
        self.next(1) != 0
    }

    pub fn next_double_java(&mut self) -> f64 {
        let hi = i64::from(self.next(26)) << 27;
        (hi + i64::from(self.next(27))) as f64 * (1.0 / (1u64 << 53) as f64)
    }

    /// `nextGaussian()` with Java's cached second value. Note: Java 17+'s two-argument
    /// `nextGaussian(mean, stddev)` uses a different algorithm (ziggurat), so code ported from it
    /// gets the same distribution but not the same sequence.
    pub fn next_gaussian_java(&mut self) -> f64 {
        if let Some(g) = self.next_next_gaussian.take() {
            return g;
        }
        loop {
            let v1 = 2.0 * self.next_double_java() - 1.0;
            let v2 = 2.0 * self.next_double_java() - 1.0;
            let s = v1 * v1 + v2 * v2;
            if s < 1.0 && s != 0.0 {
                let m = (-2.0 * s.ln() / s).sqrt();
                self.next_next_gaussian = Some(v2 * m);
                return v1 * m;
            }
        }
    }
}

impl Rand for JavaRandom {
    fn next_int(&mut self, bound: u32) -> u32 {
        self.next_int_java(bound as i32) as u32
    }
    fn next_bool(&mut self) -> bool {
        self.next_boolean()
    }
    fn next_double(&mut self) -> f64 {
        self.next_double_java()
    }
    fn next_gaussian(&mut self) -> f64 {
        self.next_gaussian_java()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_java() {
        // Values printed by OpenJDK 21's java.util.Random.
        let mut r = JavaRandom::new(42);
        let got = [r.next_int(100), r.next_int(100), r.next_int(100)];
        assert_eq!(got, [30, 63, 48]);
        assert!(!r.next_bool());
        assert_eq!([r.next_int(16), r.next_int(1063)], [4, 807]);
        let mut z = JavaRandom::new(0);
        assert_eq!([z.next_int(10), z.next_int(26)], [0, 18]);
        assert!(!z.next_bool());
        let mut g = JavaRandom::new(5);
        let got = [g.next_gaussian(), g.next_gaussian(), g.next_gaussian()];
        assert_eq!(
            got,
            [
                0.23506366996956274,
                -0.41985748118642735,
                -0.8885070748712927
            ]
        );
    }
}
