use std::collections::HashMap;
use std::iter::repeat_with;
use std::rc::Rc;

use braille_parser::braille_char::{self, BRAILLE_DOT_COUNT};
use implicit_clone::ImplicitClone;
use implicit_clone::unsync::IString;
use yew::prelude::*;

use crate::config::BRAILLE_KEY_NAMES;

#[derive(Clone, Copy, Default, PartialEq, Eq, ImplicitClone, Debug)]
pub enum Key {
    #[default]
    Reset,
    Pressed,
    Released,
}

impl Key {
    pub fn was_pressed(self) -> bool {
        self != Self::Reset
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BKeyboardAction {
    Press(IString),
    Release(IString),
    Toggle(IString),
    Reset,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrailleKeyboardState {
    map: HashMap<&'static str, Key>,
}

impl Default for BrailleKeyboardState {
    fn default() -> Self {
        let map = BRAILLE_KEY_NAMES
            .into_iter()
            .zip(repeat_with(Key::default))
            .collect();
        Self { map }
    }
}

impl Reducible for BrailleKeyboardState {
    type Action = BKeyboardAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let new = match action {
            BKeyboardAction::Press(key) => self.with_key(&key, Key::Pressed),
            BKeyboardAction::Release(key) => self.with_key(&key, Key::Released),
            BKeyboardAction::Toggle(key) => self.toggle(&key),
            BKeyboardAction::Reset => self.reset(),
        };
        Rc::new(new)
    }
}

impl BrailleKeyboardState {
    pub const fn new(map: HashMap<&'static str, Key>) -> Self {
        Self { map }
    }

    fn with_key(&self, key: &str, state: Key) -> Self {
        BRAILLE_KEY_NAMES
            .into_iter()
            .find(|n| *n == key)
            .map_or_else(
                || self.clone(),
                |key| {
                    let mut map = self.map.clone();
                    map.insert(key, state);
                    Self::new(map)
                },
            )
    }

    fn toggle(&self, key: &str) -> Self {
        let state = if self.map[key].was_pressed() {
            Key::Reset
        } else {
            Key::Released
        };
        self.with_key(key, state)
    }

    fn reset(&self) -> Self {
        let map = self
            .map
            .keys()
            .copied()
            .zip(repeat_with(Key::default))
            .collect();
        Self::new(map)
    }

    pub fn pressed_keys(&self) -> [(IString, bool); BRAILLE_DOT_COUNT] {
        BRAILLE_KEY_NAMES.map(|key| (key.into(), self.map[key].was_pressed()))
    }

    pub fn pressed_key_count(&self) -> usize {
        self.map.values().filter(|v| v.was_pressed()).count()
    }

    pub fn resolve_chord(&self) -> Option<char> {
        let pressed = self.map.values().any(|s| s == &Key::Pressed);
        let released = self.map.values().any(|s| s == &Key::Released);

        (!pressed && released).then(|| {
            let dots = BRAILLE_KEY_NAMES.map(|key| self.map[key].was_pressed());
            braille_char::from_dots(dots)
        })
    }
}
