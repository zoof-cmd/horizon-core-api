//! Static creative tabs for data/<namespace>/horizon/creative_tab.
#[derive(Default)]
pub struct FabricItemGroup {
    title: String,
    icon: String,
    items: Vec<String>,
}

fn quote(value: &str) -> String {
    use std::fmt::Write;
    let mut out = String::from("\"");
    for c in value.chars() {
        match c {
            '"' | '\\' => { out.push('\\'); out.push(c); }
            '\0'..='\u{1f}' => write!(out, "\\u{:04x}", c as u32).unwrap(),
            _ => out.push(c),
        }
    }
    out.push('"');
    out
}

impl FabricItemGroup {
    pub fn builder() -> Self { Self::default() }
    pub fn icon(mut self, icon: &str) -> Self { self.icon = icon.into(); self }
    pub fn display_name(mut self, title: &str) -> Self { self.title = title.into(); self }
    pub fn entries(mut self, fill: impl FnOnce(&mut Self)) -> Self { fill(&mut self); self }
    pub fn add(&mut self, id: &str) { self.items.push(id.into()); }
    pub fn build(self) -> Result<String, &'static str> {
        if self.title.is_empty() || self.icon.is_empty() || self.items.iter().any(String::is_empty) {
            return Err("missing creative tab title, icon or entry id");
        }
        let items = self.items.iter().map(|s| quote(s)).collect::<Vec<_>>().join(",");
        Ok(format!("{{\"title\":{},\"icon\":{},\"items\":[{items}]}}", quote(&self.title), quote(&self.icon)))
    }
}
