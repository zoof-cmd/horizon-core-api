use horizon_core_api_pure::geckolib::{AnimationStage, RawAnimation};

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
fn builder_does_not_share_mutable_stage_storage() {
    let base = RawAnimation::begin().then_play("intro");
    let other = base.clone().then_wait(0);
    assert_eq!(base.stages(), &[AnimationStage::Play("intro".into())]);
    assert_eq!(other.stages().len(), 2);
}
