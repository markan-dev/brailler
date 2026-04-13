use crate::core::BrailleNotation;
use std::marker::PhantomData;

use gloo::storage::{LocalStorage, Storage};
use serde::{Serialize, de::DeserializeOwned};
use web_sys::wasm_bindgen::prelude::*;

pub struct Store;

impl Store {
    pub const TEXTAREA_VALUE: StoreEntry<String> =
        StoreEntry::new("textarea_value");
    pub const NOTATION: StoreEntry<BrailleNotation> =
        StoreEntry::new("notation");
}

pub struct StoreEntry<T> {
    key: &'static str,
    phantom: PhantomData<T>,
}

impl<T> StoreEntry<T>
where
    T: Serialize + DeserializeOwned + Default,
{
    #[must_use]
    pub const fn new(key: &'static str) -> Self {
        Self {
            key,
            phantom: PhantomData,
        }
    }

    #[must_use]
    pub fn get(&self) -> T {
        LocalStorage::get(self.key).unwrap_or_default()
    }

    pub fn set(&self, value: T) {
        LocalStorage::set(self.key, value).unwrap_throw();
    }
}
