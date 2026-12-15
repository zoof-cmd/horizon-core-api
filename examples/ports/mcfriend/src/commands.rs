//! Server-side conversation commands.
use horizon_core_api::commands::{self, Value, argument, integer, literal, word};

// The isolated game-test package flips this constant in its temporary copy.
const TEST_COMMANDS: bool = false;

pub fn register() {
    commands::REGISTRATION.register(|dispatcher, _, _| {
        let answer = literal("answer").then(
            argument("line", word()).then(argument("index", integer(-1, i32::MAX)).executes(|_| 1)),
        );
        let mut root = literal("mcfriend").then(answer);
        if TEST_COMMANDS {
            root = root.then(literal("test_wood").executes(|_| 1));
        }
        if let Err(error) = dispatcher.register(root) {
            eprintln!("mcfriend: command registration: {error:?}");
        }
    });
    commands::server_executor("mcfriend", |host, literals, args| {
        if TEST_COMMANDS && literals == ["mcfriend", "test_wood"] {
            let Some(player) = host.players().acting_player() else {
                return "Команда требует игрока".into();
            };
            return match crate::packets::handle_wheel_pick(host, player, "дерево") {
                Ok(()) => "mcfriend_test_wood_requested".into(),
                Err(error) => format!("mcfriend_test_wood_error: {error}"),
            };
        }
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
