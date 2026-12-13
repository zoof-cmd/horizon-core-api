//! A schema owns one snapshot. Handles returned by `define` follow reloads.
use std::sync::{Arc, RwLock};
use toml_edit::{Array, DocumentMut, Item, Table};
pub use toml_edit::{TomlError, Value};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConfigType { COMMON, CLIENT, SERVER, STARTUP }

impl ConfigType {
    pub fn file(self, mod_id: &str) -> String {
        let suffix = match self {
            Self::COMMON => "common",
            Self::CLIENT => "client",
            Self::SERVER => "server",
            Self::STARTUP => "startup",
        };
        format!("{mod_id}-{suffix}.toml")
    }
}

pub trait ConfigData: Sized + Send + Sync + 'static {
    fn read(value: &Value) -> Option<Self>;
    fn encode(self) -> Value;
}

impl ConfigData for bool {
    fn read(v: &Value) -> Option<Self> { v.as_bool() }
    fn encode(self) -> Value { self.into() }
}
impl ConfigData for String {
    fn read(v: &Value) -> Option<Self> { v.as_str().map(str::to_owned) }
    fn encode(self) -> Value { self.into() }
}
impl ConfigData for i32 {
    fn read(v: &Value) -> Option<Self> { v.as_integer()?.try_into().ok() }
    fn encode(self) -> Value { i64::from(self).into() }
}
impl ConfigData for i64 {
    fn read(v: &Value) -> Option<Self> { v.as_integer() }
    fn encode(self) -> Value { self.into() }
}
impl ConfigData for f64 {
    fn read(v: &Value) -> Option<Self> {
        v.as_float().or_else(|| v.as_integer().map(|i| i as f64)).filter(|n| n.is_finite())
    }
    fn encode(self) -> Value { self.into() }
}
impl<T: ConfigData> ConfigData for Vec<T> {
    fn read(v: &Value) -> Option<Self> { v.as_array()?.iter().map(T::read).collect() }
    fn encode(self) -> Value { Value::Array(self.into_iter().map(T::encode).collect::<Array>()) }
}

#[derive(Default)]
struct Values {
    local: Vec<Value>,
    remote: Option<Vec<Value>>,
}
type Snapshot = Arc<RwLock<Values>>;
type Check = Arc<dyn Fn(&Value) -> bool + Send + Sync>;

#[derive(Clone)]
pub struct ConfigValue<T> {
    values: Snapshot,
    index: usize,
    check: Check,
    decode: fn(&Value) -> Option<T>,
}

impl<T: ConfigData> ConfigValue<T> {
    pub fn get(&self) -> T {
        let values = self.values.read().expect("config lock");
        (self.decode)(&values.remote.as_ref().unwrap_or(&values.local)[self.index]).expect("validated config")
    }
    /// Reject invalid edits without changing the live value.
    pub fn set(&self, value: T) -> bool {
        let value = value.encode();
        if !(self.check)(&value) { return false; }
        let mut values = self.values.write().expect("config lock");
        if values.remote.is_some() { return false; }
        values.local[self.index] = value;
        true
    }
}

#[derive(Default)]
pub struct Metadata {
    pub comment: String,
    pub translation: Option<String>,
}

struct Entry {
    path: Vec<String>,
    meta: Metadata,
    // Sections have no value slot.
    slot: Option<(usize, Check)>,
}

#[derive(Default)]
pub struct Builder {
    path: Vec<String>,
    pending: Metadata,
    entries: Vec<Entry>,
    values: Snapshot,
}

impl Builder {
    pub fn new() -> Self { Self::default() }
    pub fn comment(&mut self, text: &str) -> &mut Self {
        if !self.pending.comment.is_empty() { self.pending.comment.push('\n'); }
        self.pending.comment.push_str(text);
        self
    }
    pub fn translation(&mut self, key: &str) -> &mut Self {
        self.pending.translation = Some(key.into());
        self
    }
    fn insert(&mut self, name: &str, slot: Option<(usize, Check)>) {
        assert!(!name.is_empty(), "empty config name");
        let mut path = self.path.clone();
        path.push(name.into());
        assert!(!self.entries.iter().any(|e| e.path == path), "duplicate config path {path:?}");
        self.entries.push(Entry { path, meta: std::mem::take(&mut self.pending), slot });
    }
    pub fn push(&mut self, section: &str) -> &mut Self {
        self.insert(section, None);
        self.path.push(section.into());
        self
    }
    pub fn pop(&mut self) -> &mut Self {
        self.path.pop().expect("pop outside config section");
        self
    }
    fn checked<T: ConfigData>(&mut self, name: &str, default: T, valid: impl Fn(&T) -> bool + Send + Sync + 'static) -> ConfigValue<T> {
        let check: Check = Arc::new(move |v| T::read(v).is_some_and(|t| valid(&t)));
        let value = default.encode();
        assert!(check(&value), "invalid config default for {name}");
        let index = self.values.read().expect("config lock").local.len();
        self.insert(name, Some((index, check.clone())));
        self.values.write().expect("config lock").local.push(value);
        ConfigValue { values: self.values.clone(), index, check, decode: T::read }
    }
    pub fn define<T: ConfigData>(&mut self, name: &str, default: T) -> ConfigValue<T> {
        self.checked(name, default, |_| true)
    }
    pub fn define_in_range<T: ConfigData + PartialOrd>(&mut self, name: &str, default: T, min: T, max: T) -> ConfigValue<T> {
        self.checked(name, default, move |v| &min <= v && v <= &max)
    }
    pub fn define_enum(&mut self, name: &str, default: &str, variants: &[&str]) -> ConfigValue<String> {
        let choices: Vec<String> = variants.iter().map(|s| s.to_string()).collect();
        self.checked(name, default.to_owned(), move |s| choices.contains(s))
    }
    pub fn define_list<T: ConfigData>(&mut self, name: &str, default: Vec<T>, valid: impl Fn(&T) -> bool + Send + Sync + 'static) -> ConfigValue<Vec<T>> {
        self.checked(name, default, move |items| items.iter().all(&valid))
    }
    pub fn build(self) -> ModConfigSpec {
        let defaults = self.values.read().expect("config lock").local.clone();
        ModConfigSpec { entries: self.entries, defaults, values: self.values }
    }
}

pub struct ModConfigSpec {
    entries: Vec<Entry>,
    defaults: Vec<Value>,
    values: Snapshot,
}
pub type ForgeConfigSpec = ModConfigSpec;

impl ModConfigSpec {
    pub fn builder() -> Builder { Builder::new() }
    pub fn metadata(&self, path: &[&str]) -> Option<&Metadata> {
        self.entries.iter().find(|e| e.path == path).map(|e| &e.meta)
    }
    pub fn reset(&self) {
        self.values.write().expect("config lock").local.clone_from(&self.defaults);
    }
    /// Replace missing or invalid values with defaults, returning the affected paths.
    /// Syntax errors leave the previous snapshot intact. Unknown keys are not exported.
    pub fn correct(&self, text: &str) -> Result<Vec<Vec<String>>, TomlError> {
        self.load(text, false)
    }
    /// A read-only session overlay. File serialization always uses local values.
    pub fn apply_remote(&self, text: &str) -> Result<Vec<Vec<String>>, TomlError> {
        self.load(text, true)
    }
    pub fn is_remote(&self) -> bool {
        self.values.read().expect("config lock").remote.is_some()
    }
    pub fn disconnect(&self) -> bool {
        self.values.write().expect("config lock").remote.take().is_some()
    }
    fn load(&self, text: &str, remote: bool) -> Result<Vec<Vec<String>>, TomlError> {
        let doc = text.parse::<DocumentMut>()?;
        let mut next = self.defaults.clone();
        let mut fixed = Vec::new();
        for entry in &self.entries {
            let Some((index, check)) = &entry.slot else { continue };
            let item = entry.path.iter().try_fold(doc.as_item(), |i, k| i.get(k.as_str()));
            if let Some(value) = item.and_then(Item::as_value).filter(|v| check(v)) {
                let mut value = value.clone();
                value.decor_mut().clear();
                next[*index] = value;
            } else {
                fixed.push(entry.path.clone());
            }
        }
        let mut values = self.values.write().expect("config lock");
        if remote { values.remote = Some(next); } else { values.local = next; }
        Ok(fixed)
    }
    pub fn defaults_toml(&self) -> String { self.render(&self.defaults) }
    pub fn to_toml(&self) -> String { self.render(&self.values.read().expect("config lock").local) }
    fn render(&self, values: &[Value]) -> String {
        let mut doc = DocumentMut::new();
        for entry in &self.entries {
            let (name, path) = entry.path.split_last().expect("nonempty schema path");
            let mut parent = doc.as_table_mut();
            for section in path {
                parent = parent[section.as_str()].as_table_mut().expect("schema section");
            }
            let prefix: String = entry.meta.comment.lines().map(|s| format!("# {s}\n")).collect();
            if let Some((index, _)) = entry.slot {
                parent.insert(name, Item::Value(values[index].clone()));
                parent.key_mut(name).expect("inserted key").leaf_decor_mut().set_prefix(prefix);
            } else {
                let mut table = Table::new();
                table.decor_mut().set_prefix(prefix);
                parent.insert(name, Item::Table(table));
            }
        }
        doc.to_string()
    }
}
