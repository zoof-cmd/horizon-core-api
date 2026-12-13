//! Client receive routing from the SDK's system flag.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReceiveKind { Chat, Game }

pub fn receive_kind(system: bool) -> ReceiveKind {
    if system { ReceiveKind::Game } else { ReceiveKind::Chat }
}
