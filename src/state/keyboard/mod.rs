use std::iter;
use std::rc::Rc;

use implicit_clone::ImplicitClone;
use implicit_clone::unsync::{IMap, IString};
use yew::prelude::*;

use crate::core::UpdateMap;

#[derive(Clone, Copy, Default, PartialEq, Eq, ImplicitClone, Debug)]
pub enum KeyState {
    #[default]
    Reset,
    Pressed,
    Released,
}

pub enum KeyboardAction {
    KeyDown(IString),
    KeyUp(IString),
    Reset,
}

#[derive(Clone, PartialEq, Eq)]
pub struct BrailleKeyboardState {
    pub keys: IMap<IString, KeyState>,
}

impl BrailleKeyboardState {
    #[must_use]
    fn updated(&self, key: &IString, value: KeyState) -> Self {
        Self {
            keys: self.keys.updated(key, value),
        }
    }
}

impl Reducible for BrailleKeyboardState {
    type Action = KeyboardAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        match action {
            KeyboardAction::KeyDown(key) => {
                let key = key.to_lowercase().into();
                if self.keys.contains_key(&key) {
                    return Rc::new(self.updated(&key, KeyState::Pressed));
                }
            }
            KeyboardAction::KeyUp(key) => {
                let key = key.to_lowercase().into();
                if self.keys.contains_key(&key) {
                    return Rc::new(self.updated(&key, KeyState::Released));
                }
            }
            KeyboardAction::Reset => {
                let keys = self
                    .keys
                    .keys()
                    .cloned()
                    .zip(iter::repeat_with(KeyState::default))
                    .collect();
                return Rc::new(Self { keys });
            }
        }
        self
    }
}
