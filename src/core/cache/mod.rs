use std::marker::PhantomData;

use gloo::storage::{LocalStorage, Storage};
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::core::{BrailleNotation, Theme};

pub struct Cache {
    pub input: CacheEntry<LocalStorage, String>,
    pub notation: CacheEntry<LocalStorage, BrailleNotation>,
    pub theme: CacheEntry<LocalStorage, Theme>,
}

pub struct CacheEntry<S, T> {
    key: &'static str,
    phantom: PhantomData<T>,
    phantom2: PhantomData<S>,
}

impl<S, T> CacheEntry<S, T>
where
    S: Storage,
    T: Serialize + DeserializeOwned + Default,
{
    pub const fn new(key: &'static str) -> Self {
        Self {
            key,
            phantom: PhantomData,
            phantom2: PhantomData,
        }
    }

    pub fn set(&self, value: T) {
        _ = S::set(self.key, value);
    }

    pub fn get(&self) -> T {
        S::get(self.key).unwrap_or_default()
    }
}
