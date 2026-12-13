//! Struct and static-field front ends to the same validated schema.
pub use super::config::{Builder, ConfigValue, ModConfigSpec};
use serde_json::Value as JsonValue;
use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex};
use toml_edit::{Array, DocumentMut, Item, Table, Value};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Serializer { Toml, Json }
pub use Serializer::{Json, Toml};

pub trait ConfigData: Sized + Send + Sync + 'static {
    const MOD_ID: &'static str;
    fn define(builder: &mut Builder) -> Self;
}

pub struct ConfigHolder<T> {
    data: T,
    pub file: Arc<ConfigFile>,
}

impl<T> ConfigHolder<T> {
    pub fn get_config(&self) -> &T { &self.data }
}

pub struct ConfigFile {
    pub mod_id: &'static str,
    pub serializer: Serializer,
    pub spec: ModConfigSpec,
}

impl ConfigFile {
    pub fn name(&self) -> String {
        let ext = match self.serializer { Toml => "toml", Json => "json" };
        format!("{}.{ext}", self.mod_id)
    }
    pub fn load(&self, text: &str) -> Result<Vec<Vec<String>>, String> {
        let mut doc = DocumentMut::new();
        let converted;
        let toml = match self.serializer {
            Toml => text,
            Json => {
                let root: JsonValue = serde_json::from_str(text).map_err(|e| e.to_string())?;
                let object = root.as_object().ok_or("config must be an object")?;
                read_object(object, doc.as_table_mut());
                converted = doc.to_string();
                &converted
            }
        };
        self.spec.correct(toml).map_err(|e| e.to_string())
    }
    pub fn serialize(&self, defaults: bool) -> String {
        let text = if defaults { self.spec.defaults_toml() } else { self.spec.to_toml() };
        match self.serializer {
            Toml => text,
            Json => {
                let doc = text.parse::<DocumentMut>().expect("schema TOML");
                write_table(doc.as_table()).to_string()
            }
        }
    }
}

fn read_object(object: &serde_json::Map<String, JsonValue>, table: &mut Table) {
    for (key, value) in object {
        if let Some(children) = value.as_object() {
            let mut child = Table::new();
            read_object(children, &mut child);
            table.insert(key, Item::Table(child));
        } else if let Some(v) = read_value(value) {
            table.insert(key, Item::Value(v));
        }
    }
}

fn read_value(value: &JsonValue) -> Option<Value> {
    match value {
        JsonValue::Bool(v) => Some((*v).into()),
        JsonValue::String(v) => Some(v.as_str().into()),
        JsonValue::Number(v) if v.is_f64() => Some(v.as_f64()?.into()),
        JsonValue::Number(v) => Some(v.as_i64()?.into()),
        JsonValue::Array(v) => Some(Value::Array(v.iter().map(read_value).collect::<Option<Array>>()?)),
        _ => None,
    }
}

fn write_table(table: &Table) -> JsonValue {
    JsonValue::Object(table.iter().map(|(name, item)| {
        let value = match item {
            Item::Table(t) => write_table(t),
            Item::Value(v) => write_value(v),
            _ => unreachable!("schema entry"),
        };
        (name.to_owned(), value)
    }).collect())
}

fn write_value(value: &Value) -> JsonValue {
    match value {
        Value::Boolean(v) => (*v.value()).into(),
        Value::String(v) => v.value().as_str().into(),
        Value::Integer(v) => (*v.value()).into(),
        Value::Float(v) => (*v.value()).into(),
        Value::Array(v) => JsonValue::Array(v.iter().map(write_value).collect()),
        _ => unreachable!("primitive config field"),
    }
}

type Holders = HashMap<TypeId, Arc<dyn Any + Send + Sync>>;
static HOLDERS: LazyLock<Mutex<Holders>> = LazyLock::new(Mutex::default);
pub struct AutoConfig;

impl AutoConfig {
    /// Repeated declarations from register_configs return the same live handles.
    pub fn register<T: ConfigData>(serializer: Serializer) -> Arc<ConfigHolder<T>> {
        if let Some(existing) = Self::lookup::<T>() {
            assert_eq!(existing.file.serializer, serializer, "serializer changed");
            return existing;
        }
        let mut builder = Builder::new();
        let data = T::define(&mut builder);
        let file = Arc::new(ConfigFile { mod_id: T::MOD_ID, serializer, spec: builder.build() });
        let holder = Arc::new(ConfigHolder { data, file });
        let stored = HOLDERS.lock().expect("config registry")
            .entry(TypeId::of::<T>()).or_insert(holder).clone();
        stored.downcast().expect("holder type")
    }
    fn lookup<T: ConfigData>() -> Option<Arc<ConfigHolder<T>>> {
        HOLDERS.lock().expect("config registry").get(&TypeId::of::<T>())?.clone().downcast().ok()
    }
    pub fn get_config_holder<T: ConfigData>() -> Arc<ConfigHolder<T>> {
        Self::lookup().expect("register this config first")
    }
}

pub struct MidnightConfig;
impl MidnightConfig {
    /// Keep the result in a LazyLock. The initializer can populate static OnceLock fields.
    pub fn init(mod_id: &'static str, define: impl FnOnce(&mut Builder)) -> Arc<ConfigFile> {
        let mut builder = Builder::new();
        define(&mut builder);
        Arc::new(ConfigFile { mod_id, serializer: Json, spec: builder.build() })
    }
}
