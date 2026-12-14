//! Java's `/mc colony list` and `/mc colony info`, scoped to the active level.
use mod_api::{Command, CommandArgumentValue, CommandSource, Flow, RunModCommandEvent, ServerHost, Tag, Text};

const USAGES: [&str; 6] = [
    "mc colony list", "mc colony list <page:integer>", "mc colony info <id:integer>",
    "minecolonies colony list", "minecolonies colony list <page:integer>",
    "minecolonies colony info <id:integer>",
];

pub(crate) fn register(event: &mut mod_api::RegisterCommandsEvent<'_>) {
    for usage in USAGES { event.commands.push(Command::op(usage, 0)); }
}

fn text(colony: &mod_api::Compound, key: &str) -> String {
    match colony.get(&key.into()) {
        Some(Tag::String(value)) => value.to_string_lossy(),
        _ => "?".into(),
    }
}

fn summary(colony: &mod_api::Compound) -> String {
    let id = match colony.get(&"id".into()) { Some(Tag::Int(id)) => *id, _ => 0 };
    let center = match colony.get(&"center".into()) {
        Some(Tag::Compound(center)) => {
            let coord = |key: &str| match center.get(&key.into()) {
                Some(Tag::Int(n)) => n.to_string(), _ => "?".into(),
            };
            format!("x={} y={} z={}", coord("x"), coord("y"), coord("z"))
        }
        _ => "?".into(),
    };
    format!("ID: {id} Name: {} Mayor UUID: {} Coordinates: {center}",
        text(colony, "name"), text(colony, "ownerid"))
}

pub(crate) fn run(host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
    let literals = &event.command.literals;
    if !matches!(literals.first().map(String::as_str), Some("mc" | "minecolonies"))
        || literals.get(1).map(String::as_str) != Some("colony") {
        return Flow::Continue;
    }
    let action = literals.get(2).map(String::as_str);
    if !matches!(action, Some("list" | "info")) { return Flow::Continue; }
    if !matches!(event.source, CommandSource::Player { .. }) && event.source.permission().level() < 4 {
        return Flow::Cancel;
    }
    if let CommandSource::Player { player, .. } = event.source {
        if player.dimension(host).map(|id| id.to_string()).as_deref() != Some(host.dimension()) {
            return Flow::Cancel;
        }
    }
    let manager = match crate::colony_manager::read_level(host) {
        Ok(manager) => manager,
        Err(error) => {
            let _ = host.commands().feedback(Text::literal(format!("Colony data unavailable: {error:?}")));
            return Flow::Cancel;
        }
    };
    let argument = event.command.arguments.iter().find_map(|a| match a.value {
        CommandArgumentValue::Integer(n) => Some(n), _ => None,
    });
    if action == Some("info") {
        let Some(colony) = manager.colonies.iter().find(|c| matches!(
            c.get(&"id".into()), Some(Tag::Int(id)) if Some(*id) == argument
        )) else {
            let _ = host.commands().feedback(Text::literal("Colony not found in this dimension"));
            return Flow::Cancel;
        };
        let owner = match event.source {
            CommandSource::Player { player, .. } => text(colony, "ownerid") == crate::colony_manager::uuid_string(player.uuid()),
            _ => false,
        };
        // Java also allows officers; their ranks are not ported here yet.
        if !owner && event.source.permission().level() < 4 { return Flow::Cancel; }
        let _ = host.commands().feedback(Text::literal(summary(colony)));
    } else {
        let pages = manager.colonies.len().div_ceil(9).max(1);
        let page = argument.unwrap_or(1);
        let page = if page < 1 || page as usize > pages { 1 } else { page as usize };
        let _ = host.commands().feedback(Text::literal(format!("Colony list (current dimension), page {page} of {pages}")));
        for colony in manager.colonies.iter().skip((page - 1) * 9).take(9) {
            let _ = host.commands().feedback(Text::literal(summary(colony)));
        }
    }
    Flow::Cancel
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summary_reads_the_persisted_colony_fields() {
        let center = [("x".into(), Tag::Int(-2)), ("y".into(), Tag::Int(70)),
            ("z".into(), Tag::Int(5))].into();
        let colony = [("id".into(), Tag::Int(3)), ("name".into(), Tag::String("Test".into())),
            ("ownerid".into(), Tag::String("owner".into())), ("center".into(), Tag::Compound(center))].into();
        assert_eq!(summary(&colony),
            "ID: 3 Name: Test Mayor UUID: owner Coordinates: x=-2 y=70 z=5");
    }
}
