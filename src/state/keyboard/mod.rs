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
pub struct KeyboardState {
    pub keys: IMap<IString, KeyState>,
}

impl KeyboardState {
    pub fn updated(&self, key: &IString, state: KeyState) -> Self {
        Self {
            keys: self.keys.updated(key, state),
        }
    }

    pub fn new(keys: impl Iterator<Item = IString>) -> Self {
        let keys = keys.zip(iter::repeat_with(KeyState::default)).collect();

        Self { keys }
    }
}

impl Reducible for KeyboardState {
    type Action = KeyboardAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let new = match action {
            KeyboardAction::KeyDown(key) => {
                let key = key.to_lowercase().into();
                self.updated(&key, KeyState::Pressed)
            }
            KeyboardAction::KeyUp(key) => {
                let key = key.to_lowercase().into();
                self.updated(&key, KeyState::Released)
            }
            KeyboardAction::Reset => Self::new(self.keys.keys().cloned()),
        };
        Rc::new(new)
    }
}
