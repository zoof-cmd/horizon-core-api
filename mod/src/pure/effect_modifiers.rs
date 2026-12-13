//! Vanilla effect modifier scaling, without a live entity.

pub fn scaled_amount(base: f64, amplifier: i32) -> Option<f64> {
    if !base.is_finite() || !(0..=255).contains(&amplifier) { return None; }
    let amount = base * f64::from(amplifier + 1);
    amount.is_finite().then_some(amount)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reconciliation { Apply(i32), Remove }

/// Called only after the host has produced a complete effect list: `None`
/// means the effect is absent, never that the holder is unavailable.
pub fn reconciliation(amplifier: Option<i32>) -> Reconciliation {
    match amplifier {
        Some(amplifier) => Reconciliation::Apply(amplifier),
        None => Reconciliation::Remove,
    }
}
