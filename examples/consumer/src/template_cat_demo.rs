//! A content-defined cat with its own type, attributes, goal and renderer.
use horizon_core_api::{entity_types::EntityTypeBuilder, mob_ai::{EntityPart, Goal, GoalContext, GoalFlags, GoalRegistrar}};
use mod_api::{BlockEntityDrawContext, CubeFace, EntityRenderState, EntityRenderer, Registrar};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::Relaxed};
static SLEEP_SEEN: AtomicBool = AtomicBool::new(false);
static REPORTED: AtomicBool = AtomicBool::new(false);
static GOAL_STAGES: AtomicU64 = AtomicU64::new(0);
static GOAL_REPORTED: AtomicU64 = AtomicU64::new(0);
static RENDER_STAGES: AtomicU64 = AtomicU64::new(0);
static RENDER_REPORTED: AtomicU64 = AtomicU64::new(0);
static SLEEP_TARGET: AtomicU32 = AtomicU32::new(0);
static SLEEP_CURRENT: AtomicU32 = AtomicU32::new(0);
static SLEEP_PENDING: AtomicBool = AtomicBool::new(false);
// 0 = loaded from disk, 1 = start failed, 2 = start succeeded.
static SLEEP_START_RESULT: AtomicU32 = AtomicU32::new(0);
static SLEEP_REPORT_TICKS: AtomicU32 = AtomicU32::new(0);

pub fn register(r: &mut dyn Registrar) {
    EntityTypeBuilder::template("hca_consumer:probe_cat", "minecraft:cat")
        .attribute("minecraft:max_health", 30.0).shadow_radius(0.3)
        .register_attributes(r).expect("cat attributes");
    r.entity_part("hca_consumer:probe_cat", CatGoals);
    GOAL_STAGES.fetch_or(1, Relaxed);
}
pub fn report_goal(host: &mut dyn mod_api::ServerHost) {
    let stages = GOAL_STAGES.load(Relaxed);
    if stages != GOAL_REPORTED.swap(stages, Relaxed) {
        let _ = host.messages().broadcast(mod_api::Text::literal(format!(
            "hca_goal: part={} attached={} can_use={} started={} path_ok={} path_failed={}",
            stages & 1 != 0, stages & 2 != 0, stages & 4 != 0,
            stages & 8 != 0, stages & 16 != 0, stages & 32 != 0,
        )));
    }
}
pub fn listen() {
    use horizon_core_api::forge::event::entity::EntityJoinLevelEvent;
    horizon_core_api::forge::NeoForge::EVENT_BUS.add_listener::<EntityJoinLevelEvent>(|event| {
        if event.kind != "hca_consumer:probe_cat" { return; }
        let entity = event.host.entity(event.entity);
        let tags = entity.and_then(|entity| entity.tags(&*event.host));
        let target = tags.as_ref().is_some_and(|tags| tags.iter().any(|tag| tag == "hca_sleep_target"));
        eprintln!("hca_sleep_diag: join id={} loaded={} entity_available={} tags={tags:?} saved={target}",
            event.entity, event.loaded_from_disk, entity.is_some());
        if !target { return; }
        SLEEP_TARGET.store(event.entity, Relaxed);
        SLEEP_CURRENT.store(event.entity, Relaxed);
        SLEEP_PENDING.store(!event.loaded_from_disk, Relaxed);
        SLEEP_START_RESULT.store(0, Relaxed);
    });
}
pub fn wake(host: &mut dyn mod_api::ServerHost, event: &mod_api::RunModCommandEvent<'_>) -> mod_api::Flow {
    if event.command.literals.first().map(String::as_str) != Some("hca_wake") { return mod_api::Flow::Continue; }
    let id = SLEEP_CURRENT.load(Relaxed);
    let result = host.entity(id).and_then(|entity| host.living(entity))
        .map(|living| horizon_core_api::sleep_visual::stop_sleeping(host, living));
    let _ = host.messages().broadcast(mod_api::Text::literal(format!("hca_sleep_server: wake={result:?}")));
    mod_api::Flow::Cancel
}
pub fn server_tick(host: &mut dyn mod_api::ServerHost) {
    let joined = SLEEP_TARGET.swap(0, Relaxed);
    let id = if joined != 0 {
        joined
    } else {
        // Reports are transient chat messages: retry while sleeping so a
        // player joining after the first tick still receives the result.
        if SLEEP_REPORT_TICKS.fetch_add(1, Relaxed) % 20 != 0 { return; }
        SLEEP_CURRENT.load(Relaxed)
    };
    if id == 0 { return; }
    let Some(entity) = host.entity(id) else {
        eprintln!("hca_sleep_diag: tick id={id} entity unavailable");
        return
    };
    let Some(living) = host.living(entity) else {
        eprintln!("hca_sleep_diag: tick id={id} living unavailable");
        return
    };
    if SLEEP_PENDING.swap(false, Relaxed) {
        let started = horizon_core_api::sleep_visual::start_sleeping(host, living, [171, 150, 165]);
        SLEEP_START_RESULT.store(if started { 2 } else { 1 }, Relaxed);
    }
    let started = match SLEEP_START_RESULT.load(Relaxed) {
        1 => Some(false),
        2 => Some(true),
        _ => None,
    };
    let sleeping = living.is_sleeping(host);
    if joined == 0 && sleeping != Some(true) { return; }
    let pos = living.sleeping_pos(host);
    let players: Vec<_> = host.players().server_players().into_iter().map(|player| player.uuid()).collect();
    let line = format!("hca_sleep_server: started={started:?} sleeping={sleeping:?} pos={pos:?}");
    let result = host.messages().broadcast(mod_api::Text::literal(line.clone()));
    eprintln!("hca_sleep_diag: broadcast id={id} players={players:?} result={result:?} line={line}");
}
pub fn client_tick(host: &mut dyn mod_api::ClientHost) {
    let stages = RENDER_STAGES.load(Relaxed);
    if stages != RENDER_REPORTED.swap(stages, Relaxed) {
        let _ = host.chat_line(mod_api::Text::literal(format!(
            "hca_sleep_diag: renderer seen={} standing={} sleeping={} other_or_missing={}",
            stages & 1 != 0, stages & 2 != 0, stages & 4 != 0, stages & 8 != 0,
        )));
    }
    if SLEEP_SEEN.load(Relaxed) && !REPORTED.swap(true, Relaxed) {
        let _ = host.chat_line(mod_api::Text::literal("hca_sleep: client pose=sleeping"));
    }
}

struct CatGoals;
#[mod_api::horizon_part]
impl EntityPart for CatGoals {
    fn register_goals(&self, goals: &mut GoalRegistrar<'_>) {
        GOAL_STAGES.fetch_or(2, Relaxed);
        goals.add_goal(0, WalkToProbe { retry_in: 0, moving: false });
    }
}
struct WalkToProbe { retry_in: u8, moving: bool }
impl WalkToProbe {
    fn try_path(&mut self, cx: &mut GoalContext<'_>) {
        self.moving = cx.move_to([175.5, 150.0, 165.5], 1.0);
        GOAL_STAGES.fetch_or(if self.moving { 16 } else { 32 }, Relaxed);
        self.retry_in = 10;
    }
}
impl Goal for WalkToProbe {
    fn name(&self) -> &'static str { "hca_probe_walk" }
    fn flags(&self) -> GoalFlags { GoalFlags::MOVE }
    fn can_use(&mut self, _: &mut GoalContext<'_>) -> bool {
        GOAL_STAGES.fetch_or(4, Relaxed);
        true
    }
    fn start(&mut self, cx: &mut GoalContext<'_>) {
        GOAL_STAGES.fetch_or(8, Relaxed);
        self.try_path(cx);
    }
    fn requires_update_every_tick(&self) -> bool { true }
    fn tick(&mut self, cx: &mut GoalContext<'_>) {
        if !self.moving {
            self.retry_in = self.retry_in.saturating_sub(1);
            if self.retry_in == 0 { self.try_path(cx); }
        }
    }
}

pub struct CatRenderer;
impl EntityRenderer for CatRenderer {
    fn submit(&self, entity: &EntityRenderState, draw: &mut dyn BlockEntityDrawContext) -> Result<(), String> {
        let pose = entity.living.as_ref().map(|living| living.pose);
        RENDER_STAGES.fetch_or(1 | match pose {
            Some(mod_api::Pose::Standing) => 2,
            Some(mod_api::Pose::Sleeping) => 4,
            _ => 8,
        }, Relaxed);
        if entity.living.as_ref().is_some_and(|living| living.pose == mod_api::Pose::Sleeping) {
            SLEEP_SEEN.store(true, Relaxed);
        }
        let face = Some(CubeFace::new("block/stone"));
        draw.cube([-4.0, 0.0, -4.0], [4.0, 8.0, 4.0], [face; 6], 0xffffff);
        Ok(())
    }
}
