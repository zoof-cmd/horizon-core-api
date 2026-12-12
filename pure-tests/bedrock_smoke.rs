//! Parse every `*.geo.json` / `*.animation.json` in `$HCA_SMOKE_DIR` (skipped when unset).
#[test]
fn smoke_directory() {
    let Ok(dir) = std::env::var("HCA_SMOKE_DIR") else { return };
    let mut failures = Vec::new();
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        let name = path.display().to_string();
        let text = std::fs::read_to_string(&path).unwrap();
        let text = text.trim_start_matches('\u{feff}');
        let result = if name.ends_with(".geo.json") {
            horizon_core_api_pure::bedrock::geo::parse_geo(text).map(|g| format!("{} models, {} bones", g.len(), g.iter().map(|m| m.bones.len()).sum::<usize>())).map_err(|e| e.to_string())
        } else {
            horizon_core_api_pure::bedrock::animation::parse(text).map(|a| {
                let mut numeric = 0; let mut molang = 0;
                for (_, anim) in &a.animations { for (_, b) in &anim.bones { for c in [&b.rotation, &b.position, &b.scale].into_iter().flatten() {
                    if c.sample(0.3).is_ok() { numeric += 1 } else { molang += 1 }
                }}}
                format!("{} animations, channels numeric={numeric} molang={molang}", a.animations.len())
            }).map_err(|e| e.to_string())
        };
        match &result { Ok(s) => println!("OK   {name}: {s}"), Err(e) => { println!("FAIL {name}: {e}"); failures.push(name) } }
    }
    assert!(failures.is_empty(), "{failures:?}");
}
