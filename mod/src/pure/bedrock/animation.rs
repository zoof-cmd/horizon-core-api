//! Bedrock animation parsing and numeric sampling.
//!
//! `step` follows GeckoLib, not Bedrock: it is a staircase easing with `easingArgs[0]` steps
//! (default 2), so a default step reaches the halfway value after half the segment rather than
//! holding the previous key until the next one.
//!
//! GeckoLib replicates a scalar to all axes, including rotation and position:
//! <https://github.com/bernie-g/geckolib/blob/main/common/src/main/java/com/geckolib/loading/definition/animation/ActorBoneAnimationKeyframeValues.java#L39-L41>.
//! Values remain in file units (rotation in degrees). A future GeckoLib adapter
//! must negate rotation X and Y and convert all rotation axes to radians:
//! <https://github.com/bernie-g/geckolib/blob/main/common/src/main/java/com/geckolib/loading/definition/animation/ActorBoneAnimationKeyframe.java#L114-L117>.

use super::json::{self, Value};
use super::molang::{self, MolangContext, Program};
use std::fmt;

/// A numeric constant or a Molang expression, compiled when the file is parsed.
#[derive(Debug, Clone, PartialEq)]
pub enum Expr { Number(f32), Molang(Molang) }
/// A Molang expression and its compiled program.
#[derive(Debug, Clone, PartialEq)]
pub struct Molang { pub source: String, pub program: Program }
impl Expr {
    /// Evaluate the expression; numbers are returned as they are.
    pub fn eval(&self, ctx: &mut dyn MolangContext) -> f32 {
        match self { Expr::Number(n) => *n, Expr::Molang(m) => m.program.eval(ctx) as f32 }
    }
}
/// Playback behavior after an animation reaches its end.
#[derive(Debug, Clone, PartialEq)]
pub enum LoopMode { Once, Loop, HoldOnLastFrame }
/// Interpolation mode for a keyframe.
#[derive(Debug, Clone, PartialEq)]
pub enum LerpMode { Linear, CatmullRom, Step }
/// GeckoLib easing curve family.
#[derive(Debug, Clone, PartialEq)]
pub enum EasingFamily { Sine, Quad, Cubic, Quart, Quint, Expo, Circ, Back, Elastic, Bounce }
/// Direction of an easing curve.
#[derive(Debug, Clone, PartialEq)]
pub enum EasingDirection { In, Out, InOut }
/// Easing and its unevaluated arguments.
#[derive(Debug, Clone, PartialEq)]
pub enum Easing {
    Linear(Vec<Expr>), Step(Vec<Expr>), CatmullRom(Vec<Expr>),
    Curve { family: EasingFamily, direction: EasingDirection, args: Vec<Expr> },
}
/// A keyframe with incoming and outgoing values.
#[derive(Debug, Clone, PartialEq)]
pub struct Keyframe { pub time: f32, pub pre: [Expr; 3], pub post: [Expr; 3], pub lerp_mode: LerpMode, pub pre_easing: Easing, pub post_easing: Easing }
/// A constant or time-indexed transform channel.
#[derive(Debug, Clone, PartialEq)]
pub enum Channel { Constant([Expr; 3]), Keyframes(Vec<Keyframe>) }
/// Channels associated with a bone.
#[derive(Debug, Clone, PartialEq)]
pub struct Bone { pub rotation: Option<Channel>, pub position: Option<Channel>, pub scale: Option<Channel> }
/// Event category.
#[derive(Debug, Clone, PartialEq)]
pub enum EventKind { Sound, Particle, Instruction }
/// An event at a time in seconds.
#[derive(Debug, Clone, PartialEq)]
pub struct AnimationEvent { pub time: f32, pub kind: EventKind, pub effect: Option<String>, pub locator: Option<String>, pub script: Option<String> }
/// An event delivered to the caller; fields absent in the source remain absent.
#[derive(Debug, Clone, PartialEq)]
pub enum KeyframeEventKind {
    Sound { effect: Option<String>, locator: Option<String> },
    Particle { effect: Option<String>, locator: Option<String>, pre_effect_script: Option<String> },
    Instruction(String),
}
/// Event payload and its animation-local time in seconds.
#[derive(Debug, Clone, PartialEq)]
pub struct KeyframeEvent { pub kind: KeyframeEventKind, pub time: f32 }

/// Playback position for one entity and one animation instance.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct EventCursor {
    /// Most recently observed unwrapped elapsed time.
    pub last_t: Option<f32>,
    local_t: f64,
    include_start: bool,
}
impl EventCursor {
    /// Clear the position before starting or switching animations.
    pub fn reset(&mut self) { *self = Self::default(); }

    /// Advance using unwrapped elapsed seconds. The cursor advances immediately:
    /// consume the entire iterator to avoid losing events. Backward seeks emit
    /// nothing and reposition the cursor; invalid inputs leave it unchanged.
    pub fn advance<'a>(&mut self, animation: &'a Animation, t: f32, mode: LoopMode) -> impl Iterator<Item = KeyframeEvent> + 'a {
        let length = f64::from(animation.animation_length);
        if !t.is_finite() || t < 0. || !length.is_finite() || length < 0. {
            return event_interval(animation, 0., 0., false, false);
        }
        let previous = self.last_t;
        self.last_t = Some(t);
        if previous.is_some_and(|prev| t < prev) {
            self.local_t = if mode == LoopMode::Loop && length > 0. {
                f64::from(t).rem_euclid(length)
            } else { f64::from(t).min(length) };
            self.include_start = false;
            return event_interval(animation, 0., 0., false, false);
        }
        let delta = f64::from(t) - f64::from(previous.unwrap_or(0.));
        let from = self.local_t;
        let to = (from + delta).min(length);
        let include_start = previous.is_none() || self.include_start;
        let emit = previous.is_none() || delta > 0.;
        if mode == LoopMode::Loop && length > 0. && from + delta >= length && delta > 0. {
            self.local_t = 0.;
            self.include_start = true;
        } else {
            self.local_t = to;
            if emit { self.include_start = false; }
        }
        event_interval(animation, from, to, include_start, emit)
    }
}

struct EventIter<'a> {
    events: Vec<&'a AnimationEvent>,
    previous: Option<f64>,
    end: f64,
    index: usize,
    done: bool,
}
impl Iterator for EventIter<'_> {
    type Item = KeyframeEvent;
    fn next(&mut self) -> Option<Self::Item> {
        while !self.done {
            if self.index == self.events.len() {
                self.done = true;
                continue;
            }
            let event = self.events[self.index];
            self.index += 1;
            let at = f64::from(event.time);
            if at > self.end || self.previous.is_some_and(|prev| at <= prev) { continue; }
            let kind = match event.kind {
                EventKind::Sound => KeyframeEventKind::Sound { effect: event.effect.clone(), locator: event.locator.clone() },
                EventKind::Particle => KeyframeEventKind::Particle { effect: event.effect.clone(), locator: event.locator.clone(), pre_effect_script: event.script.clone() },
                EventKind::Instruction => KeyframeEventKind::Instruction(event.script.clone().unwrap_or_default()),
            };
            return Some(KeyframeEvent { kind, time: event.time });
        }
        None
    }
}

/// Yield events in chronological order over **unwrapped elapsed seconds**.
///
/// `prev_t = None` denotes the first frame and includes time zero; otherwise
/// the start is excluded, except immediately after a loop boundary. A step is
/// clamped at the current cycle's end; excess elapsed time is discarded. The
/// next advancing frame emits time-zero events again. Once/hold stop at the end;
/// zero-length loops fire only once. Backward seeks and invalid times emit
/// nothing. Events outside `[0, animation_length]` are ignored.
///
/// As in GeckoLib [`AnimationController::checkControllerState` and
/// `progressExistingAnimation`](https://github.com/bernie-g/geckolib/blob/e1510b7cf7057b80a726864110b66c9e36d7272b/common/src/main/java/com/geckolib/animation/AnimationController.java),
/// the stage clamps before [`LoopType::LOOP`](https://github.com/bernie-g/geckolib/blob/e1510b7cf7057b80a726864110b66c9e36d7272b/common/src/main/java/com/geckolib/animation/object/LoopType.java)
/// resets it. Use [`EventCursor`] across frames: after a clamped step, absolute
/// elapsed time alone cannot recover the controller's local position.
pub fn events_between(animation: &Animation, prev_t: Option<f32>, t: f32, mode: LoopMode) -> impl Iterator<Item = KeyframeEvent> + '_ {
    let length = f64::from(animation.animation_length);
    let valid = length.is_finite() && length >= 0. && t.is_finite() && t >= 0.
        && prev_t.is_none_or(|p| p.is_finite() && p >= 0. && p <= t);
    let prev = f64::from(prev_t.unwrap_or(0.));
    let repeat = mode == LoopMode::Loop && length > 0.;
    let from = if repeat { prev.rem_euclid(length) } else { prev.min(length) };
    let to = (from + (f64::from(t) - prev)).min(length);
    let include = prev_t.is_none() || (repeat && prev > 0. && from == 0.);
    event_interval(animation, from, to, include, valid && (prev_t.is_none() || f64::from(t) > prev))
}

fn event_interval(animation: &Animation, from: f64, to: f64, include_start: bool, valid: bool) -> EventIter<'_> {
    let length = f64::from(animation.animation_length);
    let mut events: Vec<_> = animation.events.iter()
        .filter(|e| e.time.is_finite() && e.time >= 0. && f64::from(e.time) <= length)
        .collect();
    events.sort_by(|a, b| a.time.total_cmp(&b.time));
    // Inclusive start is used only for time zero on initial playback or after reset.
    let previous = if include_start && from == 0. { None } else { Some(from) };
    let done = !valid || events.is_empty();
    EventIter { events, previous, end: to, index: 0, done }
}
/// One named animation.
#[derive(Debug, Clone, PartialEq)]
pub struct Animation { pub loop_mode: LoopMode, pub animation_length: f32, pub bones: Vec<(String, Bone)>, pub events: Vec<AnimationEvent> }
/// An animation document.
#[derive(Debug, Clone, PartialEq)]
pub struct AnimationFile { pub format_version: String, pub animations: Vec<(String, Animation)> }
/// A malformed animation and its JSON path.
#[derive(Debug, Clone, PartialEq)]
pub struct AnimationError { pub path: String, pub message: String }
/// Sampling requires evaluating Molang.
#[derive(Debug, Clone, PartialEq)]
pub struct NeedsMolang;

impl fmt::Display for AnimationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "{}: {}", self.path, self.message) }
}
impl std::error::Error for AnimationError {}
impl fmt::Display for NeedsMolang {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.write_str("Molang evaluation required") }
}
impl std::error::Error for NeedsMolang {}

fn err(path: &str, message: &str) -> AnimationError { AnimationError { path: path.into(), message: message.into() } }
fn obj<'a>(v: &'a Value, p: &str) -> Result<&'a [(String, Value)], AnimationError> {
    match v { Value::Object(o) => Ok(o), _ => Err(err(p, "expected object")) }
}
fn field<'a>(v: &'a [(String, Value)], key: &str) -> Option<&'a Value> {
    v.iter().find(|(k, _)| k == key).map(|(_, v)| v)
}
fn path(p: &str, key: &str) -> String { if p.is_empty() { key.into() } else { format!("{p}.{key}") } }
fn finite(n: f64, p: &str) -> Result<f32, AnimationError> {
    let n = n as f32;
    if n.is_finite() { Ok(n) } else { Err(err(p, "number must be finite and representable")) }
}
fn timestamp(s: &str, p: &str) -> Result<f32, AnimationError> {
    let n = s.parse::<f64>().map_err(|_| err(p, "expected numeric time"))?;
    finite(n, p)
}
fn text(v: &Value, p: &str) -> Result<String, AnimationError> {
    match v { Value::String(s) => Ok(s.clone()), _ => Err(err(p, "expected string")) }
}
fn expression(v: &Value, p: &str) -> Result<Expr, AnimationError> {
    match v {
        Value::Number(n) => Ok(Expr::Number(finite(*n, p)?)),
        Value::String(s) => match s.parse::<f64>() {
            Ok(n) => Ok(Expr::Number(finite(n, p)?)),
            Err(_) => match molang::compile(s) {
                Ok(program) => Ok(Expr::Molang(Molang { source: s.clone(), program })),
                Err(e) => Err(err(p, &format!("Molang: {e}"))),
            },
        },
        _ => Err(err(p, "expected number or Molang string")),
    }
}
fn vector(v: &Value, p: &str) -> Result<[Expr; 3], AnimationError> {
    match v {
        Value::Array(a) if a.len() == 3 => Ok([expression(&a[0], &path(p, "0"))?, expression(&a[1], &path(p, "1"))?, expression(&a[2], &path(p, "2"))?]),
        Value::Array(_) => Err(err(p, "expected three components")),
        _ => { let n = expression(v, p)?; Ok([n.clone(), n.clone(), n]) }
    }
}
impl Easing {
    fn args(&self) -> &[Expr] {
        match self { Self::Linear(a) | Self::Step(a) | Self::CatmullRom(a) => a, Self::Curve { args, .. } => args }
    }
    /// Apply the GeckoLib curve. A Molang first argument produces NaN; callers
    /// should evaluate it first. Catmull-Rom here duplicates both endpoints.
    /// See [EasingType.java](https://github.com/bernie-g/geckolib/blob/main/common/src/main/java/com/geckolib/animation/object/EasingType.java#L28-L64).
    pub fn apply(&self, u: f32) -> f32 {
        let arg = match self.args().first() { Some(Expr::Number(n)) => Some(*n), Some(Expr::Molang(_)) => Some(f32::NAN), None => None };
        self.apply_arg(u, arg)
    }
    /// Apply the curve with an already evaluated first easing argument.
    pub fn apply_arg(&self, u: f32, arg: Option<f32>) -> f32 {
        if u >= 1.0 { return 1.0; }
        match self {
            Self::Linear(_) => u,
            Self::CatmullRom(_) => 0.5*u + 1.5*u*u-u*u*u,
            Self::Step(_) => {
                let steps = arg.unwrap_or(2.0).trunc();
                if steps < 2.0 || !steps.is_finite() { return f32::NAN; }
                // GeckoLib assigns the final boundary to the preceding step.
                let top = (steps - 1.0) / steps;
                if u > top { top } else { (u * steps).floor().max(0.0).min(steps - 2.0) / steps }
            }
            Self::Curve { family, direction, .. } => {
                let base = |x: f32| -> f32 {
                    match family {
                        EasingFamily::Sine => 1.0 - (x * std::f32::consts::FRAC_PI_2).cos(),
                        EasingFamily::Quad => x.powi(2),
                        EasingFamily::Cubic => x.powi(3),
                        EasingFamily::Quart => x.powi(4),
                        EasingFamily::Quint => x.powi(5),
                        EasingFamily::Expo => 2.0_f32.powf(10.0 * (x - 1.0)),
                        EasingFamily::Circ => 1.0 - (1.0 - x*x).sqrt(),
                        EasingFamily::Back => { let s = arg.unwrap_or(1.0)*1.70158; x*x*((s+1.0)*x-s) },
                        EasingFamily::Elastic => 1.0 - (x * std::f32::consts::FRAC_PI_2).cos().powi(3) * (x * arg.unwrap_or(1.0) * std::f32::consts::PI).cos(),
                        EasingFamily::Bounce => {
                            let b = arg.unwrap_or(0.5);
                            let a = 121.0/16.0*x*x;
                            let c = 121.0/4.0*b*(x-6.0/11.0).powi(2)+1.0-b;
                            let d = 121.0*b*b*(x-9.0/11.0).powi(2)+1.0-b*b;
                            let e = 484.0*b*b*b*(x-10.5/11.0).powi(2)+1.0-b*b*b;
                            a.min(c).min(d).min(e)
                        }
                    }
                };
                match direction {
                    EasingDirection::In => base(u),
                    EasingDirection::Out => 1.0-base(1.0-u),
                    EasingDirection::InOut if u < 0.5 => base(2.0*u)/2.0,
                    EasingDirection::InOut => 1.0-base(2.0*(1.0-u))/2.0,
                }
            }
        }
    }
    fn needs_argument(&self) -> bool {
        matches!(self, Self::Step(_) | Self::Curve { family: EasingFamily::Back | EasingFamily::Elastic | EasingFamily::Bounce, .. })
    }
}
fn easing(fields: &[(String, Value)], p: &str, inherited: Option<&Easing>) -> Result<Easing, AnimationError> {
    let key = if field(fields, "lerp_mode").is_some() { "lerp_mode" } else { "easing" };
    let Some(value) = field(fields, key) else {
        return Ok(inherited.cloned().unwrap_or_else(|| Easing::Linear(Vec::new())));
    };
    let name = text(value, &path(p, key))?.to_ascii_lowercase();
    let args = match field(fields, "easingArgs") {
        None => Vec::new(),
        Some(Value::Array(a)) => a.iter().enumerate().map(|(i,v)| expression(v, &path(&path(p, "easingArgs"), &i.to_string()))).collect::<Result<Vec<_>,_>>()?,
        Some(_) => return Err(err(&path(p, "easingArgs"), "expected array")),
    };
    // GeckoLib's `EasingType.fromString` falls back to linear for unknown names, so files that load
    // in Java keep loading here.
    let linear = |args| Ok(Easing::Linear(args));
    match name.as_str() {
        "linear" | "none" => Ok(Easing::Linear(args)),
        "step" => {
            if matches!(args.first(), Some(Expr::Number(n)) if *n < 2.0) { return Err(err(&path(&path(p, "easingArgs"), "0"), "steps must be at least 2")); }
            Ok(Easing::Step(args))
        },
        "catmullrom" => Ok(Easing::CatmullRom(args)),
        _ => {
            let (direction, family) = if let Some(s) = name.strip_prefix("easeinout") { (EasingDirection::InOut, s) }
                else if let Some(s) = name.strip_prefix("easein") { (EasingDirection::In, s) }
                else if let Some(s) = name.strip_prefix("easeout") { (EasingDirection::Out, s) }
                else { return linear(args); };
            let family = match family {
                "sine" => EasingFamily::Sine, "quad" => EasingFamily::Quad, "cubic" => EasingFamily::Cubic,
                "quart" => EasingFamily::Quart, "quint" => EasingFamily::Quint, "expo" => EasingFamily::Expo,
                "circ" => EasingFamily::Circ, "back" => EasingFamily::Back, "elastic" => EasingFamily::Elastic,
                "bounce" => EasingFamily::Bounce, _ => return linear(args),
            };
            Ok(Easing::Curve { family, direction, args })
        }
    }
}
fn handle(v: &Value, p: &str, parent: &Easing) -> Result<([Expr; 3], Easing), AnimationError> {
    if let Value::Object(o) = v {
        let e = easing(o, p, Some(parent))?;
        let value = field(o, "vector").ok_or_else(|| err(&path(p, "vector"), "missing field"))?;
        Ok((vector(value, &path(p, "vector"))?, e))
    } else { Ok((vector(v, p)?, parent.clone())) }
}
fn channel(v: &Value, p: &str) -> Result<Channel, AnimationError> {
    let Value::Object(entries) = v else { return Ok(Channel::Constant(vector(v, p)?)); };
    if field(entries, "vector").is_some() {
        let e = easing(entries, p, None)?;
        let (v, _) = handle(v, p, &e)?;
        return Ok(Channel::Constant(v));
    }
    if entries.is_empty() { return Err(err(p, "empty keyframe map")); }
    let mut frames: Vec<Keyframe> = Vec::new();
    for (key, value) in entries {
        let kp = path(p, key);
        let time = timestamp(key, &kp)?;
        if frames.iter().any(|f| f.time == time) { return Err(err(&kp, "duplicate keyframe time")); }
        let (pre, post, pre_easing, post_easing) = if let Value::Object(fields) = value {
            let parent = easing(fields, &kp, None)?;
            let center = field(fields, "vector").map(|v| vector(v, &path(&kp, "vector"))).transpose()?;
            let pre = field(fields, "pre").map(|v| handle(v, &path(&kp, "pre"), &parent)).transpose()?;
            let post = field(fields, "post").map(|v| handle(v, &path(&kp, "post"), &parent)).transpose()?;
            let pre = pre.or_else(|| center.clone().map(|v| (v, parent.clone()))).or_else(|| post.clone()).ok_or_else(|| err(&kp, "expected vector, pre or post"))?;
            let post = post.or_else(|| center.map(|v| (v, parent.clone()))).unwrap_or_else(|| pre.clone());
            (pre.0, post.0, pre.1, post.1)
        } else { let x = vector(value, &kp)?; (x.clone(), x, Easing::Linear(Vec::new()), Easing::Linear(Vec::new())) };
        let mode = match &pre_easing { Easing::Step(_) => LerpMode::Step, Easing::CatmullRom(_) => LerpMode::CatmullRom, _ => LerpMode::Linear };
        frames.push(Keyframe { time, pre, post, lerp_mode: mode, pre_easing, post_easing });
    }
    frames.sort_by(|a,b| a.time.total_cmp(&b.time));
    Ok(Channel::Keyframes(frames))
}
fn opt_channel(o: &[(String, Value)], name: &str, p: &str) -> Result<Option<Channel>, AnimationError> {
    field(o, name).map(|v| channel(v, &path(p, name))).transpose()
}
fn optional_text(o: &[(String, Value)], key: &str, p: &str) -> Result<Option<String>, AnimationError> {
    field(o, key).map(|v| text(v, &path(p, key))).transpose()
}
fn events(v: &Value, p: &str, kind: EventKind, out: &mut Vec<AnimationEvent>) -> Result<(), AnimationError> {
    for (time, value) in obj(v, p)? {
        let tp = path(p, time);
        let time = timestamp(time, &tp)?;
        let is_array = matches!(value, Value::Array(_));
        let values: Vec<&Value> = match value { Value::Array(a) => a.iter().collect(), _ => vec![value] };
        for (i, value) in values.iter().enumerate() {
            let ep = if is_array { path(&tp, &i.to_string()) } else { tp.clone() };
            if kind == EventKind::Instruction {
                out.push(AnimationEvent { time, kind: kind.clone(), effect: None, locator: None, script: Some(text(value, &ep)?) });
            } else {
                let o = obj(value, &ep)?;
                out.push(AnimationEvent { time, kind: kind.clone(), effect: optional_text(o, "effect", &ep)?, locator: optional_text(o, "locator", &ep)?, script: optional_text(o, "pre_effect_script", &ep)? });
            }
        }
    }
    Ok(())
}
/// Parse a JSON animation document.
pub fn parse(input: &str) -> Result<AnimationFile, AnimationError> {
    let root = json::parse(input).map_err(|e| err("$", &e.to_string()))?;
    let root = obj(&root, "$")?;
    let format_version = text(field(root, "format_version").ok_or_else(|| err("format_version", "missing field"))?, "format_version")?;
    let animations = obj(field(root, "animations").ok_or_else(|| err("animations", "missing field"))?, "animations")?;
    let mut result = Vec::new();
    for (name, value) in animations {
        let p = path("animations", name);
        let o = obj(value, &p)?;
        let loop_mode = match field(o, "loop") {
            None | Some(Value::Bool(false)) => LoopMode::Once,
            Some(Value::Bool(true)) => LoopMode::Loop,
            Some(Value::String(s)) if s == "hold_on_last_frame" => LoopMode::HoldOnLastFrame,
            _ => return Err(err(&path(&p, "loop"), "invalid loop mode")),
        };
        let mut bones = Vec::new();
        if let Some(v) = field(o, "bones") {
            let bp = path(&p, "bones");
            for (name, value) in obj(v, &bp)? {
                let bone_path = path(&bp, name);
                let b = obj(value, &bone_path)?;
                bones.push((name.clone(), Bone { rotation: opt_channel(b, "rotation", &bone_path)?, position: opt_channel(b, "position", &bone_path)?, scale: opt_channel(b, "scale", &bone_path)? }));
            }
        }
        let mut all_events = Vec::new();
        for (key, kind) in [("sound_effects", EventKind::Sound), ("particle_effects", EventKind::Particle), ("timeline", EventKind::Instruction)] {
            if let Some(v) = field(o, key) { events(v, &path(&p, key), kind, &mut all_events)?; }
        }
        all_events.sort_by(|a,b| a.time.total_cmp(&b.time));
        let mut length = 0.0_f32;
        for (_, bone) in &bones {
            for c in [&bone.rotation, &bone.position, &bone.scale].into_iter().flatten() {
                if let Channel::Keyframes(frames) = c { if let Some(last) = frames.last() { length = length.max(last.time); } }
            }
        }
        for event in &all_events { length = length.max(event.time); }
        if let Some(v) = field(o, "animation_length") {
            length = match v { Value::Number(n) => finite(*n, &path(&p, "animation_length"))?, _ => return Err(err(&path(&p, "animation_length"), "expected number")) };
            if length < 0.0 { return Err(err(&path(&p, "animation_length"), "length must be nonnegative")); }
        }
        result.push((name.clone(), Animation { loop_mode, animation_length: length, bones, events: all_events }));
    }
    Ok(AnimationFile { format_version, animations: result })
}
impl Channel {
    /// Sample numeric values. The destination key controls the segment, as in
    /// GeckoLib's [baking](https://github.com/bernie-g/geckolib/blob/main/common/src/main/java/com/geckolib/loading/definition/animation/ActorBoneAnimationKeyframe.java#L103-L124)
    /// and [triplet construction](https://github.com/bernie-g/geckolib/blob/main/common/src/main/java/com/geckolib/loading/definition/animation/object/KeyframeTriplet.java#L13-L21).
    /// Catmull-Rom uses `0.5*(2*p1 + (p2-p0)*u + (2*p0-5*p1+4*p2-p3)*u² + (-p0+3*p1-3*p2+p3)*u³)`.
    pub fn sample(&self, t: f32) -> Result<[f32; 3], NeedsMolang> {
        self.sample_by(t, &mut |e| match e { Expr::Number(n) => Ok(*n), Expr::Molang(_) => Err(NeedsMolang) })
    }
    /// Sample, evaluating Molang keys and easing arguments with `ctx`
    /// (GeckoLib sets `query.anim_time` and the entity's queries before sampling).
    pub fn sample_with(&self, t: f32, ctx: &mut dyn MolangContext) -> [f32; 3] {
        match self.sample_by::<std::convert::Infallible>(t, &mut |e| Ok(e.eval(ctx))) { Ok(v) => v, Err(never) => match never {} }
    }
    fn sample_by<E>(&self, t: f32, value: &mut dyn FnMut(&Expr) -> Result<f32, E>) -> Result<[f32; 3], E> {
        let mut vec3 = |v: &[Expr; 3]| -> Result<[f32; 3], E> { Ok([value(&v[0])?, value(&v[1])?, value(&v[2])?]) };
        let frames = match self { Channel::Constant(v) => return vec3(v), Channel::Keyframes(f) => f };
        let (Some(first), Some(last)) = (frames.first(), frames.last()) else { return Ok([0.0; 3]); };
        if t < first.time { return vec3(&first.pre); }
        if t >= last.time { return vec3(&last.post); }
        let i = frames.partition_point(|f| f.time <= t).saturating_sub(1);
        let a = &frames[i]; let b = &frames[i+1];
        let p1 = vec3(&a.post)?;
        let p2 = vec3(&b.pre)?;
        let u = (t-a.time)/(b.time-a.time);
        if !matches!(b.pre_easing, Easing::CatmullRom(_)) {
            // Only curves that read an argument evaluate it, so an unused Molang argument is harmless.
            let arg = if b.pre_easing.needs_argument() { b.pre_easing.args().first().map(|e| value(e)).transpose()? } else { None };
            let eased = b.pre_easing.apply_arg(u, arg);
            return Ok(std::array::from_fn(|j| p1[j]+(p2[j]-p1[j])*eased));
        }
        let p0 = if i == 0 { p1 } else { vec3(&frames[i-1].post)? };
        let p3 = if i+2 >= frames.len() { p2 } else { vec3(&frames[i+2].pre)? };
        Ok(std::array::from_fn(|j| 0.5*(2.0*p1[j]+(p2[j]-p0[j])*u+(2.0*p0[j]-5.0*p1[j]+4.0*p2[j]-p3[j])*u*u+(-p0[j]+3.0*p1[j]-3.0*p2[j]+p3[j])*u*u*u)))
    }
}
/// Convert elapsed time to animation-local time.
pub fn play_time(mode: LoopMode, length: f32, elapsed: f32) -> Option<f32> {
    match mode {
        LoopMode::Once => if elapsed > length { None } else { Some(elapsed) },
        LoopMode::Loop => if length == 0.0 { Some(0.0) } else { Some(elapsed.rem_euclid(length)) },
        LoopMode::HoldOnLastFrame => Some(elapsed.min(length)),
    }
}
