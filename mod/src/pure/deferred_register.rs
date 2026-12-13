//! Namespaced, ordered deferred declarations, independent of the game.
type Factory<T> = Box<dyn Fn(&str) -> T + Send + Sync>;

pub struct DeferredRegister<T> {
    namespace: String,
    entries: Vec<(String, Factory<T>)>,
}

impl<T> DeferredRegister<T> {
    pub fn create(namespace: impl Into<String>) -> Self {
        Self { namespace: namespace.into(), entries: Vec::new() }
    }

    pub fn register(&mut self, name: &str, factory: impl Fn(&str) -> T + Send + Sync + 'static) -> Result<(), &'static str> {
        if name.is_empty() || name.contains(':') || self.namespace.is_empty() || self.namespace.contains(':') {
            return Err("expected a namespace and an unqualified nonempty path");
        }
        let id = format!("{}:{name}", self.namespace);
        if self.entries.iter().any(|(existing, _)| existing == &id) {
            return Err("duplicate deferred id");
        }
        self.entries.push((id, Box::new(factory)));
        Ok(())
    }

    /// Construct declarations in registration order for the consumer's SDK event.
    pub fn declarations(&self) -> Vec<T> {
        self.entries.iter().map(|(id, factory)| factory(id)).collect()
    }
}
