use std::hash::Hash;
use std::iter;

use implicit_clone::{ImplicitClone, unsync::IMap};

pub trait UpdateMap<K, V> {
    #[must_use]
    fn updated(&self, key: &K, value: V) -> Self;
}

impl<K, V> UpdateMap<K, V> for IMap<K, V>
where
    K: Eq + Hash + ImplicitClone + 'static,
    V: PartialEq + ImplicitClone + 'static,
{
    fn updated(&self, key: &K, value: V) -> Self {
        let Some(index) = self.get_index_of(key) else {
            return self.clone();
        };

        let entry = iter::once((key, &value));
        let head = self.iter().take(index);
        let tail = self.iter().skip(index + 1);
        head.chain(entry)
            .chain(tail)
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect()
    }
}
