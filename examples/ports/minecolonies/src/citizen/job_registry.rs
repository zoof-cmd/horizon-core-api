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

    /// Fresh constructor state only; existing jobs are kept opaque.
    pub fn init_new_nbt(&self, job: &mut mod_api::Compound) -> bool {
        if self.has_base_nbt() { return true; }
        if self.view == ViewKind::Crafter {
            use mod_api::Tag;
            job.insert("progress".into(), Tag::Int(0));
            job.insert("maxCounter".into(), Tag::Int(0));
            job.insert("craftCounter".into(), Tag::Int(0));
            job.insert("secondaryOutputs".into(), Tag::List(vec![]));
            match self.java_class {
                "JobLumberjack" => { job.insert("Tree".into(), Tag::Compound(Default::default())); }
                "JobEnchanter" => { job.insert("waitingticks".into(), Tag::Int(0)); }
                "JobNetherWorker" => {
                    job.insert("craftedResults".into(), Tag::List(vec![]));
                    job.insert("processedResults".into(), Tag::List(vec![]));
                    job.insert("inNether".into(), Tag::Byte(0));
                }
                _ => {}
            }
            return true;
        }
        match self.java_class {
            "JobResearch" => { job.insert("currentMana".into(), mod_api::Tag::Int(0)); }
            "JobFisherman" => { job.insert("newPonds".into(), mod_api::Tag::List(vec![])); }
            // Java writes the mount UUID only when the constructor's null
            // mount has subsequently been set.
            "JobCavalry" => {}
            "JobDeliveryman" => {}
            _ => return false,
        }
        true
    }

    pub fn store_kind(&self) -> Option<crate::request_nbt::JobStoreKind> {
        use crate::request_nbt::JobStoreKind;
        match self.view {
            ViewKind::Crafter => Some(JobStoreKind::Crafter),
            ViewKind::Delivery => Some(JobStoreKind::Delivery),
            ViewKind::Default => None,
        }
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

/// Persisted `AbstractJobCrafter` fields for jobs without extra Java NBT.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CrafterJobNbt {
    original: mod_api::Compound,
    pub store_token: mod_api::Compound,
    pub progress: i32,
    pub max_counter: i32,
    pub craft_counter: i32,
    /// Item compounds are retained intact, including components and extension tags.
    pub secondary_outputs: Vec<mod_api::Compound>,
}

impl CrafterJobNbt {
    pub(crate) fn read(job: &mod_api::Compound) -> Option<Self> {
        use mod_api::Tag;
        let Tag::String(kind) = job.get(&"type".into())? else { return None };
        let entry = get(&kind.to_string().ok()?)?;
        if !matches!(entry.java_class,
            "JobBaker" | "JobSawmill" | "JobBlacksmith" | "JobStoneSmeltery" |
            "JobStonemason" | "JobCrusher" | "JobSifter" | "JobConcreteMixer" |
            "JobGlassblower" | "JobDyer" | "JobFletcher" | "JobMechanic" |
            "JobPlanter" | "JobFarmer" | "JobUndertaker" | "JobAlchemist" |
            "JobChef" | "JobLumberjack" | "JobEnchanter" | "JobNetherWorker") {
            return None;
        }
        // Java allocates a new store on legacy input without a token; the adapter
        // cannot do so without the colony's token source and datastore manager.
        let Tag::Compound(store_token) = job.get(&"DataStoreToken".into())? else { return None };
        crate::request_nbt::read_token(store_token)?;
        let integer = |key: &str| match job.get(&key.into()) {
            None => Some(0),
            Some(Tag::Int(value)) => Some(*value),
            _ => None,
        };
        let secondary_outputs = match job.get(&"secondaryOutputs".into()) {
            None => Vec::new(),
            Some(Tag::List(values)) => values.iter().map(|value| match value {
                Tag::Compound(value) => Some(value.clone()), _ => None,
            }).collect::<Option<Vec<_>>>()?,
            _ => return None,
        };
        Some(Self {
            original: job.clone(), store_token: store_token.clone(),
            progress: integer("progress")?, max_counter: integer("maxCounter")?,
            craft_counter: integer("craftCounter")?, secondary_outputs,
        })
    }

    pub(crate) fn write(&self) -> Option<mod_api::Compound> {
        use mod_api::Tag;
        crate::request_nbt::read_token(&self.store_token)?;
        let mut job = self.original.clone();
        job.insert("DataStoreToken".into(), Tag::Compound(self.store_token.clone()));
        job.insert("progress".into(), Tag::Int(self.progress));
        job.insert("maxCounter".into(), Tag::Int(self.max_counter));
        job.insert("craftCounter".into(), Tag::Int(self.craft_counter));
        job.insert("secondaryOutputs".into(), Tag::List(
            self.secondary_outputs.iter().cloned().map(Tag::Compound).collect()));
        Some(job)
    }
}

/// Java deliveryman job's datastore token and legacy read-only counter.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct DeliveryJobNbt {
    original: mod_api::Compound,
    pub store_token: mod_api::Compound,
    pub legacy_ongoing: i32,
}

impl DeliveryJobNbt {
    pub(crate) fn read(job: &mod_api::Compound) -> Option<Self> {
        use mod_api::Tag;
        if !matches!(job.get(&"type".into()), Some(Tag::String(value)) if value.to_string().ok()?.as_str() == "minecolonies:deliveryman") {
            return None;
        }
        let Tag::Compound(token) = job.get(&"DataStoreToken".into())? else { return None };
        crate::request_nbt::read_token(token)?;
        let legacy_ongoing = match job.get(&"ongoingDeliveries".into()) {
            None => 0, Some(Tag::Int(value)) => *value, _ => return None,
        };
        Some(Self { original: job.clone(), store_token: token.clone(), legacy_ongoing })
    }

    pub(crate) fn write(&self) -> Option<mod_api::Compound> {
        use mod_api::Tag;
        crate::request_nbt::read_token(&self.store_token)?;
        let mut job = self.original.clone();
        job.insert("DataStoreToken".into(), Tag::Compound(self.store_token.clone()));
        // Java reads this legacy counter but does not serialize it.
        job.remove(&"ongoingDeliveries".into());
        Some(job)
    }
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

    #[test]
    fn new_special_jobs_use_java_constructor_defaults() {
        use mod_api::{Compound, Tag};
        let mut research = Compound::default();
        assert!(get("minecolonies:researcher").unwrap().init_new_nbt(&mut research));
        assert_eq!(research.get(&"currentMana".into()), Some(&Tag::Int(0)));
        let mut fisherman = Compound::default();
        assert!(get("minecolonies:fisherman").unwrap().init_new_nbt(&mut fisherman));
        assert_eq!(fisherman.get(&"newPonds".into()), Some(&Tag::List(vec![])));
        let mut cavalry = Compound::default();
        assert!(get("minecolonies:cavalry").unwrap().init_new_nbt(&mut cavalry));
        assert!(!cavalry.contains_key(&"mount".into()));
        let mut crafter = Compound::default();
        assert!(get("minecolonies:baker").unwrap().init_new_nbt(&mut crafter));
        assert_eq!(crafter.get(&"secondaryOutputs".into()), Some(&Tag::List(vec![])));
        assert_eq!(get("minecolonies:baker").unwrap().store_kind(), Some(crate::request_nbt::JobStoreKind::Crafter));
    }

    fn crafter_roundtrip(id: &str) {
        use mod_api::{Compound, Tag};
        let token: Compound = [
            ("NType".into(), Tag::Short(0)),
            ("Data".into(), Tag::Compound([
                ("Id_MSB".into(), Tag::Long(-1)), ("Id_LSB".into(), Tag::Long(42)),
            ].into())),
        ].into();
        let mut input: Compound = [
            ("type".into(), Tag::String(id.into())),
            ("DataStoreToken".into(), Tag::Compound(token.clone())),
            ("progress".into(), Tag::Int(2)),
            ("maxCounter".into(), Tag::Int(7)),
            ("craftCounter".into(), Tag::Int(3)),
            ("secondaryOutputs".into(), Tag::List(vec![Tag::Compound([
                ("id".into(), Tag::String("minecraft:stick".into())),
                ("Count".into(), Tag::Byte(2)), ("future".into(), Tag::Long(8)),
            ].into())])),
            ("unknown".into(), Tag::Long(9)),
        ].into();
        if id == "minecolonies:lumberjack" {
            input.insert("Tree".into(), Tag::Compound(Compound::new()));
        }
        if id == "minecolonies:enchanter" {
            input.insert("waitingticks".into(), Tag::Int(0));
        }
        if id == "minecolonies:netherworker" {
            input.insert("craftedResults".into(), Tag::List(vec![]));
            input.insert("processedResults".into(), Tag::List(vec![]));
            input.insert("inNether".into(), Tag::Byte(0));
        }
        let mut loaded = CrafterJobNbt::read(&input).unwrap();
        assert_eq!(loaded.write(), Some(input.clone()));
        loaded.progress = 11;
        let saved = loaded.write().unwrap();
        let again = CrafterJobNbt::read(&saved).unwrap();
        assert_eq!(again.progress, 11);
        assert_eq!(again.max_counter, 7);
        assert_eq!(again.craft_counter, 3);
        assert_eq!(again.store_token, token);
        assert_eq!(saved.get(&"unknown".into()), Some(&Tag::Long(9)));
        assert_eq!(again.secondary_outputs, loaded.secondary_outputs);
        let mut old = input;
        for key in ["progress", "maxCounter", "craftCounter", "secondaryOutputs"] {
            old.remove(&key.into());
        }
        let defaults = CrafterJobNbt::read(&old).unwrap();
        assert_eq!((defaults.progress, defaults.max_counter, defaults.craft_counter), (0, 0, 0));
        assert!(defaults.secondary_outputs.is_empty());
        assert_eq!(get(id).unwrap().store_kind(), Some(crate::request_nbt::JobStoreKind::Crafter));
    }

    #[test] fn baker_job_nbt_roundtrip() { crafter_roundtrip("minecolonies:baker"); }
    #[test] fn sawmill_job_nbt_roundtrip() { crafter_roundtrip("minecolonies:sawmill"); }
    #[test] fn blacksmith_job_nbt_roundtrip() { crafter_roundtrip("minecolonies:blacksmith"); }
    #[test] fn stonesmeltery_job_nbt_roundtrip() { crafter_roundtrip("minecolonies:stonesmeltery"); }
    #[test] fn stonemason_job_nbt_roundtrip() { crafter_roundtrip("minecolonies:stonemason"); }
    #[test] fn crusher_job_nbt_roundtrip() { crafter_roundtrip("minecolonies:crusher"); }
    #[test] fn sifter_job_nbt_roundtrip() { crafter_roundtrip("minecolonies:sifter"); }
    #[test] fn concrete_mixer_job_nbt_roundtrip() { crafter_roundtrip("minecolonies:concretemixer"); }
    #[test] fn glassblower_job_nbt_roundtrip() { crafter_roundtrip("minecolonies:glassblower"); }
    #[test] fn dyer_job_nbt_roundtrip() { crafter_roundtrip("minecolonies:dyer"); }
    #[test] fn fletcher_job_nbt_roundtrip() { crafter_roundtrip("minecolonies:fletcher"); }
    #[test] fn mechanic_job_nbt_roundtrip() { crafter_roundtrip("minecolonies:mechanic"); }
    #[test] fn planter_job_nbt_roundtrip() { crafter_roundtrip("minecolonies:planter"); }
    #[test] fn farmer_job_nbt_roundtrip() { crafter_roundtrip("minecolonies:farmer"); }
    #[test] fn undertaker_job_nbt_roundtrip() { crafter_roundtrip("minecolonies:undertaker"); }
    #[test] fn alchemist_job_nbt_roundtrip() { crafter_roundtrip("minecolonies:alchemist"); }
    #[test] fn chef_job_nbt_roundtrip() { crafter_roundtrip("minecolonies:chef"); }
    #[test] fn cookassistant_job_nbt_roundtrip() { crafter_roundtrip("minecolonies:cookassistant"); }
    #[test] fn lumberjack_job_nbt_roundtrip() { crafter_roundtrip("minecolonies:lumberjack"); }
    #[test] fn enchanter_job_nbt_roundtrip() { crafter_roundtrip("minecolonies:enchanter"); }
    #[test] fn netherworker_job_nbt_roundtrip() { crafter_roundtrip("minecolonies:netherworker"); }

    #[test]
    fn deliveryman_job_nbt_roundtrip_and_legacy_counter() {
        use mod_api::{Compound, Tag};
        let token: Compound = [
            ("NType".into(), Tag::Short(0)),
            ("Data".into(), Tag::Compound([
                ("Id_MSB".into(), Tag::Long(-1)), ("Id_LSB".into(), Tag::Long(42)),
            ].into())),
        ].into();
        let mut job: Compound = [
            ("type".into(), Tag::String("minecolonies:deliveryman".into())),
            ("DataStoreToken".into(), Tag::Compound(token.clone())),
            ("future".into(), Tag::Long(9)),
        ].into();
        let loaded = DeliveryJobNbt::read(&job).unwrap();
        assert_eq!(loaded.legacy_ongoing, 0);
        assert_eq!(loaded.write(), Some(job.clone()));
        assert_eq!(get("minecolonies:deliveryman").unwrap().store_kind(), Some(crate::request_nbt::JobStoreKind::Delivery));
        job.insert("ongoingDeliveries".into(), Tag::Int(3));
        let loaded = DeliveryJobNbt::read(&job).unwrap();
        assert_eq!(loaded.legacy_ongoing, 3);
        let saved = loaded.write().unwrap();
        assert!(!saved.contains_key(&"ongoingDeliveries".into()));
        assert_eq!(saved.get(&"future".into()), Some(&Tag::Long(9)));
        assert_eq!(DeliveryJobNbt::read(&saved).unwrap().store_token, token);
    }
}
