//! Java `ModJobsInitializer`: registry names, job constructors and view classes.
//! Registry numeric ids are deliberately not inferred from registration order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ViewKind { Default, Crafter, Delivery }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct JobEntry {
    pub id: &'static str,
    pub java_class: &'static str,
    pub view: ViewKind,
}

impl JobEntry {
    pub fn translation_key(&self) -> String {
        let (namespace, path) = self.id.split_once(':').expect("registered resource location");
        format!("com.{namespace}.job.{path}")
    }

    /// Constructors whose Java serialization has no subclass fields.
    pub fn has_base_nbt(&self) -> bool {
        matches!(self.java_class,
            "JobBuilder" | "JobMiner" | "JobQuarrier" |
            "JobChickenHerder" | "JobComposter" | "JobStudent" |
            "JobSwineHerder" | "JobCook" | "JobShepherd" | "JobFlorist" |
            "JobCowboy" | "JobCombatTraining" | "JobBeekeeper" | "JobPupil" |
            "JobStablemaster" | "JobArcherTraining" | "JobHealer" |
            "JobTeacher" | "JobRabbitHerder" | "JobSmelter" | "JobPlaceholder" |
            "JobRanger" | "JobMarksman" | "JobKnight" | "JobHuscarl" | "JobDruid")
    }
}

pub(crate) const JOBS: &[JobEntry] = &[
    JobEntry { id: "minecolonies:placeholder", java_class: "JobPlaceholder", view: ViewKind::Default },
    JobEntry { id: "minecolonies:builder", java_class: "JobBuilder", view: ViewKind::Default },
    JobEntry { id: "minecolonies:deliveryman", java_class: "JobDeliveryman", view: ViewKind::Delivery },
    JobEntry { id: "minecolonies:miner", java_class: "JobMiner", view: ViewKind::Default },
    JobEntry { id: "minecolonies:lumberjack", java_class: "JobLumberjack", view: ViewKind::Crafter },
    JobEntry { id: "minecolonies:farmer", java_class: "JobFarmer", view: ViewKind::Crafter },
    JobEntry { id: "minecolonies:undertaker", java_class: "JobUndertaker", view: ViewKind::Crafter },
    JobEntry { id: "minecolonies:fisherman", java_class: "JobFisherman", view: ViewKind::Default },
    JobEntry { id: "minecolonies:baker", java_class: "JobBaker", view: ViewKind::Crafter },
    JobEntry { id: "minecolonies:cook", java_class: "JobCook", view: ViewKind::Default },
    JobEntry { id: "minecolonies:shepherd", java_class: "JobShepherd", view: ViewKind::Default },
    JobEntry { id: "minecolonies:cowboy", java_class: "JobCowboy", view: ViewKind::Default },
    JobEntry { id: "minecolonies:stablemaster", java_class: "JobStablemaster", view: ViewKind::Default },
    JobEntry { id: "minecolonies:swineherder", java_class: "JobSwineHerder", view: ViewKind::Default },
    JobEntry { id: "minecolonies:chickenherder", java_class: "JobChickenHerder", view: ViewKind::Default },
    JobEntry { id: "minecolonies:smelter", java_class: "JobSmelter", view: ViewKind::Default },
    JobEntry { id: "minecolonies:ranger", java_class: "JobRanger", view: ViewKind::Default },
    JobEntry { id: "minecolonies:knight", java_class: "JobKnight", view: ViewKind::Default },
    JobEntry { id: "minecolonies:marksman", java_class: "JobMarksman", view: ViewKind::Default },
    JobEntry { id: "minecolonies:huscarl", java_class: "JobHuscarl", view: ViewKind::Default },
    JobEntry { id: "minecolonies:cavalry", java_class: "JobCavalry", view: ViewKind::Default },
    JobEntry { id: "minecolonies:composter", java_class: "JobComposter", view: ViewKind::Default },
    JobEntry { id: "minecolonies:student", java_class: "JobStudent", view: ViewKind::Default },
    JobEntry { id: "minecolonies:archertraining", java_class: "JobArcherTraining", view: ViewKind::Default },
    JobEntry { id: "minecolonies:combattraining", java_class: "JobCombatTraining", view: ViewKind::Default },
    JobEntry { id: "minecolonies:sawmill", java_class: "JobSawmill", view: ViewKind::Crafter },
    JobEntry { id: "minecolonies:blacksmith", java_class: "JobBlacksmith", view: ViewKind::Crafter },
    JobEntry { id: "minecolonies:stonemason", java_class: "JobStonemason", view: ViewKind::Crafter },
    JobEntry { id: "minecolonies:stonesmeltery", java_class: "JobStoneSmeltery", view: ViewKind::Crafter },
    JobEntry { id: "minecolonies:crusher", java_class: "JobCrusher", view: ViewKind::Crafter },
    JobEntry { id: "minecolonies:sifter", java_class: "JobSifter", view: ViewKind::Crafter },
    JobEntry { id: "minecolonies:florist", java_class: "JobFlorist", view: ViewKind::Default },
    JobEntry { id: "minecolonies:enchanter", java_class: "JobEnchanter", view: ViewKind::Crafter },
    JobEntry { id: "minecolonies:researcher", java_class: "JobResearch", view: ViewKind::Default },
    JobEntry { id: "minecolonies:healer", java_class: "JobHealer", view: ViewKind::Default },
    JobEntry { id: "minecolonies:pupil", java_class: "JobPupil", view: ViewKind::Default },
    JobEntry { id: "minecolonies:teacher", java_class: "JobTeacher", view: ViewKind::Default },
    JobEntry { id: "minecolonies:glassblower", java_class: "JobGlassblower", view: ViewKind::Crafter },
    JobEntry { id: "minecolonies:dyer", java_class: "JobDyer", view: ViewKind::Crafter },
    JobEntry { id: "minecolonies:fletcher", java_class: "JobFletcher", view: ViewKind::Crafter },
    JobEntry { id: "minecolonies:mechanic", java_class: "JobMechanic", view: ViewKind::Crafter },
    JobEntry { id: "minecolonies:planter", java_class: "JobPlanter", view: ViewKind::Crafter },
    JobEntry { id: "minecolonies:rabbitherder", java_class: "JobRabbitHerder", view: ViewKind::Default },
    JobEntry { id: "minecolonies:concretemixer", java_class: "JobConcreteMixer", view: ViewKind::Crafter },
    JobEntry { id: "minecolonies:beekeeper", java_class: "JobBeekeeper", view: ViewKind::Default },
    JobEntry { id: "minecolonies:cookassistant", java_class: "JobChef", view: ViewKind::Crafter },
    JobEntry { id: "minecolonies:netherworker", java_class: "JobNetherWorker", view: ViewKind::Crafter },
    JobEntry { id: "minecolonies:quarrier", java_class: "JobQuarrier", view: ViewKind::Default },
    JobEntry { id: "minecolonies:druid", java_class: "JobDruid", view: ViewKind::Default },
    JobEntry { id: "minecolonies:alchemist", java_class: "JobAlchemist", view: ViewKind::Crafter },
    JobEntry { id: "minecolonies:chef", java_class: "JobChef", view: ViewKind::Crafter },
];

pub(crate) fn get(id: &str) -> Option<&'static JobEntry> {
    JOBS.iter().find(|job| job.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn java_jobs_are_unique_and_include_deprecated_alias() {
        let mut ids: Vec<_> = JOBS.iter().map(|job| job.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), 51);
        assert_eq!(get("minecolonies:cookassistant").unwrap().java_class, "JobChef");
        assert_eq!(get("minecolonies:builder").unwrap().translation_key(), "com.minecolonies.job.builder");
        assert_eq!(get("minecolonies:deliveryman").unwrap().view, ViewKind::Delivery);
        assert!(get("other:builder").is_none());
        assert!(get("minecolonies:miner").unwrap().has_base_nbt());
        assert!(!get("minecolonies:deliveryman").unwrap().has_base_nbt());
        assert!(!get("minecolonies:baker").unwrap().has_base_nbt());
        for id in ["ranger", "marksman", "knight", "huscarl", "druid"] {
            assert!(get(&format!("minecolonies:{id}")).unwrap().has_base_nbt());
        }
        assert!(!get("minecolonies:cavalry").unwrap().has_base_nbt());
    }
}
