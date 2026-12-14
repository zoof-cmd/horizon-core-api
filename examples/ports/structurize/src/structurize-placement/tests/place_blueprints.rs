//! Builds real MineColonies blueprints into a `MemoryWorld` and checks the result.
//! Run with `MINECOLONIES_BLUEPRINTS=<.../resources/blueprints>`; skipped otherwise.

use std::path::{Path, PathBuf};

use structurize_blueprint::{BlockState, Blueprint, Pos, Rotation, RotationMirror};
use structurize_placement::colony::{self, NEW_BUILDING, REMOVAL, UPGRADE};
use structurize_placement::rules::{
    FLUID_SUBSTITUTION, SOLID_SUBSTITUTION, SUBSTITUTION, TAG_SUBSTITUTION,
};
use structurize_placement::{
    BlockRules, BuildJob, HeuristicRules, MemoryWorld, Structure, WorkerBuilder, World,
};

fn blocks(bp: &Blueprint) -> impl Iterator<Item = (Pos, &BlockState)> {
    bp.iter_blocks()
        .map(|(x, y, z, s)| (Pos::new(x.into(), y.into(), z.into()), s))
}

fn root() -> Option<PathBuf> {
    std::env::var_os("MINECOLONIES_BLUEPRINTS").map(PathBuf::from)
}

fn load(root: &Path, rel: &str, rm: RotationMirror) -> Blueprint {
    let mut bp = Blueprint::read_file(root.join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"));
    bp.set_rotation_mirror(rm);
    bp
}

/// Flat world: dirt up to y=63, grass on top at y=64, plus some stone and water inside the site.
fn flat_world(st: &Structure) -> MemoryWorld {
    let mut w = MemoryWorld::new();
    let s = st.size();
    let a = st.world_pos(Pos::new(-2, 0, -2));
    let b = st.world_pos(Pos::new(s.x + 1, 0, s.z + 1));
    w.fill(
        Pos::new(a.x, 60, a.z),
        Pos::new(b.x, 63, b.z),
        &BlockState::new("minecraft:dirt"),
    );
    w.fill(
        Pos::new(a.x, 64, a.z),
        Pos::new(b.x, 64, b.z),
        &BlockState::new("minecraft:grass_block"),
    );
    // Some junk the builder must clear.
    let c = st.center;
    w.fill(
        Pos::new(c.x - 1, 65, c.z - 1),
        Pos::new(c.x + 1, 67, c.z + 1),
        &BlockState::new("minecraft:stone"),
    );
    w.set_block(
        Pos::new(c.x + 2, 65, c.z),
        BlockState::new("minecraft:water").with("level", "0"),
    );
    // The player places the hut block first; builders never touch it.
    if let Some(hut) = st.state_at(st.local_from_world(c)) {
        w.set_block(c, hut.clone());
    }
    w
}

/// Positions whose world block differs from what the blueprint asks for.
fn mismatches(
    w: &MemoryWorld,
    st: &Structure,
    rules: &dyn BlockRules,
) -> Vec<(Pos, BlockState, BlockState)> {
    let mut out = Vec::new();
    for (local, s) in blocks(st.blueprint) {
        let wp = st.world_pos(local);
        let ws = w.block(wp);
        let ok = match s.name.as_str() {
            SUBSTITUTION | TAG_SUBSTITUTION => true,
            SOLID_SUBSTITUTION => true,
            FLUID_SUBSTITUTION => true,
            _ if s.name == "minecraft:structure_void" => true,
            // Builders never touch these.
            _ if rules.is_builder_undestroyable(&ws) => true,
            _ => &ws == s,
        };
        if !ok {
            out.push((local, s.clone(), ws));
        }
    }
    out
}

fn build(root: &Path, rel: &str, rm: RotationMirror) -> (MemoryWorld, usize, WorkerBuilder) {
    let bp = load(root, rel, rm);
    let rules = HeuristicRules;
    let st = Structure::new(&bp, Pos::new(100, 65, -40), &rules);
    let mut world = flat_world(&st);
    let mut b = WorkerBuilder {
        unlimited: true,
        ..Default::default()
    };
    let mut job = BuildJob::new(&st, NEW_BUILDING);
    let steps = colony::run_to_completion(&mut job, &mut world, &st, &mut b, 2_000_000)
        .unwrap_or_else(|e| panic!("{rel}: stopped with {e:?} in {:?}", job.stage()));
    let bad = mismatches(&world, &st, &rules);
    if !bad.is_empty() {
        for (p, want, got) in bad.iter().take(15) {
            eprintln!("{rel} {rm:?} {p:?}: want {want:?}, got {got:?}");
        }
        panic!(
            "{rel} {rm:?}: {} of {} blocks differ",
            bad.len(),
            bp.volume()
        );
    }
    (world, steps, b)
}

const SAMPLES: &[&str] = &[
    "minecolonies/spacewars/fundamentals/builder1.blueprint",
    "minecolonies/medievaloak/fundamentals/builder1.blueprint",
    "minecolonies/jungle/fundamentals/builder1.blueprint",
    "minecolonies/shire/fundamentals/builder1.blueprint",
];

#[test]
fn builds_sample_huts_in_all_orientations() {
    let Some(root) = root() else { return };
    for rel in SAMPLES {
        for rm in RotationMirror::ALL {
            let (world, steps, b) = build(&root, rel, rm);
            let used: u64 = b.consumed.values().sum();
            eprintln!(
                "{rel} {rm:?}: {steps} steps, {used} items, {} writes, {} entities",
                world.writes,
                world.entities.len()
            );
            assert!(used > 0);
        }
    }
}

#[test]
fn upgrade_on_top_of_built_level_finishes() {
    let Some(root) = root() else { return };
    let rel1 = "minecolonies/medievaloak/fundamentals/builder1.blueprint";
    let rel2 = "minecolonies/medievaloak/fundamentals/builder2.blueprint";
    let rm = RotationMirror {
        rotation: Rotation::Clockwise90,
        mirrored: false,
    };
    let (mut world, _, _) = build(&root, rel1, rm);
    let bp2 = load(&root, rel2, rm);
    let rules = HeuristicRules;
    let st = Structure::new(&bp2, Pos::new(100, 65, -40), &rules);
    let mut b = WorkerBuilder {
        unlimited: true,
        ..Default::default()
    };
    let mut job = BuildJob::new(&st, UPGRADE);
    colony::run_to_completion(&mut job, &mut world, &st, &mut b, 2_000_000).expect("upgrade");
    let bad = mismatches(&world, &st, &rules);
    assert!(
        bad.is_empty(),
        "{} blocks differ after upgrade: {:?}",
        bad.len(),
        &bad[..bad.len().min(5)]
    );
}

#[test]
fn removal_clears_the_building() {
    let Some(root) = root() else { return };
    let rel = SAMPLES[1];
    let (mut world, _, _) = build(&root, rel, RotationMirror::NONE);
    let bp = load(&root, rel, RotationMirror::NONE);
    let rules = HeuristicRules;
    let st = Structure::new(&bp, Pos::new(100, 65, -40), &rules);
    let mut b = WorkerBuilder {
        unlimited: true,
        ..Default::default()
    };
    let mut job = BuildJob::new(&st, REMOVAL);
    colony::run_to_completion(&mut job, &mut world, &st, &mut b, 2_000_000).expect("removal");
    let left: Vec<_> = blocks(&bp)
        .filter(|(l, s)| {
            let ws = world.block(st.world_pos(*l));
            // The hut is IBuilderUndestroyable: the colony removes it, not the builder.
            !s.is_air()
                && !s.name.starts_with("structurize:")
                && !ws.is_air()
                && !rules.is_builder_undestroyable(&ws)
        })
        .map(|(l, _)| (l, world.block(st.world_pos(l))))
        .collect();
    assert!(
        left.is_empty(),
        "{} blocks left: {:?}",
        left.len(),
        &left[..left.len().min(5)]
    );
    assert!(
        b.received.values().sum::<u64>() > 0,
        "removal should return items"
    );
}

#[test]
fn missing_items_are_requested() {
    let Some(root) = root() else { return };
    let bp = load(&root, SAMPLES[0], RotationMirror::NONE);
    let rules = HeuristicRules;
    let st = Structure::new(&bp, Pos::new(0, 65, 0), &rules);
    let mut world = flat_world(&st);
    let mut b = WorkerBuilder::default();
    let mut job = BuildJob::new(&st, NEW_BUILDING);
    match colony::run_to_completion(&mut job, &mut world, &st, &mut b, 2_000_000) {
        Err(colony::StepOutcome::NeedsItems(items)) => assert!(!items.is_empty()),
        other => panic!("expected a request for items, got {other:?}"),
    }
}

#[test]
fn material_count_matches_what_the_build_consumes() {
    let Some(root) = root() else { return };
    let bp = load(&root, SAMPLES[1], RotationMirror::NONE);
    let rules = HeuristicRules;
    let st = Structure::new(&bp, Pos::new(0, 65, 0), &rules);
    let mut world = flat_world(&st);
    let mut b = WorkerBuilder::default();
    let mut count = structurize_placement::MaterialRequest::new(&st, 0);
    let needed = count.run(&mut world, &st, &mut b, 10_000_000);
    assert!(!needed.is_empty());
    assert!(count.stage.is_none());
    // Every item the builder later consumes was asked for.
    let mut b = WorkerBuilder {
        unlimited: true,
        ..Default::default()
    };
    let mut job = BuildJob::new(&st, NEW_BUILDING);
    colony::run_to_completion(&mut job, &mut world, &st, &mut b, 2_000_000).unwrap();
    for id in b.consumed.keys() {
        assert!(needed.iter().any(|n| &n.id == id), "{id} was not counted");
    }
}
