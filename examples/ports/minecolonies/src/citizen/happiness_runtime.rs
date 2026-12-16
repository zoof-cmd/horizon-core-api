//! Daily happiness factors that can be reconstructed from colony NBT.
use minecolonies_colony::citizen::{CitizenData, HappinessContext};
use minecolonies_colony::citizen::happiness::{functions, guard_factor, mystical_site_factor};
use minecolonies_data::{colony::Diseases, rand::JavaRandom};
use mod_api::{Compound, Tag};

struct Context {
    school: f64,
    security: Option<f64>,
    housing: Option<f64>,
    unemployment: Option<f64>,
    mystical: Option<f64>,
    research: f64,
}

impl HappinessContext for Context {
    fn function(&self, key: &str) -> Option<f64> {
        match key {
            functions::SCHOOL => Some(self.school),
            functions::SECURITY => self.security,
            functions::HOUSING => self.housing,
            functions::UNEMPLOYMENT => self.unemployment,
            functions::MYSTICAL_SITE => self.mystical,
            // TODO(Port) group 5: social includes live sickness; health, food,
            // sleep and idle-at-job need entity, food registry or AI state.
            _ => None,
        }
    }

    fn happiness_effect(&self) -> f64 {
        self.research
    }
}

fn buildings(colony: &Compound) -> Option<Vec<&Compound>> {
    let Some(Tag::Compound(manager)) = colony.get(&"buildingManager".into()) else { return None };
    let Some(Tag::List(entries)) = manager.get(&"buildings".into()) else { return None };
    entries.iter().map(|entry| match entry { Tag::Compound(b) => Some(b), _ => None }).collect()
}

fn position(b: &Compound) -> Option<[i32; 3]> {
    let Some(Tag::Compound(p)) = b.get(&"location".into()) else { return None };
    let (Some(Tag::Int(x)), Some(Tag::Int(y)), Some(Tag::Int(z))) =
        (p.get(&"x".into()), p.get(&"y".into()), p.get(&"z".into())) else { return None };
    Some([*x, *y, *z])
}

fn level(b: &Compound) -> Option<i32> {
    match b.get(&"level".into()).or_else(|| b.get(&"schematicLevel".into())) {
        Some(Tag::Int(level)) => Some(*level),
        None => Some(0),
        _ => None,
    }
}

fn guard(c: &CitizenData) -> Option<bool> {
    let Some(job) = &c.job else { return Some(false) };
    let entry = super::job_registry::get(&job.kind)?;
    Some(matches!(entry.java_class, "JobRanger" | "JobMarksman" | "JobKnight"
        | "JobHuscarl" | "JobCavalry" | "JobDruid"))
}

fn context(c: &CitizenData, citizens: &[CitizenData], colony: &Compound) -> Context {
    let pupil = c.job.as_ref().is_some_and(|job| job.kind == "minecolonies:pupil");
    let school = if c.child { if pupil { 2.0 } else { 0.0 } } else { 1.0 };
    let security = citizens.iter().try_fold((0_u32, 0_u32), |(guards, others), citizen|
        Some(if guard(citizen)? { (guards + 1, others) } else { (guards, others + 1) }))
        .map(|(guards, others)| guard_factor(guards, others));
    let all = buildings(colony);
    let mut housing = None;
    let mut mystical = None;
    let mut unemployment = if c.child { Some(1.0) } else { None };
    if let Some(all) = &all {
        let registry = minecolonies_colony::buildings::BuildingRegistry::minecolonies();
        let mut home = Some(0.0);
        let mut max_mystical = Some(0);
        for b in all {
            let Some(Tag::String(kind)) = b.get(&"type".into()) else { home = None; max_mystical = None; break };
            let Some(pos) = position(b) else { home = None; max_mystical = None; break };
            let kind = kind.to_string_lossy();
            if kind == "minecolonies:mysticalsite" {
                max_mystical = max_mystical.zip(level(b)).map(|(a, b)| a.max(b));
            }
            let building = minecolonies_colony::buildings::Building::new(&kind, pos, "", "");
            if let Some(key) = minecolonies_colony::population::living_module(&registry, &building) {
                match super::housing::read(b, key) {
                    Some(living) if living.residents.contains(&c.id) => home = level(b).map(|v| f64::from(v) / 3.0),
                    Some(_) => {}
                    None => { home = None; break; }
                }
            }
        }
        housing = home;
        mystical = max_mystical.map(mystical_site_factor);
        if !c.child {
            unemployment = match c.job.as_ref().and_then(|job| job.work_pos) {
                None => Some(0.5),
                Some(pos) => match all.iter().find(|b| position(b) == Some(pos)) {
                    Some(b) => level(b).map(|v| if v > 3 { 2.0 } else { 1.0 }),
                    None => Some(0.5),
                },
            };
        }
    }
    Context { school, security, housing, unemployment, mystical, research: 0.0 }
}

/// Calculate the view's happiness from the current colony snapshot. Unknown
/// live factors retain their last persisted values until their consumers exist.
fn citizens(colony: &Compound, seed: i64) -> Option<Vec<CitizenData>> {
    let records = crate::colony_manager::ColonyManager::citizens(colony).ok()?;
    let names = super::names::for_colony(colony)?;
    let mut rand = JavaRandom::new(seed);
    records.iter().map(|record| super::decode::read(
        record, &Diseases::default(), &mut rand,
        &mut |rng, female| names.generate(rng, female, &|_| false),
    ).map(|loaded| loaded.model)).collect()
}

fn calculate(colony: &Compound, citizen: &CitizenData, citizens: &[CitizenData], research: f64) -> f64 {
    let mut ctx = context(citizen, citizens, colony);
    ctx.research = research;
    let mut happiness = citizen.happiness.clone();
    happiness.happiness(&ctx)
}

pub(crate) fn current(colony: &Compound, citizen: &CitizenData) -> Option<f64> {
    let research = crate::research_runtime::effect_strength(colony, "minecolonies:effects/happinessmultiplier")?;
    let citizens = citizens(colony, i64::from(citizen.id))?;
    Some(calculate(colony, citizen, &citizens, research))
}

/// `Colony.getOverallHappiness`: arithmetic mean, or 5.5 for an empty colony.
pub(crate) fn overall(colony: &Compound) -> Option<f64> {
    let records = crate::colony_manager::ColonyManager::citizens(colony).ok()?;
    if records.is_empty() { return Some(5.5); }
    let research = crate::research_runtime::effect_strength(colony, "minecolonies:effects/happinessmultiplier")?;
    let citizens = citizens(colony, 0)?;
    let sum: f64 = citizens.iter().map(|citizen| calculate(colony, citizen, &citizens, research)).sum();
    Some(sum / citizens.len() as f64)
}

/// Stage all residents against one snapshot, then save atomically through the
/// same stale-record checks as other citizen changes.
pub(crate) fn daily(colony: &mut Compound, time: i64) -> Option<()> {
    let records = crate::colony_manager::ColonyManager::citizens(colony).ok()?;
    let names = super::names::for_colony(colony)?;
    let mut rand = JavaRandom::new(time);
    let mut loaded = records.iter().map(|record| super::decode::read(
        record, &Diseases::default(), &mut rand,
        &mut |rng, female| names.generate(rng, female, &|_| false),
    )).collect::<Option<Vec<_>>>()?;
    let snapshot: Vec<_> = loaded.iter().map(|citizen| citizen.model.clone()).collect();
    let mut next = colony.clone();
    for citizen in &mut loaded {
        let ctx = context(&citizen.model, &snapshot, colony);
        super::happiness_nbt::advance_available(&mut citizen.model.happiness, &ctx);
        crate::colony_manager::ColonyManager::save_citizen(&mut next, citizen).ok()?;
    }
    *colony = next;
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use minecolonies_colony::citizen::happiness::{HappinessHandler, Modifier, Supplier, HEALTH, HOMELESSNESS, UNEMPLOYMENT};

    #[test]
    fn empty_colony_happiness_is_java_default() {
        assert_eq!(overall(&Compound::new()), Some(5.5));
        assert_eq!(overall(&[("citizens".into(), Tag::Int(1))].into()), None);
    }

    #[test]
    fn research_increases_the_weighted_happiness_and_is_capped() {
        let mut ctx = Context { school: 1.0, security: None, housing: None,
            unemployment: None, mystical: None, research: 0.0 };
        let mut handler = HappinessHandler::default();
        handler.modifiers.clear();
        handler.add(Modifier::fixed("test", 1.0, Supplier::Static(0.5)));
        assert_eq!(handler.happiness(&ctx), 5.0);
        handler.invalidate();
        ctx.research = 0.5;
        assert_eq!(handler.happiness(&ctx), 7.5);
        handler.invalidate();
        ctx.research = 2.0;
        assert_eq!(handler.happiness(&ctx), 10.0);
    }

    #[test]
    fn daily_saves_known_factors_and_preserves_unavailable_days() {
        let citizen: Compound = [
            ("id".into(), Tag::Int(7)), ("name".into(), Tag::String("Ada".into())),
            ("suffix".into(), Tag::String("_a".into())), ("soundProfile".into(), Tag::Int(0)),
            ("height".into(), Tag::Double(1.0_f64.to_bits())),
            ("future".into(), Tag::Int(44)),
        ].into();
        let mut colony: Compound = [
            ("citizens".into(), Tag::List(vec![Tag::Compound(citizen)])),
            ("buildingManager".into(), Tag::Compound([
                ("buildings".into(), Tag::List(vec![])),
            ].into())),
        ].into();
        daily(&mut colony, 100).unwrap();
        let records = crate::colony_manager::ColonyManager::citizens(&colony).unwrap();
        assert_eq!(records[0].get(&"future".into()), Some(&Tag::Int(44)));
        let happiness = super::super::happiness_nbt::HappinessNbt::read(&records[0], true).unwrap();
        assert_eq!(happiness.handler.get(HOMELESSNESS).unwrap().days(), 1);
        assert_eq!(happiness.handler.get(UNEMPLOYMENT).unwrap().days(), 1);
        assert_eq!(happiness.handler.get(HEALTH).unwrap().days(), 0);
    }
}
