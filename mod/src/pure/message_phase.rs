//! Client receive routing from the SDK's system flag.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReceiveKind { Chat, Game }

pub fn receive_kind(system: bool) -> ReceiveKind {
    if system { ReceiveKind::Game } else { ReceiveKind::Chat }
}

/// A veto prevents both modification and the notification.
pub fn dispatch_game<T>(
    event: &mut T,
    allow: impl FnOnce(&T) -> bool,
    modify: impl FnOnce(&mut T),
    notify: impl FnOnce(&T),
) -> bool {
    if !allow(event) { return false; }
    modify(event);
    notify(event);
    true
}
