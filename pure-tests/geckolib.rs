use horizon_core_api_pure::geckolib::{AnimationStage, Playback, RawAnimation};

#[test]
fn defaults_are_ready_to_play_and_extend() {
    use horizon_core_api_pure::geckolib::DefaultAnimations as D;
    let mut p = Playback::default();
    p.set_animation(D::ATTACK_BITE.then_loop("misc.idle"));
    assert_eq!(p.advance(0.0, |_| Some(4.0)).unwrap().name, "attack.bite");
    assert_eq!(p.advance(4.0, |_| Some(4.0)).unwrap().name, "misc.idle");
    assert_eq!(D::WALK, RawAnimation::begin().then_loop("move.walk"));
    assert_eq!(D::DIVE, RawAnimation::begin().then_play_and_hold("move.dive"));
    assert_eq!(D::ATTACK_BITE.stages().len(), 1);
}

#[test]
fn builder_preserves_stages_and_modes() {
    let animation = RawAnimation::begin().then_play("intro").then_loop("idle")
        .then_wait(7).then_play_and_hold("finish");
    assert_eq!(animation.stages(), &[
        AnimationStage::Play("intro".into()),
        AnimationStage::Loop("idle".into()),
        AnimationStage::Wait(7),
        AnimationStage::Hold("finish".into()),
    ]);
}

#[test]
fn stages_advance_at_boundaries_and_hold_last_frame() {
    let mut player = Playback::default();
    player.set_animation(RawAnimation::begin().then_play("intro").then_wait(4).then_play_and_hold("end"));
    let length = |name: &str| match name { "intro" => Some(10.0), "end" => Some(6.0), _ => None };
    assert_eq!(player.advance(0.0, length).unwrap().name, "intro");
    assert!(player.advance(10.0, length).is_none());
    assert_eq!(player.advance(4.0, length).unwrap().name, "end");
    assert_eq!(player.advance(20.0, length).unwrap().time_ticks, 6.0);
}

#[test]
fn repeated_selection_does_not_restart_and_speed_applies() {
    let animation = RawAnimation::begin().then_loop("walk");
    let mut player = Playback::default();
    player.set_animation(animation.clone());
    player.set_speed(2.0).unwrap();
    assert_eq!(player.advance(3.0, |_| Some(10.0)).unwrap().time_ticks, 6.0);
    player.set_animation(animation);
    assert_eq!(player.advance(3.0, |_| Some(10.0)).unwrap().time_ticks, 10.0);
    assert_eq!(player.advance(1.0, |_| Some(10.0)).unwrap().time_ticks, 2.0);
    assert!(player.set_speed(f32::NAN).is_err());
}

#[test]
fn zero_duration_and_missing_clip_do_not_hang_or_skip_unknown() {
    let mut player = Playback::default();
    player.set_animation(RawAnimation::begin().then_wait(0).then_play("missing").then_loop("later"));
    assert!(player.advance(2.0, |_| None).is_none());
    assert_eq!(player.advance(0.0, |_| Some(2.0)).unwrap().name, "missing");
}

#[test]
fn rejects_negative_speed_and_non_finite_delta_without_advancing() {
    let mut player = Playback::default();
    player.set_animation(RawAnimation::begin().then_loop("idle"));
    assert!(player.set_speed(-1.0).is_err());
    assert!(player.advance(f32::INFINITY, |_| Some(10.0)).is_none());
    assert_eq!(player.advance(1.0, |_| Some(10.0)).unwrap().time_ticks, 1.0);
}

#[test]
fn builder_does_not_share_mutable_stage_storage() {
    let base = RawAnimation::begin().then_play("intro");
    let other = base.clone().then_wait(0);
    assert_eq!(base.stages(), &[AnimationStage::Play("intro".into())]);
    assert_eq!(other.stages().len(), 2);
}
