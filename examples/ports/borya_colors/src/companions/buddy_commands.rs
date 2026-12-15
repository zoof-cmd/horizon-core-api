//! BuddyCommands — `/buddy name|recall|play|reload` command registration.
use crate::companions::{
    action::Action, social_engine::SocialEngine, CompanionManager, Dialogue, Names,
};
use mod_api::{CommandDispatcher, CommandSource, Registrar, ServerHost, Text, Uuid};

pub fn register(registrar: &mut dyn Registrar) {
    registrar.register_command(|dispatcher: &mut CommandDispatcher| {
        dispatcher.register(
            dispatcher
                .literal("buddy")
                .then(
                    dispatcher.literal("name").then(
                        dispatcher
                            .argument("name", dispatcher.greedy_string())
                            .executes(|ctx| {
                                let source = ctx.source();
                                let player = source.player().ok()?;
                                let name: String = ctx.get("name")?;
                                let ok =
                                    if CompanionManager::pending(player.server(), player.uuid()) {
                                        CompanionManager::confirm_name(player, &name)
                                    } else {
                                        CompanionManager::rename(player, &name)
                                    };
                                source.send_feedback(
                                    Text::if_else(
                                        ok,
                                        Text::translate(
                                            "borya_colors.command.named",
                                            [Names::normalize(&name)],
                                        ),
                                        Text::translate("borya_colors.naming.invalid"),
                                    ),
                                    false,
                                );
                                if ok {
                                    1
                                } else {
                                    0
                                }
                            }),
                    ),
                )
                .then(dispatcher.literal("recall").executes(|ctx| {
                    let source = ctx.source();
                    let player = source.player().ok()?;
                    let Some(who) = CompanionManager::ensure(player) else {
                        return 0;
                    };
                    SocialEngine::cancel(who);
                    CompanionManager::place_near(who, player);
                    Dialogue::say(
                        player.server_mut(),
                        who.id(),
                        "recall",
                        None,
                        Action::Wave,
                        None,
                    );
                    1
                }))
                .then(
                    dispatcher
                        .literal("play")
                        .then(game_subcommand(dispatcher, "tag", SocialEngine::Game::Tag))
                        .then(game_subcommand(
                            dispatcher,
                            "hide",
                            SocialEngine::Game::Hide,
                        ))
                        .then(game_subcommand(
                            dispatcher,
                            "dance",
                            SocialEngine::Game::Dance,
                        )),
                )
                .then(
                    dispatcher
                        .literal("reload")
                        .requires(|src| src.permission_level() >= 2)
                        .executes(|ctx| {
                            Dialogue::load();
                            let count = Dialogue::count();
                            ctx.source().send_feedback(
                                Text::translate("borya_colors.command.reloaded", [count]),
                                false,
                            );
                            1
                        }),
                ),
        );
    });
    tracing::debug!("borya_colors: BuddyCommands registered");
}

fn game_subcommand(
    dispatcher: &mut CommandDispatcher,
    name: &str,
    game: SocialEngine::Game,
) -> mod_api::CommandNode {
    dispatcher.literal(name).executes(move |ctx| {
        let source = ctx.source();
        let player = source.player().ok()?;
        let a = CompanionManager::current(player)?;
        for b in CompanionManager::live(player.server()) {
            if SocialEngine::begin(a, b, game) {
                return 1;
            }
        }
        source.send_feedback(Text::translate("borya_colors.command.no_partner"), false);
        0
    })
}
