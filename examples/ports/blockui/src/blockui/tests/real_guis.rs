//! Every window of MineColonies, Structurize and BlockUI loads. Set `BLOCKUI_RESOURCES` to their
//! `src/main/resources` folders, separated by `:`; without it the test does nothing.

use std::collections::BTreeMap;
use std::path::Path;

use blockui::{Kind, PaneParams, build_window, load_guis};

#[test]
fn all_windows_load() {
    let Ok(dirs) = std::env::var("BLOCKUI_RESOURCES") else {
        eprintln!("BLOCKUI_RESOURCES not set, skipping");
        return;
    };
    let mut all: BTreeMap<String, PaneParams> = BTreeMap::new();
    for d in dirs.split(':').filter(|d| !d.is_empty()) {
        let (found, failed) = load_guis(Path::new(d));
        assert!(failed.is_empty(), "{failed:?}");
        all.extend(found);
    }
    assert!(all.len() >= 100, "only {} windows", all.len());
    let mut kinds: BTreeMap<String, usize> = BTreeMap::new();
    for (key, params) in &all {
        let w = build_window(params).unwrap_or_else(|e| panic!("{key}: {e}"));
        for e in w.walk() {
            let name = match &e.kind {
                Kind::Unknown(t) => panic!("{key}: unknown pane type {t}"),
                Kind::Layout { source } => {
                    let s = source
                        .as_deref()
                        .unwrap_or_else(|| panic!("{key}: layout without source"));
                    assert!(all.contains_key(s), "{key}: layout {s} not found");
                    "layout"
                }
                Kind::Window { .. } => "window",
                Kind::View { .. } => "view",
                Kind::Group { .. } => "group",
                Kind::ScrollGroup { .. } => "scrollgroup",
                Kind::List(_) => "list",
                Kind::Text(_) => "text",
                Kind::Button(_) => "button",
                Kind::Toggle { .. } => "toggle",
                Kind::CheckBox { .. } => "checkbox",
                Kind::Input { .. } => "input",
                Kind::Image(_) => "image",
                Kind::ImageRepeat { .. } => "imagerepeat",
                Kind::Box { .. } => "box",
                Kind::ItemIcon { .. } => "itemicon",
                Kind::EntityIcon { .. } => "entityicon",
                Kind::Switch { .. } => "switch",
                Kind::DropDown { .. } => "dropdown",
                Kind::Overlay { .. } => "overlay",
                Kind::Gradient { .. } => "gradient",
                Kind::ZoomDrag { .. } => "zoomdragview",
            };
            *kinds.entry(name.to_owned()).or_default() += 1;
        }
    }
    eprintln!("{} windows: {kinds:?}", all.len());
    assert!(kinds.len() >= 20);
}

/// The size of a texture from its PNG header, looked up in the resource folders.
fn png_size(dirs: &[String], rl: &str) -> Option<[i32; 2]> {
    let (ns, path) = rl.split_once(':')?;
    for d in dirs {
        let p = Path::new(d).join("assets").join(ns).join(path);
        if let Ok(bytes) = std::fs::read(&p)
            && bytes.len() >= 24
            && &bytes[1..4] == b"PNG"
        {
            let be =
                |i: usize| i32::from_be_bytes([bytes[i], bytes[i + 1], bytes[i + 2], bytes[i + 3]]);
            return Some([be(16), be(20)]);
        }
    }
    None
}

#[test]
fn all_windows_lay_out() {
    let Ok(dirs) = std::env::var("BLOCKUI_RESOURCES") else {
        eprintln!("BLOCKUI_RESOURCES not set, skipping");
        return;
    };
    let dirs: Vec<String> = dirs
        .split(':')
        .filter(|d| !d.is_empty())
        .map(str::to_owned)
        .collect();
    let mut all: BTreeMap<String, PaneParams> = BTreeMap::new();
    for d in &dirs {
        all.extend(load_guis(Path::new(d)).0);
    }
    let found = std::cell::Cell::new(0);
    let size = |rl: &str| {
        let s = png_size(&dirs, rl);
        found.set(found.get() + s.is_some() as usize);
        s
    };
    let res = blockui::Resources {
        guis: &all,
        texture_size: &size,
    };
    let mut panes = 0;
    for key in all.keys() {
        let l = blockui::layout_window(key, &res).unwrap_or_else(|e| panic!("{key}: {e}"));
        panes += l.nodes.len();
        let [w, h] = l.size();
        assert!(w > 0 && h > 0, "{key}: window {w}x{h}");
        for (i, n) in l.nodes.iter().enumerate() {
            assert!(
                n.width >= 0 && n.height >= 0,
                "{key}: pane {} ({i}) {}x{}",
                n.id,
                n.width,
                n.height
            );
        }
    }
    eprintln!(
        "{} windows, {panes} panes laid out, {} image checks",
        all.len(),
        found.get()
    );
    assert!(found.get() > 100, "textures not found");
}
