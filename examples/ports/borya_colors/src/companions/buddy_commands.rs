//! `/buddy name|recall|play|reload`, routed through SDK command hooks.
use crate::companions::{action::Action, CompanionManager, Dialogue, Names, SocialEngine};
use mod_api::{Command, CommandArgumentValue, CommandSource, Flow, RegisterCommandsEvent, RunModCommandEvent, ServerHost, Text};

pub fn register(event: &mut RegisterCommandsEvent<'_>) {
    for (usage, permission) in [
        ("buddy name <name:text>", 0),
        ("buddy recall", 0),
        ("buddy play tag", 0),
        ("buddy play hide", 0),
        ("buddy play dance", 0),
        ("buddy reload", 2),
    ] {
        event.commands.push(Command::op(usage, permission));
    }
}

pub fn run(host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
    let literals = &event.command.literals;
    if literals.first().map(String::as_str) != Some("buddy") {
        return Flow::Continue;
    }
    let operation = literals.get(1).map(String::as_str).unwrap_or("");
    if operation == "reload" {
        if event.source.permission().level() >= 2 {
            Dialogue::load(host);
            let message = Text::translate(
                "borya_colors.command.reloaded",
                vec![Text::literal(Dialogue::count().to_string())],
            );
            let _ = host.commands().feedback(message);
        }
        return Flow::Cancel;
    }
    let CommandSource::Player { player, .. } = event.source else {
        let _ = host.commands().feedback(Text::literal("Player required"));
        return Flow::Cancel;
    };
    let player = *player;
    match operation {
        "name" => {
            let name = event.command.arguments.iter().find_map(|argument| match &argument.value {
                CommandArgumentValue::String(value) if argument.name == "name" => Some(value.as_str()),
                _ => None,
            }).unwrap_or("");
            let ok = if CompanionManager::pending(host, player.uuid()) {
                CompanionManager::confirm_name(host, &player, name)
            } else {
                CompanionManager::rename(host, &player, name)
            };
            let message = if ok {
                Text::translate("borya_colors.command.named", vec![Text::literal(Names::normalize(name))])
            } else {
                Text::translate("borya_colors.naming.invalid", vec![])
            };
            let _ = host.commands().feedback(message);
        }
        "recall" => {
            if let Some(who) = CompanionManager::ensure(host, &player) {
                SocialEngine::cancel(who);
                CompanionManager::place_near(host, who, &player);
                Dialogue::say(host, who.id(), "recall", None, Action::Wave, None);
            }
        }
        "play" => {
            let game = match literals.get(2).map(String::as_str) {
                Some("tag") => Some(SocialEngine::Game::Tag),
                Some("hide") => Some(SocialEngine::Game::Hide),
                Some("dance") => Some(SocialEngine::Game::Dance),
                _ => None,
            };
            if let (Some(game), Some(who)) = (game, CompanionManager::current(host, player.uuid())) {
                for friend in CompanionManager::live(host) {
                    if SocialEngine::begin(who, friend, game) {
                        return Flow::Cancel;
                    }
                }
            }
            let _ = host.commands().feedback(Text::translate("borya_colors.command.no_partner", vec![]));
        }
        _ => return Flow::Continue,
    }
    Flow::Cancel
}
