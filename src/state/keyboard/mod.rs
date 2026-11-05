use std::rc::Rc;

use implicit_clone::ImplicitClone;
use implicit_clone::unsync::{IArray, IMap, IString};
use yew::prelude::*;

use crate::config::BRAILLE_KEY_NAMES;

#[derive(Clone, Copy, Default, PartialEq, Eq, ImplicitClone, Debug)]
pub enum KeyState {
    #[default]
    Reset,
    Pressed,
    Released,
}

impl KeyState {
    pub fn was_pressed(self) -> bool {
        self != Self::Reset
    }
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

impl Default for KeyboardState {
    fn default() -> Self {
        let keys = BRAILLE_KEY_NAMES
            .iter()
            .copied()
            .map(|k| (IString::from(k), KeyState::default()))
            .collect();

        Self { keys }
    }
}

impl KeyboardState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn pressed_keys(&self) -> IArray<(IString, bool)> {
        self.keys
            .iter()
            .map(|(k, v)| (k.clone(), v.was_pressed()))
            .collect()
    }

    pub fn pressed_key_count(&self) -> usize {
        self.keys.values().filter(|s| s.was_pressed()).count()
    }

    pub fn chord(&self) -> Option<IArray<bool>> {
        let pressed = self.keys.values().any(|s| s == &KeyState::Pressed);
        let released = self.keys.values().any(|s| s == &KeyState::Released);

        (!pressed && released).then(|| {
            self.keys
                .values()
                .map(|s| s == &KeyState::Released)
                .collect()
        })
    }

    fn map_states(&self, f: impl Fn(&IString, KeyState) -> KeyState) -> Self {
        let keys = self
            .keys
            .iter()
            .map(|(k, v)| (k.clone(), f(k, *v)))
            .collect();
        Self { keys }
    }

    fn with_key(&self, key: &IString, state: KeyState) -> Self {
        self.map_states(|k, v| if k == key { state } else { v })
    }
}

impl Reducible for KeyboardState {
    type Action = KeyboardAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let new = match action {
            KeyboardAction::KeyDown(key) => {
                self.with_key(&key, KeyState::Pressed)
            }
            KeyboardAction::KeyUp(key) => {
                self.with_key(&key, KeyState::Released)
            }
            KeyboardAction::Reset => self.map_states(|_, _| KeyState::Reset),
        };
        Rc::new(new)
    }
}
