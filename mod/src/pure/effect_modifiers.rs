//! Vanilla effect modifier scaling, without a live entity.

pub fn scaled_amount(base: f64, amplifier: i32) -> Option<f64> {
    if !base.is_finite() || !(0..=255).contains(&amplifier) { return None; }
    let amount = base * f64::from(amplifier + 1);
    amount.is_finite().then_some(amount)
}
