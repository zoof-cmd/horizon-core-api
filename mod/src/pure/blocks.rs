//! Property domains for native block declarations.
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Property {
    pub name: &'static str,
    domain: Domain,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Domain { Bool, Range(u16, u16), Facing(bool) }

pub struct BooleanProperty;
impl BooleanProperty {
    pub const fn create(name: &'static str) -> Property { Property { name, domain: Domain::Bool } }
}
pub struct IntegerProperty;
impl IntegerProperty {
    pub fn create(name: &'static str, min: u16, max: u16) -> Result<Property, PropertyError> {
        if min >= max { return Err(PropertyError::Range); }
        Ok(Property { name, domain: Domain::Range(min, max) })
    }
}
pub struct DirectionProperty;
impl DirectionProperty {
    pub const fn create(name: &'static str) -> Property { Property { name, domain: Domain::Facing(false) } }
    pub const fn horizontal(name: &'static str) -> Property { Property { name, domain: Domain::Facing(true) } }
}
pub struct BlockStateProperties;
impl BlockStateProperties {
    pub const LIT: Property = BooleanProperty::create("lit");
    pub const POWERED: Property = BooleanProperty::create("powered");
    pub const FACING: Property = DirectionProperty::create("facing");
    pub const HORIZONTAL_FACING: Property = DirectionProperty::horizontal("facing");
}
impl Property {
    pub fn values(self) -> Vec<String> {
        match self.domain {
            Domain::Bool => vec!["false".into(), "true".into()],
            Domain::Range(a, b) => (a..=b).map(|v| v.to_string()).collect(),
            Domain::Facing(horizontal) => {
                let directions = ["down", "up", "north", "south", "west", "east"];
                directions[if horizontal { 2 } else { 0 }..].iter().map(|s| s.to_string()).collect()
            }
        }
    }
    pub fn is_boolean(self) -> bool { self.domain == Domain::Bool }
    pub fn accepts(self, value: &str) -> bool {
        match self.domain {
            Domain::Range(a, b) => value.parse::<u16>().is_ok_and(|v| (a..=b).contains(&v) && v.to_string() == value),
            Domain::Bool => matches!(value, "true" | "false"),
            Domain::Facing(horizontal) => matches!(value, "north" | "south" | "west" | "east")
                || (!horizontal && matches!(value, "up" | "down")),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum PropertyError { Name, Duplicate, Range, Value, Unknown }
#[derive(Default, Debug)]
pub struct StateDefinition {
    entries: BTreeMap<&'static str, (Property, String)>,
}
impl StateDefinition {
    pub fn add(&mut self, property: Property, default: impl ToString) -> Result<(), PropertyError> {
        let name = property.name;
        if name.is_empty() || !name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_') {
            return Err(PropertyError::Name);
        }
        if self.entries.contains_key(name) { return Err(PropertyError::Duplicate); }
        let value = default.to_string();
        if !property.accepts(&value) { return Err(PropertyError::Value); }
        self.entries.insert(name, (property, value));
        Ok(())
    }
    pub fn entries(&self) -> impl Iterator<Item = &(Property, String)> { self.entries.values() }
    pub fn default_block_state(&self) -> State<'_> { State { definition: self, overrides: BTreeMap::new() } }
}
#[derive(Clone, Debug)]
pub struct State<'a> {
    definition: &'a StateDefinition,
    overrides: BTreeMap<&'static str, String>,
}
impl State<'_> {
    pub fn get_value(&self, property: Property) -> Option<&str> {
        let (registered, default) = self.definition.entries.get(property.name)?;
        (*registered == property).then(|| self.overrides.get(property.name).unwrap_or(default).as_str())
    }
    pub fn set_value(mut self, property: Property, value: impl ToString) -> Result<Self, PropertyError> {
        if self.get_value(property).is_none() { return Err(PropertyError::Unknown); }
        let value = value.to_string();
        if !property.accepts(&value) { return Err(PropertyError::Value); }
        self.overrides.insert(property.name, value);
        Ok(self)
    }
}
