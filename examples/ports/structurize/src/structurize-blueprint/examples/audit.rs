//! Offline inventory of raw blueprint content; this does not resolve the runtime registry.
use fastnbt::Value;
use std::{collections::BTreeMap, path::PathBuf};
use structurize_blueprint::{Blueprint, Compound};

#[derive(Default)]
struct Counts {
    files: usize,
    bad: usize,
    block_entities: usize,
    palette: usize,
    stacks: usize,
    tagged: usize,
    versions: BTreeMap<String, usize>,
    blocks: BTreeMap<String, usize>,
    items: BTreeMap<String, usize>,
    be: BTreeMap<String, usize>,
    inventories: BTreeMap<String, usize>,
    tag_fields: BTreeMap<String, usize>,
    multipiston_files: usize,
    multipiston_blocks: usize,
}
fn strv(c: &Compound, key: &str) -> Option<String> {
    match c.get(key) {
        Some(Value::String(s)) => Some(s.clone()),
        _ => None,
    }
}
fn walk(value: &Value, counts: &mut Counts) {
    match value {
        Value::Compound(c) => {
            if let Some(id) = strv(c, "id")
                && (c.contains_key("Count") || c.contains_key("count"))
            {
                counts.stacks += 1;
                *counts.items.entry(id).or_default() += 1;
                if let Some(Value::Compound(tag)) = c.get("tag") {
                    counts.tagged += 1;
                    for key in tag.keys() {
                        *counts.tag_fields.entry(key.clone()).or_default() += 1;
                    }
                }
            }
            for v in c.values() {
                walk(v, counts);
            }
        }
        Value::List(items) => {
            for v in items {
                walk(v, counts);
            }
        }
        _ => {}
    }
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let directory = std::env::args_os()
        .nth(1)
        .ok_or("usage: audit <blueprints-directory>")?;
    let mut dirs = vec![PathBuf::from(directory)];
    let mut counts = Counts::default();
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(dir)? {
            let path = entry?.path();
            if path.is_dir() {
                dirs.push(path);
                continue;
            }
            if path.extension().is_none_or(|ext| ext != "blueprint") {
                continue;
            }
            counts.files += 1;
            let bp = match Blueprint::read_file(&path) {
                Ok(bp) => bp,
                Err(error) => {
                    eprintln!("{}: {error}", path.display());
                    counts.bad += 1;
                    continue;
                }
            };
            let multi = if bp
                .palette
                .iter()
                .any(|state| state.name == "multipiston:multipistonblock")
            {
                bp.iter_blocks()
                    .filter(|(_, _, _, state)| state.name == "multipiston:multipistonblock")
                    .count()
            } else {
                0
            };
            if multi > 0 {
                counts.multipiston_files += 1;
                counts.multipiston_blocks += multi;
            }
            *counts
                .versions
                .entry(format!("{:?}", bp.data_version))
                .or_default() += 1;
            counts.palette += bp.palette.len();
            for state in bp.palette {
                *counts.blocks.entry(state.name).or_default() += 1;
            }
            counts.block_entities += bp.tile_entities.len();
            for be in bp.tile_entities {
                let id = strv(&be, "id").unwrap_or_else(|| "<missing>".into());
                *counts.be.entry(id.clone()).or_default() += 1;
                for key in ["inventory", "Items", "items"] {
                    if let Some(Value::List(items)) = be.get(key) {
                        let with_id = items
                            .iter()
                            .filter(
                                |item| matches!(item, Value::Compound(c) if c.contains_key("id")),
                            )
                            .count();
                        *counts
                            .inventories
                            .entry(format!("{id}:{key}:{}:with_id={with_id}", items.len()))
                            .or_default() += 1;
                    }
                }
                walk(&Value::Compound(be), &mut counts);
            }
        }
    }
    println!(
        "files {} bad {} palette_entries {} block_entities {} stacks {} tagged {}",
        counts.files,
        counts.bad,
        counts.palette,
        counts.block_entities,
        counts.stacks,
        counts.tagged
    );
    println!("versions {:?}", counts.versions);
    println!("inventories {:?}", counts.inventories);
    println!("tag_fields {:?}", counts.tag_fields);
    println!(
        "multipiston files {} blocks {}",
        counts.multipiston_files, counts.multipiston_blocks
    );
    println!(
        "BLOCKS {:#?}\nITEMS {:#?}\nBLOCK_ENTITIES {:#?}",
        counts.blocks, counts.items, counts.be
    );
    if counts.bad > 0 {
        return Err("one or more blueprints could not be read".into());
    }
    Ok(())
}
