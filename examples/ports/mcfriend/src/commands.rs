//! Server-side conversation commands.
use horizon_core_api::commands::{self, Value, argument, integer, literal, word};

pub fn register() {
    commands::REGISTRATION.register(|dispatcher, _, _| {
        let answer = literal("answer").then(
            argument("line", word()).then(argument("index", integer(-1, i32::MAX)).executes(|_| 1)),
        );
        if let Err(error) = dispatcher.register(literal("mcfriend").then(answer)) {
            eprintln!("mcfriend: command registration: {error:?}");
        }
    });
    commands::server_executor("mcfriend", |host, literals, args| {
        if literals != ["mcfriend", "answer"] {
            return "Неизвестная команда".into();
        }
        let line = args.iter().find_map(|(name, value)| match (*name, value) {
            ("line", Value::Word(value)) => value.parse::<i64>().ok(),
            _ => None,
        });
        let index = args.iter().find_map(|(name, value)| match (*name, value) {
            ("index", Value::Integer(value)) => Some(*value),
            _ => None,
        });
        let (Some(line), Some(index)) = (line, index) else {
            return "Неверный номер разговора или ответа".into();
        };
        let Some(player) = host.players().acting_player() else {
            return "Ответить может только игрок".into();
        };
        crate::talk::answer(host, line, index, &player.entity()).1
    });
}
