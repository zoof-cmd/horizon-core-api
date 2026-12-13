use horizon_core_api_pure::bedrock::animation::{parse, play_time, events_between, Channel, Easing, EasingDirection, EasingFamily, EventKind, EventCursor, Expr, KeyframeEventKind, LoopMode};

fn document(channel: &str) -> String {
    [r#"{"format_version":"1.8.0","animations":{"walk":{"bones":{"leg":{"rotation":"#, channel, "}}}}}"].concat()
}
fn rotation(input: &str) -> Channel {
    parse(&document(input)).unwrap().animations[0].1.bones[0].1.rotation.clone().unwrap()
}
#[test]
fn constants_and_molang() {
    assert_eq!(rotation("2").sample(3.0).unwrap(), [2.0; 3]);
    assert_eq!(rotation(r#"[1,"-2","query.x"]"#).sample(0.0), Err(horizon_core_api_pure::bedrock::animation::NeedsMolang));
    let Channel::Constant(v) = rotation(r#"[1,"-2","query.x"]"#) else { panic!() };
    assert_eq!(v[1], Expr::Number(-2.0));
    assert!(matches!(&v[2], Expr::Molang(m) if m.source == "query.x"));
    let f = parse(r#"{"format_version":"1","animations":{"a":{"bones":{"b":{"scale":3,"position":-1}}}}}"#).unwrap();
    let b = &f.animations[0].1.bones[0].1;
    assert_eq!(b.scale.as_ref().unwrap().sample(0.0).unwrap(), [3.0; 3]);
    assert_eq!(b.position.as_ref().unwrap().sample(0.0).unwrap(), [-1.0; 3]);
}
#[test]
fn keyframes_and_segment_modes() {
    let c = rotation(r#"{"2": {"pre":[6,6,6],"post":[8,8,8]},"0":{"pre":[-1,-1,-1],"post":[0,0,0]},"1":{"pre":[2,2,2],"post":[4,4,4],"lerp_mode":"step"}}"#);
    assert_eq!(c.sample(-1.0).unwrap(), [-1.0; 3]);
    assert_eq!(c.sample(0.5).unwrap(), [0.0; 3]);
    assert_eq!(c.sample(0.75).unwrap(), [1.0; 3]);
    assert_eq!(c.sample(1.0).unwrap(), [4.0; 3]);
    assert_eq!(c.sample(1.5).unwrap(), [5.0; 3]);
    assert_eq!(c.sample(2.0).unwrap(), [8.0; 3]);
    let c = rotation(r#"{"0":0,"1":{"post":2,"lerp_mode":"catmullrom"},"2":8}"#);
    // p0=0, p1=0, p2=2, p3=8, u=.5: 0.5*(1 + 0*.25 + 2*.125)=.625.
    assert_eq!(c.sample(0.5).unwrap(), [0.625; 3]);
    // Destination key 2 is linear even though key 1 is catmullrom.
    assert_eq!(c.sample(1.5).unwrap(), [5.0; 3]);
}
#[test]
fn duplicate_times_and_events() {
    let e = parse(&document(r#"{"0.5":0,"0.50":1}"#)).unwrap_err();
    assert_eq!(e.path, "animations.walk.bones.leg.rotation.0.50");
    let f = parse(r#"{"format_version":"1","animations":{"a":{"sound_effects":{"2":{"effect":"tap"}},"particle_effects":{"1":[{"effect":"dust","locator":"foot","pre_effect_script":"x=1;"}]},"timeline":{"3":["a;","b;"]}}}}"#).unwrap();
    let a = &f.animations[0].1;
    assert_eq!(a.animation_length, 3.0);
    assert_eq!(a.events.iter().map(|e| e.kind.clone()).collect::<Vec<_>>(), vec![EventKind::Particle, EventKind::Sound, EventKind::Instruction, EventKind::Instruction]);
    assert_eq!(a.events[0].locator.as_deref(), Some("foot"));
}
#[test]
fn playback() {
    assert_eq!(play_time(LoopMode::Once, 2.0, 2.0), Some(2.0));
    assert_eq!(play_time(LoopMode::Once, 2.0, 2.1), None);
    assert_eq!(play_time(LoopMode::Loop, 2.0, 2.5), Some(0.5));
    assert_eq!(play_time(LoopMode::Loop, 0.0, 2.5), Some(0.0));
    assert_eq!(play_time(LoopMode::HoldOnLastFrame, 2.0, 3.0), Some(2.0));
}

fn event_animation() -> horizon_core_api_pure::bedrock::animation::Animation {
    parse(r#"{"format_version":"1","animations":{"a":{"animation_length":2,
      "sound_effects":{"0":{"effect":"start","locator":"head"},"2":{"effect":"end"}},
      "particle_effects":{"1":{"effect":"dust","locator":"foot","pre_effect_script":"x=1;"}},
      "timeline":{"1":["first","second"]}}}}"#).unwrap().animations.remove(0).1
}

#[test]
fn event_payload_first_frame_and_order() {
    let a = event_animation();
    let events: Vec<_> = events_between(&a, None, 1., LoopMode::Once).collect();
    assert_eq!(events.len(), 4);
    assert_eq!(events[0].kind, KeyframeEventKind::Sound { effect: Some("start".into()), locator: Some("head".into()) });
    assert_eq!(events[1].kind, KeyframeEventKind::Particle { effect: Some("dust".into()), locator: Some("foot".into()), pre_effect_script: Some("x=1;".into()) });
    assert_eq!(events[2].kind, KeyframeEventKind::Instruction("first".into()));
    assert_eq!(events[3].kind, KeyframeEventKind::Instruction("second".into()));
    assert!(events[1..].iter().all(|e| e.time == 1.));
    assert_eq!(events_between(&a, None, 0., LoopMode::Once).count(), 1);
    assert_eq!(events_between(&a, Some(0.), 0., LoopMode::Once).count(), 0);
}

#[test]
fn event_loop_boundaries_and_multiple_cycles() {
    let a = event_animation();
    let times = |from, to| events_between(&a, Some(from), to, LoopMode::Loop).map(|e| e.time).collect::<Vec<_>>();
    assert_eq!(times(1.5, 2.), vec![2.]);
    assert!(times(2., 2.).is_empty());
    assert_eq!(times(1.5, 6.1), vec![2.]);
    assert_eq!(times(2., 2.5), vec![0.]);
}

#[test]
fn event_cursor_stops_resets_and_handles_invalid_time() {
    let a = event_animation();
    for mode in [LoopMode::Once, LoopMode::HoldOnLastFrame] {
        let mut cursor = EventCursor::default();
        assert_eq!(cursor.advance(&a, 0., mode.clone()).count(), 1);
        assert_eq!(cursor.advance(&a, 3., mode.clone()).count(), 4);
        assert_eq!(cursor.advance(&a, 4., mode.clone()).count(), 0);
        assert_eq!(cursor.advance(&a, f32::NAN, mode.clone()).count(), 0);
        assert_eq!(cursor.advance(&a, 0., mode.clone()).count(), 0);
        cursor.reset();
        assert_eq!(cursor.advance(&a, 0., mode).count(), 1);
    }
}

#[test]
fn zero_length_does_not_repeat() {
    let mut a = event_animation();
    a.animation_length = 0.;
    assert_eq!(events_between(&a, None, 10., LoopMode::Loop).count(), 1);
    assert_eq!(events_between(&a, Some(0.), 10., LoopMode::Loop).count(), 0);
}

#[test]
fn loop_cursor_uses_unwrapped_time_and_can_restart() {
    let a = event_animation();
    let mut cursor = EventCursor::default();
    assert_eq!(cursor.advance(&a, 1.5, LoopMode::Loop).count(), 4);
    assert_eq!(cursor.advance(&a, 4.5, LoopMode::Loop).map(|e| e.time).collect::<Vec<_>>(), vec![2.]);
    assert_eq!(cursor.advance(&a, 4.5, LoopMode::Loop).count(), 0);
    assert_eq!(cursor.advance(&a, 5., LoopMode::Loop).map(|e| e.time).collect::<Vec<_>>(), vec![0.]);
    assert_eq!(cursor.advance(&a, 5.6, LoopMode::Loop).map(|e| e.time).collect::<Vec<_>>(), vec![1., 1., 1.]);
    assert_eq!(cursor.advance(&a, 7., LoopMode::Loop).map(|e| e.time).collect::<Vec<_>>(), vec![2.]);
    assert_eq!(cursor.advance(&a, 7.2, LoopMode::Loop).map(|e| e.time).collect::<Vec<_>>(), vec![0.]);
    cursor.reset();
    assert_eq!(cursor.advance(&a, 0., LoopMode::Loop).count(), 1);
}

#[test]
fn large_first_step_discards_overshoot_and_restarts_next_frame() {
    let a = event_animation();
    let mut cursor = EventCursor::default();
    assert_eq!(cursor.advance(&a, 10., LoopMode::Loop).map(|e| e.time).collect::<Vec<_>>(), vec![0., 1., 1., 1., 2.]);
    assert_eq!(cursor.advance(&a, 10., LoopMode::Loop).count(), 0);
    assert_eq!(cursor.advance(&a, 10.5, LoopMode::Loop).map(|e| e.time).collect::<Vec<_>>(), vec![0.]);
    assert_eq!(cursor.advance(&a, 11., LoopMode::Loop).map(|e| e.time).collect::<Vec<_>>(), vec![1., 1., 1.]);
}

#[test]
fn event_bounds_and_invalid_inputs() {
    let mut a = event_animation();
    a.animation_length = 0.5;
    for mode in [LoopMode::Once, LoopMode::HoldOnLastFrame] {
        assert_eq!(events_between(&a, None, 4., mode.clone()).count(), 1);
        assert_eq!(events_between(&a, Some(1.), 4., mode.clone()).count(), 0);
        assert_eq!(events_between(&a, Some(1.), 0., mode.clone()).count(), 0);
        assert_eq!(events_between(&a, None, f32::INFINITY, mode).count(), 0);
    }
}

#[test]
fn geckolib_vector_and_inherited_handles() {
    let c = rotation(r#"{"0":0,"1":{"vector":[0,10,0],"easing":"easeInQuad","easingArgs":[2]}}"#);
    assert_eq!(c.sample(0.5).unwrap(), [0.0, 2.5, 0.0]);
    let c = rotation(r#"{"0":0,"1":{"pre":{"vector":4},"post":{"vector":8},"easing":"easeInBack","easingArgs":[2]},"2":12}"#);
    let Channel::Keyframes(ref keys) = c else { panic!() };
    let inherited = Easing::Curve { family: EasingFamily::Back, direction: EasingDirection::In, args: vec![Expr::Number(2.0)] };
    assert_eq!(keys[1].pre_easing, inherited);
    assert_eq!(keys[1].post_easing, inherited);
    // Back with argument 2: overshoot = 2*1.70158; .25*(.5-overshoot*.5).
    assert!((c.sample(0.5).unwrap()[0] - (-1.20158)).abs() < 0.00001);
    assert_eq!(c.sample(1.0).unwrap(), [8.0; 3]);
    let c = rotation(r#"{"0":0,"1":{"pre":{"vector":4,"easing":"easeInQuad"},"post":{"vector":8},"easing":"easeInBack","easingArgs":[2]}}"#);
    assert_eq!(c.sample(0.5).unwrap(), [1.0; 3]);
}

#[test]
fn easing_families_and_arguments() {
    // At u=.5: sine = 1-sqrt(2)/2; quad=.25; cubic=.125;
    // quart=.0625; quint=.03125; expo=2^-5; circ=1-sqrt(3)/2.
    // back=.25*(.5-1.70158*.5); elastic=1-cos(pi/4)^3*cos(pi/2)=1.
    // bounce=min(121/64, 121/8*(.5-6/11)^2+.5, ...)=.53125.
    for (name, expected) in [
        ("easeInSine", 1.0 - 2.0_f32.sqrt()/2.0), ("easeInQuad", 0.25),
        ("easeInCubic", 0.125), ("easeInQuart", 0.0625), ("easeInQuint", 0.03125),
        ("easeInExpo", 0.03125), ("easeInCirc", 1.0 - 3.0_f32.sqrt()/2.0),
        ("easeInBack", -0.0876975), ("easeInElastic", 1.0), ("easeInBounce", 0.53125),
    ] {
        let c = rotation(&format!(r#"{{"0":0,"1":{{"vector":1,"easing":"{name}"}}}}"#));
        assert!((c.sample(0.5).unwrap()[0] - expected).abs() < 0.00001, "{name}");
    }
    let c = rotation(r#"{"0":0,"1":{"vector":1,"easing":"easeInBack","easingArgs":["query.x"]}}"#);
    assert_eq!(c.sample(0.5), Err(horizon_core_api_pure::bedrock::animation::NeedsMolang));
    // Unknown names fall back to linear, as GeckoLib's EasingType.fromString does.
    let c = rotation(r#"{"0":0,"1":{"vector":2,"easing":"easeSideways"}}"#);
    assert_eq!(c.sample(0.5).unwrap(), [1.0, 1.0, 1.0]);
}

#[test]
fn all_curve_directions_and_step_boundaries() {
    for family in ["Sine", "Quad", "Cubic", "Quart", "Quint", "Expo", "Circ", "Back", "Elastic", "Bounce"] {
        for direction in ["In", "Out", "InOut"] {
            let c = rotation(&format!(r#"{{"0":0,"1":{{"vector":1,"easing":"ease{direction}{family}"}}}}"#));
            assert!(c.sample(0.37).unwrap()[0].is_finite(), "{direction}{family}");
        }
    }
    let c = rotation(r#"{"0":0,"1":{"vector":1,"easing":"step","easingArgs":[4]}}"#);
    assert_eq!(c.sample(0.25).unwrap(), [0.25; 3]);
    assert_eq!(c.sample(0.75).unwrap(), [0.5; 3]);
    assert_eq!(c.sample(0.8).unwrap(), [0.75; 3]);
    assert_eq!(c.sample(1.0).unwrap(), [1.0; 3]);
}

struct Time(f64);
impl horizon_core_api_pure::bedrock::molang::MolangContext for Time {
    fn query(&self, name: &str) -> f64 { if name == "query.anim_time" { self.0 } else { 0.0 } }
    fn variable(&self, _: &str) -> f64 { 0.0 }
    fn set_variable(&mut self, _: &str, _: f64) {}
    fn random(&mut self) -> f64 { 0.0 }
}

#[test]
fn molang_keys_are_evaluated() {
    // Constant channel: x = anim_time * 180 = 90 at t = 0.5; y = sin(90°) = 1; z = pi.
    let c = rotation(r#"["query.anim_time*180","math.sin(90)","math.pi"]"#);
    let v = c.sample_with(0.5, &mut Time(0.5));
    assert!((v[0] - 90.0).abs() < 1e-5 && (v[1] - 1.0).abs() < 1e-5 && (v[2] - std::f32::consts::PI).abs() < 1e-5);
    // Linear between 0 at t=0 and anim_time*10 at t=1, sampled at t=0.5 with anim_time=0.5:
    // end value 5, halfway = 2.5.
    let c = rotation(r#"{"0":0,"1":"query.anim_time*10"}"#);
    assert!((c.sample_with(0.5, &mut Time(0.5))[0] - 2.5).abs() < 1e-5);
    // A malformed expression is reported with its path at parse time.
    let e = parse(&document(r#"{"0":"math.nope(1)"}"#)).unwrap_err();
    assert_eq!(e.path, "animations.walk.bones.leg.rotation.0");
}
