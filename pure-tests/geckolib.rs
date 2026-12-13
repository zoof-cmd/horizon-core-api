use horizon_core_api_pure::geckolib::{AnimationStage, Playback, RawAnimation};
use horizon_core_api_pure::{bedrock::{animation, molang::MolangContext}, geckolib::{AnimationController, AnimationState, DefaultAnimations as D}};

struct Queries;

#[test]
fn living_body_transform_and_pig_animation_switch() {
    use horizon_core_api_pure::geckolib::{LivingTransform, AnimatableManager};
    let baby = LivingTransform::new(20., Some((75., 1.5, 0.5)));
    assert_eq!(baby.yaw_degrees, 105.);
    assert_eq!(baby.scale, [-0.75, -0.75, 0.75]);
    assert_eq!(baby.translation, [0., -1.501, 0.]);
    assert_eq!(LivingTransform::new(20., None).yaw_degrees, 160.);
    let file = animation::parse(include_str!("../examples/consumer/assets/hca_consumer/animations/hca_pig.animation.json")).unwrap();
    let mut manager = AnimatableManager::default();
    manager.add(AnimationController::new("head", 0, |s| {
        s.set_and_continue(RawAnimation::begin().then_loop(if s.age < 160. { "spin" } else { "nod" }))
    }));
    let mut sample = |age| {
        let mut rotation = None;
        manager.update(AnimationState::new(15, age, false), &file, &mut Queries,
            |pose| rotation = Some(pose["head"].rotation));
        rotation.unwrap()
    };
    assert_eq!(sample(130.), [0.; 3]);
    assert_eq!(sample(150.), [0., 180., 0.]);
    assert_eq!(sample(160.), [0.; 3]);
    assert_eq!(sample(170.), [30., 0., 0.]);
}

#[test]
fn cache_routes_before_first_render_and_releases_reused_ids() {
    use horizon_core_api_pure::geckolib::{AnimatableInstanceCache, AnimatableManager, GeoEntity};
    use std::sync::Arc;
    struct Mob(AnimatableInstanceCache);
    impl GeoEntity for Mob {
        fn get_animatable_instance_cache(&self) -> &AnimatableInstanceCache { &self.0 }
        fn register_controllers(&self, m: &mut AnimatableManager) {
            m.add(AnimationController::new("body", 0, |s| s.set_and_continue(D::IDLE))
                .triggerable_anim("hit", D::ATTACK_SWING));
        }
    }
    let mob = Mob(Default::default());
    assert!(mob.trigger_anim(1, "body", "hit"));
    let first = mob.manager(1, None);
    assert!(Arc::ptr_eq(&first, &mob.manager(1, Some(40.))));
    assert!(!Arc::ptr_eq(&first, &mob.manager(2, Some(40.))));
    assert!(!Arc::ptr_eq(&first, &mob.manager(1, Some(1.))));
    let next = mob.manager(1, None);
    mob.0.remove(1);
    assert!(!Arc::ptr_eq(&next, &mob.manager(1, None)));
    let second = mob.manager(2, None);
    mob.0.clear();
    assert!(!Arc::ptr_eq(&second, &mob.manager(2, None)));
}

#[test]
fn handlers_visit_crossed_stages_and_restart_on_loop() {
    use std::sync::{Arc, Mutex};
    let file = animation::parse(r#"{"format_version":"1.8.0","animations":{
      "misc.spawn":{"animation_length":1,"bones":{},"sound_effects":{"0":{"effect":"start"}},
        "particle_effects":{"0.5":{"effect":"dust"}},"timeline":{"1":"finish"}},
      "misc.idle":{"animation_length":1,"bones":{},"timeline":{"0":"rest"}}
    }}"#).unwrap();
    let mut c = AnimationController::new("body", 0, |s| s.set_and_continue(D::SPAWN.then_loop("misc.idle")));
    let calls = Arc::new(Mutex::new(Vec::new()));
    let sound = calls.clone();
    c.set_sound_keyframe_handler(move |id, _| sound.lock().unwrap().push((id,"sound")));
    let particle = calls.clone();
    c.set_particle_keyframe_handler(move |id, _| particle.lock().unwrap().push((id,"particle")));
    let instruction = calls.clone();
    c.set_custom_instruction_keyframe_handler(move |id, _| instruction.lock().unwrap().push((id,"script")));
    for age in [0., 0., 26., 26., 40., 40., 41.] {
        c.update(AnimationState::new(3, age, false), &file, &mut Queries);
        if age == 40. { assert_eq!(calls.lock().unwrap().len(), 4); }
    }
    assert_eq!(*calls.lock().unwrap(), [(3,"sound"),(3,"particle"),(3,"script"),(3,"script"),(3,"script")]);
}

#[test]
fn wire_trigger_interrupts_restarts_and_releases_predicate() {
    use horizon_core_api_pure::geckolib::TriggerMessage;
    let file = animation::parse(r#"{"format_version":"1.8.0","animations":{
        "misc.idle":{"animation_length":2,"bones":{}},
        "attack.swing":{"animation_length":1,"bones":{}}
    }}"#).unwrap();
    let mut c = AnimationController::new("body", 0, |s| s.set_and_continue(D::IDLE))
        .triggerable_anim("hit", D::ATTACK_SWING);
    let wire = TriggerMessage { entity_id: 21, controller: "body", name: "hit" }.encode().unwrap();
    let msg = TriggerMessage::decode(&wire).unwrap();
    assert_eq!(msg.entity_id, 21);
    assert!(TriggerMessage::decode("21\0body\0hit\0x").is_none());
    assert!(!c.trigger_anim("other", "hit"));
    assert!(!c.trigger_anim("body", "unknown"));
    for t in [1., 5.] {
        assert!(c.trigger_anim(msg.controller, msg.name));
        c.update(AnimationState::new(21, t, false), &file, &mut Queries);
        assert_eq!(c.frame().unwrap().name, "attack.swing");
        assert_eq!(c.frame().unwrap().time_ticks, 0.);
    }
    c.update(AnimationState::new(21, 25., false), &file, &mut Queries);
    assert_eq!(c.frame().unwrap().name, "misc.idle");
}
impl MolangContext for Queries {
    fn query(&self, _: &str) -> f64 { -1. }
    fn variable(&self, _: &str) -> f64 { 0. }
    fn set_variable(&mut self, _: &str, _: f64) {}
    fn random(&mut self) -> f64 { 0. }
}

#[test]
fn predicate_blends_all_channels_and_advances_local_time() {
    let file = animation::parse(r#"{"format_version":"1.8.0","animations":{
        "misc.idle":{"animation_length":2,"bones":{"arm":{"rotation":[10,0,0]},"leg":{"scale":[3,1,1]}}},
        "move.walk":{"animation_length":2,"bones":{"arm":{"rotation":[90,0,0],"position":[4,"query.anim_time",0]}}}
    }}"#).unwrap();
    let mut c = AnimationController::new("move", 4, |s| {
        assert_eq!(s.partial_tick, 0.5);
        s.set_and_continue(if s.is_moving() { D::WALK } else { D::IDLE })
    });
    c.set_animation_speed(2.).unwrap();
    let state = |t, moving| AnimationState::new(17, t, moving);
    c.update(state(0.5, false), &file, &mut Queries);
    c.update(state(4.5, false), &file, &mut Queries);
    c.update(state(5.5, true), &file, &mut Queries);
    let pose = c.update(state(7.5, true), &file, &mut Queries);
    assert_eq!(pose["arm"].rotation[0], 50.);
    assert_eq!(pose["arm"].position[0], 2.);
    assert_eq!(pose["leg"].scale[0], 2.);
    let pose = c.update(state(14.5, true), &file, &mut Queries);
    assert_eq!(pose["arm"].position[1], 0.5);
    assert!(!pose.contains_key("leg"));
}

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
