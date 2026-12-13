use horizon_core_api_pure::message_phase::{receive_kind, ReceiveKind};

#[test]
fn receive_routes_system_and_overlay_to_game_otherwise_chat() {
    assert_eq!(receive_kind(true), ReceiveKind::Game);
    assert_eq!(receive_kind(false), ReceiveKind::Chat);
}
