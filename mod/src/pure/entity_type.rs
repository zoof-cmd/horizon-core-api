//! General entity declaration options; the SDK owns admission and persistence.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EntityTypeBuilder {
    pub width: f64,
    pub height: f64,
    pub summonable: bool,
}

impl Default for EntityTypeBuilder {
    fn default() -> Self { Self { width: 0.6, height: 1.8, summonable: true } }
}
impl EntityTypeBuilder {
    /// Describe a content-defined living type. Write `content_json()` to
    /// `data/<namespace>/horizon/entity_type/<path>.json` before packaging.
    pub fn template(id: &str, template: &str) -> LivingEntityTypeBuilder {
        LivingEntityTypeBuilder { id: id.into(), template: template.into(), attributes: Vec::new(), shadow_radius: None }
    }
    pub fn sized(mut self, width: f64, height: f64) -> Self {
        self.width = width;
        self.height = height;
        self
    }
    pub fn summonable(mut self, value: bool) -> Self {
        self.summonable = value;
        self
    }
}

/// Living content inherits the template's category, dimensions, behaviour and
/// persistence; these cannot be overridden by this SDK's content declaration.
#[derive(Clone, Debug, PartialEq)]
pub struct LivingEntityTypeBuilder {
    pub id: String,
    pub template: String,
    pub attributes: Vec<(String, f64)>,
    pub shadow_radius: Option<f64>,
}

impl LivingEntityTypeBuilder {
    pub fn attribute(mut self, id: &str, value: f64) -> Self {
        self.attributes.push((id.into(), value));
        self
    }
    pub fn shadow_radius(mut self, value: f64) -> Self {
        self.shadow_radius = Some(value);
        self
    }
    /// JSON is a build-time asset, not a runtime entity registration.
    pub fn content_json(&self) -> Result<serde_json::Value, &'static str> {
        if self.id.split_once(':').is_none() || !matches!(self.template.as_str(),
            "minecraft:zombie" | "minecraft:villager" | "minecraft:wandering_trader" |
            "minecraft:wolf" | "minecraft:cat" | "minecraft:parrot") {
            return Err("expected namespaced id and supported living template");
        }
        let mut attributes = serde_json::Map::new();
        for (id, value) in &self.attributes {
            if !value.is_finite() || attributes.contains_key(id) {
                return Err("invalid or duplicate attribute");
            }
            attributes.insert(id.clone(), serde_json::json!(value));
        }
        let mut result = serde_json::Map::new();
        result.insert("template".into(), self.template.clone().into());
        if !attributes.is_empty() { result.insert("attributes".into(), attributes.into()); }
        if let Some(radius) = self.shadow_radius {
            if !radius.is_finite() || radius < 0.0 { return Err("invalid shadow radius"); }
            result.insert("shadow_radius".into(), serde_json::json!(radius));
        }
        Ok(result.into())
    }
}
