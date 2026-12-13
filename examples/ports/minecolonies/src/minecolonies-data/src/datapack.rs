//! Reading JSON files from datapacks, keyed by resource location.

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::Value;

/// Reads `data/<namespace>/<folder>/**.json` from each root (a datapack or a folder holding
/// `data/`; later roots override earlier ones) as `namespace:relative/path` → JSON.
pub fn read(roots: &[&Path], folder: &str) -> std::io::Result<BTreeMap<String, Value>> {
    let mut out = BTreeMap::new();
    for root in roots {
        let data = root.join("data");
        let data = if data.is_dir() {
            data
        } else {
            root.to_path_buf()
        };
        for ns in std::fs::read_dir(&data)? {
            let ns = ns?;
            let dir = ns.path().join(folder);
            if dir.is_dir() {
                walk(&ns.file_name().to_string_lossy(), &dir, &dir, &mut out)?;
            }
        }
    }
    Ok(out)
}

fn walk(
    ns: &str,
    base: &Path,
    dir: &Path,
    out: &mut BTreeMap<String, Value>,
) -> std::io::Result<()> {
    let mut entries: Vec<_> = std::fs::read_dir(dir)?.collect::<Result<_, _>>()?;
    entries.sort_by_key(|e| e.path());
    for e in entries {
        let p = e.path();
        if p.is_dir() {
            walk(ns, base, &p, out)?;
        } else if p.extension().is_some_and(|x| x == "json") {
            let rel = p
                .strip_prefix(base)
                .unwrap()
                .with_extension("")
                .to_string_lossy()
                .replace('\\', "/");
            let v: Value = serde_json::from_str(&std::fs::read_to_string(&p)?).map_err(|e| {
                std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    format!("{}: {e}", p.display()),
                )
            })?;
            out.insert(format!("{ns}:{rel}"), v);
        }
    }
    Ok(())
}

/// `ResourceLocation`: no namespace means `minecraft`.
pub fn rl(s: &str) -> String {
    if s.contains(':') {
        s.to_owned()
    } else {
        format!("minecraft:{s}")
    }
}
