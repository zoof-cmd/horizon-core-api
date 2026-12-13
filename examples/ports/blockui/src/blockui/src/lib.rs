//! BlockUI (ldtteam's window library) without a game: XML window files, the attribute parsers and
//! the typed pane tree. Drawing belongs to the platform.

pub mod elements;
pub mod layout;
pub mod parsers;

use std::collections::BTreeMap;
use std::path::Path;

pub use elements::{Element, Kind, build_window};
pub use layout::{Layout, Resources, layout_window};
pub use parsers::{Alignment, Scaled};

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum Error {
    #[error("bad number: {0}")]
    Number(String),
    #[error("bad resource location: {0}")]
    Resource(String),
    #[error("bad value: {0}")]
    Value(String),
    #[error("xml: {0}")]
    Xml(String),
    #[error("{0}: missing a size or position part (null in Java)")]
    Null(String),
}

/// One XML element (`PaneParams`): its tag, attributes in file order, child elements and text.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PaneParams {
    /// `getType`: the tag as written (Java's DOM isn't namespace aware: `xsi:…` stays as is).
    pub tag: String,
    pub attrs: Vec<(String, String)>,
    pub children: Vec<PaneParams>,
    /// `getText`: all text inside, trimmed.
    pub text: String,
}

impl PaneParams {
    pub fn parse(xml: &str) -> Result<Self, Error> {
        let opts = roxmltree::ParsingOptions {
            allow_dtd: true,
            ..Default::default()
        };
        let doc = roxmltree::Document::parse_with_options(xml, opts)
            .map_err(|e| Error::Xml(e.to_string()))?;
        Ok(Self::from_node(doc.root_element()))
    }

    fn qualified(node: roxmltree::Node, name: roxmltree::ExpandedName) -> String {
        match name.namespace().and_then(|ns| node.lookup_prefix(ns)) {
            Some(p) if !p.is_empty() => format!("{p}:{}", name.name()),
            _ => name.name().to_owned(),
        }
    }

    fn from_node(n: roxmltree::Node) -> Self {
        let mut attrs: Vec<(String, String)> = n
            .attributes()
            .map(|a| {
                let name = match a.namespace().and_then(|ns| n.lookup_prefix(ns)) {
                    Some(p) if !p.is_empty() => format!("{p}:{}", a.name()),
                    _ => a.name().to_owned(),
                };
                (name, a.value().to_owned())
            })
            .collect();
        for ns in n.namespaces() {
            if n.parent_element()
                .is_none_or(|p| p.lookup_namespace_uri(ns.name()) != Some(ns.uri()))
            {
                let name = match ns.name() {
                    Some(p) => format!("xmlns:{p}"),
                    None => "xmlns".to_owned(),
                };
                attrs.push((name, ns.uri().to_owned()));
            }
        }
        let text: String = n
            .descendants()
            .filter(|d| d.is_text())
            .filter_map(|d| d.text())
            .collect();
        Self {
            tag: Self::qualified(n, n.tag_name()),
            attrs,
            children: n
                .children()
                .filter(|c| c.is_element())
                .map(Self::from_node)
                .collect(),
            text: text.trim().to_owned(),
        }
    }

    pub fn get(&self, name: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
    }

    pub fn has(&self, name: &str) -> bool {
        self.get(name).is_some()
    }

    /// `hasAnyAttribute`: the first of `names` present, else `def`.
    pub fn any_of<'a>(&self, def: &'a str, names: &[&'a str]) -> &'a str {
        names.iter().find(|n| self.has(n)).copied().unwrap_or(def)
    }
}

/// `Loader.prepare`: every `assets/<namespace>/gui/**.xml` under `resources`, keyed by
/// `namespace:gui/<path>.xml`. Files that aren't valid XML are reported and skipped, as Java
/// logs them.
pub fn load_guis(resources: &Path) -> (BTreeMap<String, PaneParams>, Vec<(String, Error)>) {
    let mut found = BTreeMap::new();
    let mut failed = Vec::new();
    let assets = resources.join("assets");
    let Ok(namespaces) = std::fs::read_dir(&assets) else {
        return (found, failed);
    };
    for ns in namespaces.flatten() {
        let gui = ns.path().join("gui");
        let ns = ns.file_name().to_string_lossy().into_owned();
        for e in walkdir::WalkDir::new(&gui)
            .sort_by_file_name()
            .into_iter()
            .flatten()
        {
            let p = e.path();
            if !e.file_type().is_file() || p.extension().is_none_or(|x| x != "xml") {
                continue;
            }
            let rel = p.strip_prefix(ns_root(&gui)).unwrap_or(p);
            let key = format!("{ns}:{}", rel.to_string_lossy().replace('\\', "/"));
            let parsed = std::fs::read_to_string(p)
                .map_err(|e| Error::Xml(e.to_string()))
                .and_then(|s| PaneParams::parse(&s));
            match parsed {
                Ok(pp) => {
                    found.insert(key, pp);
                }
                Err(e) => failed.push((key, e)),
            }
        }
    }
    (found, failed)
}

fn ns_root(gui: &Path) -> &Path {
    gui.parent().unwrap_or(gui)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_elements_attributes_and_text() {
        let p = PaneParams::parse(
            r#"<?xml version="1.0" encoding="UTF-8"?>
            <window xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance" xsi:noNamespaceSchemaLocation="../../blockui.xsd" size="190 244">
              <!-- a comment -->
              <text id="a" label="x &amp; y"> hi </text>
              <view><button/></view>
            </window>"#,
        )
        .unwrap();
        assert_eq!(p.tag, "window");
        assert_eq!(p.get("size"), Some("190 244"));
        assert_eq!(
            p.get("xsi:noNamespaceSchemaLocation"),
            Some("../../blockui.xsd")
        );
        assert!(p.has("xmlns:xsi"));
        assert_eq!(p.children.len(), 2);
        assert_eq!(p.children[0].get("label"), Some("x & y"));
        assert_eq!(p.children[0].text, "hi");
        assert_eq!(p.children[1].children[0].tag, "button");
        assert_eq!(p.children[0].any_of("label", &["label", "text"]), "label");
        assert_eq!(p.children[1].any_of("label", &["label", "text"]), "label");
        assert!(PaneParams::parse("<a>").is_err());
    }
}
