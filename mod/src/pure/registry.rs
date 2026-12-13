//! Ordered declaration batches. Only a successful submission publishes the supplied value.
use super::bus::{BusEvent, EventBus};
use std::collections::HashSet;
use std::marker::PhantomData;
use std::sync::{Arc, OnceLock};

pub struct RegistryKey<T>(&'static str, PhantomData<fn() -> T>);
impl<T> Copy for RegistryKey<T> {}
impl<T> Clone for RegistryKey<T> { fn clone(&self) -> Self { *self } }
impl<T> RegistryKey<T> {
    pub const fn new(name: &'static str) -> Self { Self(name, PhantomData) }
    pub fn name(self) -> &'static str { self.0 }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ResourceKey {
    pub registry: &'static str,
    pub id: String,
}

fn validate(id: &str) -> Result<(&str, &str), &'static str> {
    let (owner, path) = id.split_once(':').ok_or("expected namespace:path")?;
    let valid = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b"_.-".contains(&b);
    if owner.is_empty() || !owner.bytes().all(valid) || path.is_empty()
        || !path.bytes().all(|b| valid(b) || b == b'/') {
        return Err("invalid registry id");
    }
    Ok((owner, path))
}

/// A data-pack/asset reference deliberately has no value accessors.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DataHolder(ResourceKey);
impl DataHolder {
    pub fn new(registry: &'static str, id: &str) -> Result<Self, &'static str> {
        validate(id)?;
        Ok(Self(ResourceKey { registry, id: id.into() }))
    }
    pub fn id(&self) -> &str { &self.0.id }
    pub fn key(&self) -> &ResourceKey { &self.0 }
}

pub struct DeferredHolder<R, T = R> {
    key: Arc<ResourceKey>,
    value: Arc<OnceLock<T>>,
    marker: PhantomData<fn() -> R>,
}
impl<R, T> Clone for DeferredHolder<R, T> {
    fn clone(&self) -> Self {
        Self { key: self.key.clone(), value: self.value.clone(), marker: PhantomData }
    }
}
impl<R, T> DeferredHolder<R, T> {
    pub fn get(&self) -> &T {
        self.value.get().unwrap_or_else(|| panic!("unbound {} entry {}", self.key.registry, self.id()))
    }
    pub fn value(&self) -> &T { self.get() }
    pub fn key(&self) -> &ResourceKey { &self.key }
    pub fn id(&self) -> &str { &self.key.id }
    pub fn get_id(&self) -> &str { self.id() }
    pub fn is_bound(&self) -> bool { self.value.get().is_some() }
    pub fn is_present(&self) -> bool { self.is_bound() }
    pub fn holder(&self) -> &Self { self }
}
pub type RegistryObject<T> = DeferredHolder<T>;
impl<T> DeferredHolder<T> {
    pub fn of(id: &str, batch: &DeferredRegister<T>) -> Option<Self> {
        batch.entries.iter().find(|e| e.holder.id() == id).map(|e| e.holder.clone())
    }
}

struct Entry<T> {
    holder: DeferredHolder<T>,
    factory: Box<dyn Fn(&str) -> T + Send + Sync>,
}
pub struct DeferredRegister<T> {
    registry: RegistryKey<T>,
    namespace: String,
    entries: Vec<Entry<T>>,
    ids: HashSet<String>,
}
impl<T> DeferredRegister<T> {
    pub fn create(registry: RegistryKey<T>, namespace: impl Into<String>) -> Self {
        Self { registry, namespace: namespace.into(), entries: Vec::new(), ids: HashSet::new() }
    }
    pub fn register(&mut self, name: &str, factory: impl Fn(&str) -> T + Send + Sync + 'static)
        -> Result<DeferredHolder<T>, &'static str> {
        let id = format!("{}:{name}", self.namespace);
        validate(&id)?;
        if !self.ids.insert(id.clone()) { return Err("duplicate deferred id"); }
        let holder = DeferredHolder {
            key: Arc::new(ResourceKey { registry: self.registry.name(), id }),
            value: Arc::new(OnceLock::new()), marker: PhantomData,
        };
        self.entries.push(Entry { holder: holder.clone(), factory: Box::new(factory) });
        Ok(holder)
    }
    /// Compatibility preview: does not publish a registration.
    pub fn declarations(&self) -> Vec<T> {
        self.entries.iter().map(|e| (e.factory)(e.holder.id())).collect()
    }
    pub fn registry(&self) -> RegistryKey<T> { self.registry }
    pub fn apply(&self, mut submit: impl FnMut(&str, &T) -> Result<(), String>) -> Result<(), String> {
        for entry in &self.entries {
            let id = entry.holder.id();
            if let Some(value) = entry.holder.value.get() {
                submit(id, value)?;
            } else {
                let value = (entry.factory)(id);
                submit(id, &value)?;
                entry.holder.value.set(value).map_err(|_| format!("concurrent registration of {id}"))?;
            }
        }
        Ok(())
    }
    /// Subscribe before the consumer posts the matching SDK phase. Consumes the batch.
    pub fn register_on(self, bus: &EventBus) where T: Send + Sync + 'static {
        bus.add_listener::<RegisterEvent<T>>(move |event| {
            if event.namespace == self.namespace && event.registry.name() == self.registry.name()
                && event.error.is_none() {
                event.error = self.apply(|id, value| event.helper.submit(id, value)).err();
            }
        });
    }
}

/// Fabric registration targets an owner-scoped batch until Horizon asks for its declarations.
pub struct Registry;
impl Registry {
    pub fn register_reference<T: Clone + Send + Sync + 'static>(
        batch: &mut DeferredRegister<T>, id: &str, value: T,
    ) -> Result<DeferredHolder<T>, &'static str> {
        let (owner, path) = validate(id)?;
        if owner != batch.namespace { return Err("wrong registry owner"); }
        batch.register(path, move |_| value.clone())
    }
    pub fn register<T: Clone + Send + Sync + 'static>(
        batch: &mut DeferredRegister<T>, id: &str, value: T,
    ) -> Result<T, &'static str> {
        Self::register_reference(batch, id, value.clone())?;
        Ok(value)
    }
}

type Submit<'a, T> = dyn FnMut(&str, &T) -> Result<(), String> + 'a;
pub struct RegisterHelper<'a, T> {
    namespace: &'a str,
    seen: HashSet<String>,
    sink: &'a mut Submit<'a, T>,
}
impl<T> RegisterHelper<'_, T> {
    fn submit(&mut self, id: &str, value: &T) -> Result<(), String> {
        if validate(id)?.0 != self.namespace { return Err(format!("wrong owner for {id}")); }
        if !self.seen.insert(id.into()) { return Err(format!("duplicate registry id {id}")); }
        (self.sink)(id, value)
    }
    pub fn register(&mut self, id: &str, value: T) -> Result<(), String> { self.submit(id, &value) }
}

pub struct RegisterEvent<T>(PhantomData<T>);
impl<T: 'static> BusEvent for RegisterEvent<T> { type Args<'a> = RegisterArgs<'a, T>; }
pub struct RegisterArgs<'a, T> {
    pub registry: RegistryKey<T>,
    pub namespace: &'a str,
    helper: RegisterHelper<'a, T>,
    error: Option<String>,
}
impl<T> RegisterArgs<'_, T> {
    pub fn register(&mut self, key: RegistryKey<T>, f: impl FnOnce(&mut RegisterHelper<'_, T>) -> Result<(), String>) {
        if self.error.is_none() && self.registry.name() == key.name() {
            self.error = f(&mut self.helper).err();
        }
    }
}
impl<T: 'static> RegisterEvent<T> {
    pub fn dispatch(bus: &EventBus, registry: RegistryKey<T>, namespace: &str,
        mut sink: impl FnMut(&str, &T) -> Result<(), String>) -> Result<(), String> {
        let helper = RegisterHelper { namespace, seen: HashSet::new(), sink: &mut sink };
        let mut event = RegisterArgs { registry, namespace, helper, error: None };
        bus.post::<Self>(&mut event);
        event.error.map_or(Ok(()), Err)
    }
}
