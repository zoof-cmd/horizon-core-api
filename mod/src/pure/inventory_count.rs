//! Count item quantities without overflow.
pub fn total(counts: impl IntoIterator<Item = u32>) -> u64 {
    counts.into_iter().map(u64::from).sum()
}
