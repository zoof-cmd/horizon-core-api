//! Message callbacks backed by Horizon's chat hooks.
use crate::pure::event::Event;
use std::sync::Arc;

pub type AllowServerChat = dyn Fn(&mod_api::ServerChatEvent<'_>) -> bool + Send + Sync;
pub type ServerChat = dyn Fn(&mod_api::ServerChatEvent<'_>) + Send + Sync;
pub type AllowClientChat = dyn Fn(&mod_api::ClientChatEvent<'_>) -> bool + Send + Sync;
pub type ClientChat = dyn Fn(&mod_api::ClientChatEvent<'_>) + Send + Sync;
pub type AllowClientReceive = dyn Fn(&mod_api::ClientChatReceivedEvent<'_>) -> bool + Send + Sync;
pub type ClientReceive = dyn Fn(&mod_api::ClientChatReceivedEvent<'_>) + Send + Sync;
pub type ModifyClientGame = dyn Fn(&mod_api::ClientChatReceivedEvent<'_>) -> mod_api::Text + Send + Sync;
pub static ALLOW_SERVER: Event<AllowServerChat> = Event::new();
pub static SERVER: Event<ServerChat> = Event::new();
pub static ALLOW_SEND: Event<AllowClientChat> = Event::new();
pub static SEND: Event<ClientChat> = Event::new();
pub static ALLOW_RECEIVE: Event<AllowClientReceive> = Event::new();
pub static RECEIVE: Event<ClientReceive> = Event::new();
pub static ALLOW_GAME: Event<AllowClientReceive> = Event::new();
pub static MODIFY_GAME: Event<ModifyClientGame> = Event::new();
pub static GAME: Event<ClientReceive> = Event::new();

macro_rules! event {
    ($t:ty, $arg:ty, $out:ty) => {
        impl Event<$t> {
            pub fn register(&self, f: impl Fn(&$arg) -> $out + Send + Sync + 'static) { self.register_arc(Arc::new(f)); }
        }
    };
}
event!(AllowServerChat, mod_api::ServerChatEvent<'_>, bool);
event!(ServerChat, mod_api::ServerChatEvent<'_>, ());
event!(AllowClientChat, mod_api::ClientChatEvent<'_>, bool);
event!(ClientChat, mod_api::ClientChatEvent<'_>, ());
event!(AllowClientReceive, mod_api::ClientChatReceivedEvent<'_>, bool);
event!(ClientReceive, mod_api::ClientChatReceivedEvent<'_>, ());
event!(ModifyClientGame, mod_api::ClientChatReceivedEvent<'_>, mod_api::Text);

pub(crate) fn server(event: &mut mod_api::ServerChatEvent<'_>) -> mod_api::Flow {
    if ALLOW_SERVER.any_listener(|f| !f(event)) { return mod_api::Flow::Cancel; }
    for f in SERVER.listeners() { f(event); }
    let mut args = crate::forge::event::ServerChatArgs {
        player_id: event.player_id, player: event.player, username: event.username,
        raw_text: event.raw_text, message: event.message, cancelled: event.cancelled,
    };
    crate::forge::NeoForge::EVENT_BUS.post::<crate::forge::event::ServerChatEvent>(&mut args);
    event.cancelled = args.cancelled;
    if args.cancelled { mod_api::Flow::Cancel } else { mod_api::Flow::Continue }
}
pub(crate) fn send(event: &mut mod_api::ClientChatEvent<'_>) -> mod_api::Flow {
    if ALLOW_SEND.any_listener(|f| !f(event)) { return mod_api::Flow::Cancel; }
    for f in SEND.listeners() { f(event); }
    let mut args = crate::forge::event::ClientChatArgs {
        original_message: event.original_message, message: event.message, cancelled: event.cancelled,
    };
    crate::forge::NeoForge::EVENT_BUS.post::<crate::forge::event::ClientChatEvent>(&mut args);
    event.cancelled = args.cancelled;
    if args.cancelled { mod_api::Flow::Cancel } else { mod_api::Flow::Continue }
}
pub(crate) fn receive(event: &mut mod_api::ClientChatReceivedEvent<'_>) -> mod_api::Flow {
    match crate::pure::message_phase::receive_kind(event.system) {
        crate::pure::message_phase::ReceiveKind::Chat => {
            if ALLOW_RECEIVE.any_listener(|f| !f(event)) { return mod_api::Flow::Cancel; }
            for f in RECEIVE.listeners() { f(event); }
        }
        crate::pure::message_phase::ReceiveKind::Game => {
            let allowed = crate::pure::message_phase::dispatch_game(
                event,
                |event| !ALLOW_GAME.any_listener(|f| !f(event)),
                |event| for f in MODIFY_GAME.listeners() {
                    let message = f(event);
                    *event.message = message;
                },
                |event| for f in GAME.listeners() { f(event); },
            );
            if !allowed { return mod_api::Flow::Cancel; }
        }
    }
    let mut args = crate::forge::event::ClientChatReceivedArgs {
        system: event.system, overlay: event.overlay, sender: event.sender,
        message: event.message, cancelled: event.cancelled,
    };
    crate::forge::NeoForge::EVENT_BUS.post::<crate::forge::event::ClientChatReceivedEvent>(&mut args);
    event.cancelled = args.cancelled;
    if args.cancelled { mod_api::Flow::Cancel } else { mod_api::Flow::Continue }
}
