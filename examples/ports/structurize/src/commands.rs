//! The Java `/structurize paste` command.
use mod_api::{Command, CommandArgumentValue as Arg, CommandSource, Flow, ServerHost, Text};
use structurize_blueprint::{Pos, Rotation, RotationMirror};

const USAGES: &[&str] = &[
    "structurize paste <pos:block_pos> <pack:word> <path:word>",
    "structurize paste <pos:block_pos> <pack:word> <path:word> <rotation:integer>",
    "structurize paste <pos:block_pos> <pack:word> <path:word> <rotation:integer> <mirror:boolean>",
    "structurize paste <pos:block_pos> <pack:word> <path:word> <rotation:integer> <mirror:boolean> <pretty:boolean>",
];

pub(crate) fn register(event: &mut mod_api::RegisterCommandsEvent<'_>) {
    for usage in USAGES {
        event.commands.push(Command::op(usage, 2));
    }
}

fn rotation(value: i32, mirror: bool) -> Option<RotationMirror> {
    let rotation = match value {
        0 => Rotation::None,
        1 => Rotation::Clockwise90,
        2 => Rotation::Clockwise180,
        3 => Rotation::CounterClockwise90,
        _ => return None,
    };
    Some(RotationMirror::new(rotation, mirror))
}

fn feedback(host: &mut dyn ServerHost, message: impl Into<String>) -> Flow {
    let _ = host.commands().feedback(Text::literal(message.into()));
    Flow::Cancel
}

pub(crate) fn run(host: &mut dyn ServerHost, event: &mut mod_api::RunModCommandEvent<'_>) -> Flow {
    if event
        .command
        .literals
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>()
        != ["structurize", "paste"]
    {
        return Flow::Continue;
    }
    let CommandSource::Player { player, .. } = event.source else {
        return feedback(host, "structurize paste requires a player");
    };
    if player.is_creative(host) != Some(true) {
        return feedback(host, "structurize paste requires creative mode");
    }
    let arg = |name: &str| {
        event
            .command
            .arguments
            .iter()
            .find(|arg| arg.name == name)
            .map(|arg| &arg.value)
    };
    let (Some(Arg::BlockPos(pos)), Some(Arg::String(pack)), Some(Arg::String(path))) =
        (arg("pos"), arg("pack"), arg("path"))
    else {
        return feedback(host, "invalid paste arguments");
    };
    let angle = match arg("rotation") {
        None => 0,
        Some(Arg::Integer(n)) => *n,
        _ => return feedback(host, "invalid rotation"),
    };
    let mirror = match arg("mirror") {
        None => false,
        Some(Arg::Boolean(v)) => *v,
        _ => return feedback(host, "invalid mirror"),
    };
    let pretty = match arg("pretty") {
        None => true,
        Some(Arg::Boolean(v)) => *v,
        _ => return feedback(host, "invalid pretty"),
    };
    let Some(orientation) = rotation(angle, mirror) else {
        return feedback(host, "rotation must be 0..3");
    };
    let Some(packs) = crate::packs::snapshot() else {
        return feedback(host, "structure packs are not loaded");
    };
    let pack = pack.replace('.', " ");
    let path = format!("{}.blueprint", path.replace('.', "/"));
    let Some(blueprint) = packs.blueprint(&pack, &path) else {
        return feedback(host, format!("blueprint not found: {pack}:{path}"));
    };
    let Some(dim) = event.command.dimension.id(host) else {
        return feedback(host, "unknown command dimension");
    };
    let Some(level) = host.level(&dim) else {
        return feedback(host, "command dimension is not loaded");
    };
    match crate::placement::place(
        host,
        level,
        blueprint,
        Pos::new(pos[0], pos[1], pos[2]),
        orientation,
        pretty,
    ) {
        Ok(()) => feedback(host, format!("pasted {pack}:{path}")),
        Err(error) => feedback(host, format!("paste failed: {error}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn java_rotation_range_and_mirror() {
        assert_eq!(rotation(0, false), Some(RotationMirror::NONE));
        assert_eq!(
            rotation(1, true),
            Some(RotationMirror::new(Rotation::Clockwise90, true))
        );
        assert!(rotation(-1, false).is_none());
        assert!(rotation(4, false).is_none());
    }
}
