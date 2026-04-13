use std::hash::Hash;
use std::iter;

use implicit_clone::{ImplicitClone, unsync::IMap};
use itertools::Itertools;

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
        let items = self.iter().map(|(name, key)| (name.clone(), key.clone()));
        let entry = iter::once((key.clone(), value));
        self.get_index_of(key).map_or_else(
            || self.clone(),
            |index| {
                let (items, items2) = items.tee();
                let head = items.take(index);
                let tail = items2.skip(index + 1);
                head.chain(entry).chain(tail).collect()
            },
        )
    }
}
