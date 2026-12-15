use horizon_core_api::sound::SoundEvent;
use std::sync::OnceLock;

pub const IDS: [&str; 11] = [
    "mcfriend:calm1",
    "mcfriend:calm2",
    "mcfriend:calm3",
    "mcfriend:calm4",
    "mcfriend:calm5",
    "mcfriend:calm6",
    "mcfriend:mad1",
    "mcfriend:mad2",
    "mcfriend:mad3",
    "mcfriend:mad4",
    "mcfriend:mad5",
];
static SOUNDS: OnceLock<Vec<SoundEvent>> = OnceLock::new();

pub fn prepare() {
    // TODO: data stage must provide assets/mcfriend/sounds.json and sound files.
    // This is a descriptor collection, not Java SoundEvent registry insertion.
    SOUNDS.get_or_init(|| {
        IDS.iter()
            .map(|id| SoundEvent::create_variable_range_event(*id))
            .collect()
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn original_eleven_voice_keys_are_distinct() {
        assert_eq!(
            IDS.iter().collect::<std::collections::HashSet<_>>().len(),
            11
        );
        assert_eq!(IDS[0], "mcfriend:calm1");
        assert_eq!(IDS[10], "mcfriend:mad5");
    }
}
