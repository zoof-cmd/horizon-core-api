//! Every building type has blueprints for levels 1..=max (and none above) in MineColonies'
//! packs. Run with `MINECOLONIES_BLUEPRINTS=<minecolonies>/src/main/resources/blueprints`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use minecolonies_colony::buildings::BuildingRegistry;

fn walk(dir: &Path, out: &mut BTreeMap<String, BTreeSet<i32>>) {
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            walk(&p, out);
        } else if let Some(stem) = p
            .file_name()
            .and_then(|n| n.to_str())
            .and_then(|n| n.strip_suffix(".blueprint"))
        {
            let name = stem.trim_end_matches(|c: char| c.is_ascii_digit());
            if let Ok(level) = stem[name.len()..].parse() {
                out.entry(name.to_owned()).or_default().insert(level);
            }
        }
    }
}

#[test]
fn building_levels_match_blueprints() {
    let Some(root) = std::env::var_os("MINECOLONIES_BLUEPRINTS") else {
        return;
    };
    let mut levels = BTreeMap::new();
    walk(Path::new(&root), &mut levels);
    let r = BuildingRegistry::minecolonies();
    for t in r.types.values() {
        // Placed as a single block, no blueprint.
        if matches!(t.schematic.as_str(), "postbox" | "stash") {
            continue;
        }
        let want: BTreeSet<i32> = (1..=t.max_level).collect();
        assert_eq!(levels.get(&t.schematic), Some(&want), "{}", t.id);
    }
}
