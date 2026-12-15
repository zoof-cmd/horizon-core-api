//! `/buddy name|recall|play|reload`, routed through SDK command hooks.
use crate::companions::{action::Action, manager, dialogue, names, social_engine};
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
            dialogue::load(host);
            let message = Text::translate(
                "borya_colors.command.reloaded",
                vec![Text::literal(dialogue::count().to_string())],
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
            let ok = if manager::pending(host, player.uuid()) {
                manager::confirm_name(host, player, name)
            } else {
                manager::rename(host, player, name)
            };
            let message = if ok {
                Text::translate("borya_colors.command.named", vec![Text::literal(names::normalize(name))])
            } else {
                Text::translate("borya_colors.naming.invalid", vec![])
            };
            let _ = host.commands().feedback(message);
        }
        "recall" => {
            if let Some(who) = manager::ensure(host, player) {
                // The library's tame owner is an attachment, not vanilla's Owner NBT.
                use crate::companions::companion::CompanionExt;
                use horizon_core_api::mob_ai::TamableAnimal;
                if who.buddy_owner(host) == Some(player.uuid())
                    && host.living(who).is_some_and(|living| {
                        TamableAnimal(living).get_owner_uuid(host).ok().flatten()
                            == Some(player.uuid())
                    })
                {
                    eprintln!("borya_colors: recall_owned entity={}", who.id());
                }
                social_engine::cancel(host, who, manager::tick_count());
                manager::place_near(host, who, player);
                dialogue::say(host, who.id(), "recall", None, Action::Wave, None);
            }
        }
        "play" => {
            let game = match literals.get(2).map(String::as_str) {
                Some("tag") => Some(social_engine::Game::Tag),
                Some("hide") => Some(social_engine::Game::Hide),
                Some("dance") => Some(social_engine::Game::Dance),
                _ => None,
            };
            if let (Some(game), Some(who)) = (game, manager::current(host, player.uuid())) {
                for friend in manager::live(host) {
                    if social_engine::begin(host, who, friend, game) {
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
