//! Button actions for a single widget group.
use std::collections::BTreeMap;

pub struct ButtonActions<K: Ord>(BTreeMap<K, Box<dyn FnMut() + Send>>);

impl<K: Ord> Default for ButtonActions<K> {
    fn default() -> Self { Self(BTreeMap::new()) }
}

impl<K: Ord> ButtonActions<K> {
    pub fn insert(&mut self, id: K, action: impl FnMut() + Send + 'static) {
        self.0.insert(id, Box::new(action));
    }
    /// Returns whether this group owns an action for the pressed button.
    pub fn press(&mut self, id: &K) -> bool {
        match self.0.get_mut(id) {
            Some(action) => { action(); true }
            None => false,
        }
    }
}
