//! Small, decode-only JSON codecs. Nested errors carry the resource and field path.
use serde_json::{Map, Value};

type Decoder<T> = dyn Fn(&Value, &str) -> Result<T, String> + Send + Sync;
pub struct Codec<T>(Box<Decoder<T>>);

impl<T: 'static> Codec<T> {
    pub fn decode(&self, value: &Value) -> Result<T, String> { (self.0)(value, "$") }
    pub fn parse(&self, id: &str, bytes: &[u8]) -> Result<T, String> {
        let value = serde_json::from_slice(bytes).map_err(|e| format!("{id}: {e}"))?;
        self.decode(&value).map_err(|e| format!("{id}: {e}"))
    }
    pub fn list_of(self) -> Codec<Vec<T>> {
        Codec(Box::new(move |value, path| {
            let array = value.as_array().ok_or_else(|| format!("{path}: expected array"))?;
            array.iter().enumerate().map(|(i, v)| (self.0)(v, &format!("{path}[{i}]"))).collect()
        }))
    }
}
impl Codec<String> {
    pub fn string() -> Self {
        Self(Box::new(|v, path| v.as_str().map(str::to_owned).ok_or_else(|| format!("{path}: expected string"))))
    }
}
impl Codec<bool> {
    pub fn boolean() -> Self {
        Self(Box::new(|v, path| v.as_bool().ok_or_else(|| format!("{path}: expected boolean"))))
    }
}
impl Codec<i64> {
    pub fn int_range(min: i64, max: i64) -> Self {
        Self(Box::new(move |v, path| {
            let n = v.as_i64().ok_or_else(|| format!("{path}: expected integer"))?;
            if (min..=max).contains(&n) { Ok(n) }
            else { Err(format!("{path}: expected {min}..={max}, got {n}")) }
        }))
    }
}

pub struct RecordCodecBuilder;
impl RecordCodecBuilder {
    pub fn create<T>(build: impl Fn(Record<'_>) -> Result<T, String> + Send + Sync + 'static) -> Codec<T> {
        Codec(Box::new(move |v, path| {
            let fields = v.as_object().ok_or_else(|| format!("{path}: expected object"))?;
            build(Record { fields, path })
        }))
    }
}
pub struct Record<'a> {
    fields: &'a Map<String, Value>,
    path: &'a str,
}
impl Record<'_> {
    pub fn field<T>(&self, key: &str, codec: &Codec<T>) -> Result<T, String> {
        let path = format!("{}.{key}", self.path);
        let value = self.fields.get(key).ok_or_else(|| format!("{path}: missing field"))?;
        (codec.0)(value, &path)
    }
    pub fn optional<T>(&self, key: &str, codec: &Codec<T>, default: T) -> Result<T, String> {
        if self.fields.contains_key(key) { self.field(key, codec) } else { Ok(default) }
    }
}
