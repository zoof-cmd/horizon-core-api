//! MineColonies research: the global tree loaded from datapack JSON and each colony's progress.
//!
//! - [`global`]: `researches/**.json` → [`GlobalResearchTree`] (branches, researches, effects,
//!   costs, requirements), with the same validation as `ResearchListener`.
//! - [`local`]: a colony's research ([`ColonyResearch`]): starting, progress, autostart, reset and
//!   the effect strengths other systems query.

pub mod global;
pub mod local;

pub use global::{
    Branch, BranchType, Cost, GlobalResearchTree, Requirement, Research, ResearchEffect,
    read_datapacks,
};
pub use local::{
    Colony, ColonyResearch, EffectManager, LocalResearch, ResearchEvent, ResearchState, StartError,
};

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn data() -> global::ResearchJson {
        let mut m = global::ResearchJson::new();
        m.insert(
            "minecolonies:effects/speed".into(),
            json!({"effect": true, "levels": [0.1, 0.25, 0.5]}),
        );
        m.insert(
            "minecolonies:effects/unlock".into(),
            json!({"effect": true}),
        );
        m.insert(
            "minecolonies:civil".into(),
            json!({"branch-name": "civ", "base-time": 0.5, "sortOrder": 5}),
        );
        m.insert(
            "minecolonies:civil/a".into(),
            json!({"branch": "minecolonies:civil", "researchLevel": 1, "exclusiveChildResearch": true,
                   "effects": [{"id": "minecolonies:effects/speed", "level": 1}],
                   "costs": [{"type": "minecolonies:item_simple", "item": "minecraft:paper", "quantity": 3}]}),
        );
        m.insert(
            "minecolonies:civil/b".into(),
            json!({"branch": "minecolonies:civil", "researchLevel": 2, "parentResearch": "minecolonies:civil/a",
                   "effects": [{"id": "minecolonies:effects/speed", "level": 3}],
                   "requirements": [{"type": "minecolonies:building", "building": "minecolonies:library", "level": 3}]}),
        );
        m.insert(
            "minecolonies:civil/c".into(),
            json!({"branch": "minecolonies:civil", "researchLevel": 2, "parentResearch": "minecolonies:civil/a",
                   "effects": [{"minecolonies:effects/speed": 2}]}),
        );
        // Bad: skips a level.
        m.insert(
            "minecolonies:civil/d".into(),
            json!({"branch": "minecolonies:civil", "researchLevel": 4, "parentResearch": "minecolonies:civil/a"}),
        );
        // Orphaned once d is dropped.
        m.insert(
            "minecolonies:civil/e".into(),
            json!({"branch": "minecolonies:civil", "researchLevel": 5, "parentResearch": "minecolonies:civil/d"}),
        );
        m.insert(
            "minecolonies:unlock/x".into(),
            json!({"branch": "minecolonies:unlock", "autostart": true, "instant": true,
                   "effects": [{"id": "minecolonies:effects/unlock"}],
                   "requirements": [{"type": "minecolonies:research", "research": "minecolonies:civil/a"}]}),
        );
        m
    }

    #[test]
    fn loads_and_validates() {
        let g = GlobalResearchTree::from_json(&data());
        assert!(g.find("minecolonies:civil/d").is_none());
        assert!(g.find("minecolonies:civil/e").is_none());
        let a = g.find("minecolonies:civil/a").unwrap();
        assert_eq!(a.children, ["minecolonies:civil/b", "minecolonies:civil/c"]);
        assert_eq!(a.name, "com.minecolonies.research.civil.a.name");
        assert_eq!(
            a.costs,
            [Cost::Item {
                item: "minecraft:paper".into(),
                count: 3
            }]
        );
        let c = g.find("minecolonies:civil/c").unwrap();
        assert_eq!(c.effects[0].strength, 0.25);
        assert!((c.effects[0].display - 0.15).abs() < 1e-9);
        let civ = g.branch("minecolonies:civil").unwrap();
        assert_eq!(civ.base_time(1), 36);
        assert_eq!(civ.base_time(2), 72);
        assert_eq!(g.branch("minecolonies:unlock").unwrap().name, "Unlock");
        assert_eq!(g.warnings.len(), 2, "{:?}", g.warnings);
    }

    #[test]
    fn colony_flow() {
        let g = GlobalResearchTree::from_json(&data());
        let mut colony: Vec<(String, u32)> = vec![(local::UNIVERSITY.into(), 1)];
        let mut cr = ColonyResearch::new(&g);
        let mut paid = 0;
        let mut pay = |c: &[Cost]| {
            paid += c.iter().map(Cost::count).sum::<u32>();
            true
        };
        assert_eq!(
            cr.try_start(&g, &colony, "minecolonies:civil/b", 1, 5, &mut pay),
            Err(StartError::NotAvailable)
        );
        cr.try_start(&g, &colony, "minecolonies:civil/a", 1, 5, &mut pay)
            .unwrap();
        assert_eq!(paid, 3);
        let mut ticks = 0;
        while cr.university_tick(&g, 1).is_empty() {
            ticks += 1;
        }
        assert_eq!(ticks + 1, 36);
        assert_eq!(cr.effects.strength("minecolonies:effects/speed"), 0.1);

        // b needs university 2 and a library of total level 3.
        colony[0].1 = 2;
        colony.push(("minecolonies:library".into(), 2));
        assert!(matches!(
            cr.try_start(&g, &colony, "minecolonies:civil/b", 2, 5, &mut |_| true),
            Err(StartError::RequirementNotMet(_))
        ));
        colony.push(("minecolonies:library".into(), 1));
        cr.try_start(&g, &colony, "minecolonies:civil/b", 2, 5, &mut |_| true)
            .unwrap();
        // a is exclusive: c is now blocked.
        assert_eq!(
            cr.try_start(&g, &colony, "minecolonies:civil/c", 2, 5, &mut |_| true),
            Err(StartError::NotAvailable)
        );
        while cr.university_tick(&g, 3).is_empty() {}
        assert_eq!(cr.effects.strength("minecolonies:effects/speed"), 0.5);

        // Autostart: requirement (civil/a) met, unlockable-type check skipped only for that branch type.
        let ev = cr.check_autostart(&g, &colony);
        assert_eq!(
            ev,
            [ResearchEvent::Finished("minecolonies:unlock/x".into())]
        );
        assert!(cr.effects.has("minecolonies:effects/unlock"));

        // Undo: a has a started child, b can go.
        assert_eq!(
            cr.reset(&g, "minecolonies:civil/a"),
            Err(local::ResetError::HasStartedChildren)
        );
        cr.reset(&g, "minecolonies:civil/b").unwrap();
        assert_eq!(cr.effects.strength("minecolonies:effects/speed"), 0.1);

        // Saving and loading keeps state and effects.
        let saved: Vec<LocalResearch> = cr.all().cloned().collect();
        let back = ColonyResearch::load(&g, saved);
        assert_eq!(back.effects.strength("minecolonies:effects/speed"), 0.1);
        assert!(back.is_complete("minecolonies:unlock/x"));
    }
}
