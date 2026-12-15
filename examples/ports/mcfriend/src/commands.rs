//! Игровые команды мода mcfriend (НЕ debug/*).
//! Источник-истина: net/donila/friend/talk/TalkCommand.java
//! (CommandRegistrationCallback вне пакета debug — только talk; клиентская
//! КамераПовтора не регистрирует серверную команду и здесь не разбирается).
//!
//! Java-класс → Rust → степень переноса
//! | Java-класс | Rust | степень |
//! | TalkCommand | commands::register | partial |

use mod_api::commands::{self, greedy, integer, literal};
use mod_api::{Flow, HostSide, RunModCommandEvent};

// /mcfriend answer <line:i64> <index:i32=-1> ; /mcfriend talk
pub const USAGES: &[(&str, u8)] = &[("mcfriend answer <line> <index>", 0), ("mcfriend talk", 0)];

/// Регистрация дерева команд через CommandRegistrationCallback (сервер).
pub fn register() {
    commands::REGISTRATION.register(|dispatcher, _registry, _environment| {
        let _ = (_registry, _environment);
        let answer =
            literal("answer")
                .then(greedy("line"))
                .then(integer("index", i32::MIN, i32::MAX));
        let root = literal("mcfriend").then(answer).then(literal("talk"));
        let _ = dispatcher.register(root);
        // TODO(Library): dispatcher.register Result<_, Error> не обрабатывается;
        // Node::usages проверяет дерево при регистрации (mod/src/commands.rs).
    });

    // Исполнение команды уже принято деревом (mod/src/commands.rs::run ищет
    // server_executor по первому литералу).
    commands::server_executor("mcfriend", |_host, literals, args| {
        let _ = (_host, literals, args);
        // wired by orchestrator: crate::talk::answer(player, line, index) /
        // crate::talk::test(player) с обратной связью host.commands().feedback.
        // TODO(Library): игрок-источник команды не передаётся в server_executor;
        // брать из CommandArgumentValue::Player(args) или из event.source.
        String::new()
    });
}

/// Обработчик RunModCommandEvent для команд /mcfriend (альтернативный путь
/// через хук command, если дерево не適用но). Возвращает Flow::Cancel, когда
/// команда распознана как мцфрендовая, иначе Flow::Continue.
pub fn run(_host: &mut dyn HostSide<'_>, _event: &mut RunModCommandEvent<'_>) -> Flow {
    let Some(root) = _event.command.literals.first().map(String::as_str) else {
        return Flow::Continue;
    };
    if root != "mcfriend" {
        return Flow::Continue;
    }
    // wired by orchestrator: crate::talk::answer / crate::talk::test
    // TODO(Library): разбор аргументов через _event.command.arguments
    // (CommandArgumentValue::Integer / ::Word / ::Player).
    let _ = (_host, _event);
    Flow::Cancel
}
