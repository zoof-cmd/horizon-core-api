//! Loads MineColonies' generated research data. Run with
//! `MINECOLONIES_DATA=<minecolonies>/src/datagen/generated/minecolonies`; skipped otherwise.

use std::collections::BTreeSet;
use std::path::PathBuf;

use minecolonies_research::global::{BranchType, Requirement};
use minecolonies_research::{ColonyResearch, GlobalResearchTree, ResearchEvent, read_datapacks};

fn tree() -> Option<GlobalResearchTree> {
    let root = PathBuf::from(std::env::var_os("MINECOLONIES_DATA")?);
    let json = read_datapacks(&[&root]).expect("read research data");
    Some(GlobalResearchTree::from_json(&json))
}

#[test]
fn loads_all_minecolonies_research() {
    let Some(g) = tree() else { return };
    assert!(g.warnings.is_empty(), "{:#?}", g.warnings);
    assert_eq!(g.branches.len(), 4);
    assert_eq!(g.all().count(), 217);
    assert_eq!(g.effect_categories.len(), 106);
    let order: Vec<&str> = g.sorted_branches().iter().map(|b| b.id.as_str()).collect();
    assert_eq!(
        order,
        [
            "minecolonies:civilian",
            "minecolonies:combat",
            "minecolonies:technology",
            "minecolonies:unlockable"
        ]
    );
    assert_eq!(
        g.branch("minecolonies:unlockable").unwrap().kind,
        BranchType::Unlockables
    );
    // 72 points per level-1 research = 30 minutes.
    assert_eq!(g.branch("minecolonies:combat").unwrap().base_time(1), 72);
    assert_eq!(g.branch("minecolonies:combat").unwrap().hours(6), 16.0);
    for r in g.all() {
        assert!((1..=6).contains(&r.depth), "{}", r.id);
        for e in &r.effects {
            assert!(e.level >= 1, "{} {}", r.id, e.id);
        }
    }
}

/// A colony with three of every building at level 5 researches whatever it can until nothing is left.
#[test]
fn full_colony_researches_whole_tree() {
    let Some(g) = tree() else { return };
    let mut types = BTreeSet::new();
    for r in g.all() {
        for q in &r.requirements {
            match q {
                Requirement::Building { building, .. } => {
                    types.insert(building.clone());
                }
                Requirement::AlternateBuildings { buildings, .. } => {
                    types.extend(buildings.iter().cloned())
                }
                Requirement::Research { .. } => {}
            }
        }
    }
    types.insert(minecolonies_research::local::UNIVERSITY.to_owned());
    // Three of every building: plain `building` requirements sum levels (guard towers up to 12).
    let colony: Vec<(String, u32)> = types
        .into_iter()
        .flat_map(|t| [(t.clone(), 5), (t.clone(), 5), (t, 5)])
        .collect();

    let mut cr = ColonyResearch::new(&g);
    let mut ticks = 0u64;
    loop {
        for ev in cr.check_autostart(&g, &colony) {
            if let ResearchEvent::Available(id) = ev {
                cr.try_start(&g, &colony, &id, 5, 5, &mut |_| true).unwrap();
            }
        }
        let ids: Vec<String> = g.all().map(|r| r.id.clone()).collect();
        let mut started = 0;
        for id in ids {
            if cr.try_start(&g, &colony, &id, 5, 5, &mut |_| true).is_ok() {
                started += 1;
            }
        }
        if started == 0 && cr.in_progress().next().is_none() {
            break;
        }
        while cr.in_progress().next().is_some() {
            cr.university_tick(&g, 3);
            ticks += 1;
        }
    }
    let done = cr.completed().count();
    // Exclusive parents let only one child (and its subtree) be researched.
    let exclusive: Vec<_> = g.all().filter(|r| r.only_child).collect();
    for p in &exclusive {
        let taken = p.children.iter().filter(|c| cr.is_complete(c)).count();
        assert_eq!(taken, 1, "{}", p.id);
    }
    // Everything not finished is either a second level-6 research of a branch (only one is allowed)
    // or sits under a sibling of the child chosen at an exclusive parent.
    for r in g.all().filter(|r| !cr.is_complete(&r.id)) {
        if r.depth == 6 && cr.branch_finished_highest_level(&r.branch) {
            continue;
        }
        let mut cur = r;
        let blocked = loop {
            let Some(parent) = cur.parent.as_ref().and_then(|p| g.find(p)) else {
                break false;
            };
            if parent.only_child
                && !cr.is_complete(&cur.id)
                && parent.children.iter().any(|c| cr.is_complete(c))
            {
                break true;
            }
            cur = parent;
        };
        assert!(blocked, "{} was never researched", r.id);
    }
    eprintln!(
        "finished {done} of {} researches in {ticks} university ticks ({:.0} h)",
        g.all().count(),
        ticks as f64 * 25.0 / 3600.0
    );
    assert!(done > 150);
    assert!(cr.effects.iter().count() > 50);
}
