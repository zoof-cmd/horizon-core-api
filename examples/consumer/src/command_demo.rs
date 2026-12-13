use horizon_core_api::commands::{argument, integer, literal};
use horizon_core_api::fabric::CommandRegistrationCallback;

pub fn register() {
    CommandRegistrationCallback::EVENT.register(|dispatcher, _, _| {
        dispatcher.register(literal("hca_ping").then(
            argument("n", integer(0, 10)).executes(|ctx| {
                if let Some(n) = ctx.get_integer("n") {
                    ctx.reply(format!("pong {}", n + 1));
                    1
                } else {
                    0
                }
            })
        )).expect("valid ping command");
    });
}
