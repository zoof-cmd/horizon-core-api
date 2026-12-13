//! Isolated interaction fixture at the coordinates used by interact-test.sh.
use horizon_core_api::{fabric::PlayerBlockBreakEvents, interaction};
use mod_api::{Flow, InteractionResult};

pub fn register() {
    PlayerBlockBreakEvents::BEFORE.register(|_, event| event.pos != [169, 150, 165]);
    interaction::RIGHT_CLICK_BLOCK.register(|_, event| {
        if event.click.pos == [169, 150, 167] {
            *event.cancellation_result = InteractionResult::Success;
            Flow::Cancel
        } else {
            Flow::Continue
        }
    });
}
