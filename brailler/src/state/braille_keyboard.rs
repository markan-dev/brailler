use std::collections::HashMap;
use std::iter::repeat;
use std::rc::Rc;

use braille_parser::braille_char::{self, BRAILLE_DOT_COUNT};
use implicit_clone::ImplicitClone;
use implicit_clone::unsync::IString;
use yew::prelude::*;

use crate::config::BRAILLE_KEY_NAMES;

#[derive(Clone, Copy, PartialEq, Eq, ImplicitClone, Debug)]
pub enum Key {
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
    Press(IString, bool),
    Release(IString),
    Toggle(IString),
    ResetAllKeys,
    Focus,
    Blur,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrailleKeyboardState {
    map: HashMap<&'static str, Key>,
    visible: bool,
    invalid_key: IString,
}

impl Reducible for BrailleKeyboardState {
    type Action = BKeyboardAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let new = (*self).clone();
        let new = match action {
            BKeyboardAction::Press(key, invalid) => new
                .with_invalid_key(if invalid { key.clone() } else { "".into() })
                .with_key(&key, Key::Pressed),
            BKeyboardAction::Release(key) => new.with_key(&key, Key::Released),
            BKeyboardAction::Toggle(key) => new.toggle(&key),
            BKeyboardAction::ResetAllKeys => new.reset_all_keys(),
            BKeyboardAction::Focus => new.with_visible(true),
            BKeyboardAction::Blur => new.with_visible(false),
        };
        Rc::new(new)
    }
}
impl Default for BrailleKeyboardState {
    fn default() -> Self {
        let map = BRAILLE_KEY_NAMES
            .into_iter()
            .zip(repeat(Key::Reset))
            .collect();
        Self {
            map,
            visible: false,
            invalid_key: "".into(),
        }
    }
}

impl BrailleKeyboardState {
    #[must_use]
    fn with_key(mut self, key: &str, state: Key) -> Self {
        if let Some(key) = BRAILLE_KEY_NAMES.into_iter().find(|n| *n == key) {
            self.map.insert(key, state);
        }
        self
    }

    #[must_use]
    fn with_visible(self, visible: bool) -> Self {
        Self { visible, ..self }
    }

    #[must_use]
    fn with_invalid_key(self, invalid_key: IString) -> Self {
        Self {
            invalid_key,
            ..self
        }
    }

    #[must_use]
    fn toggle(self, key: &str) -> Self {
        let state = if self.map[key].was_pressed() {
            Key::Reset
        } else {
            Key::Released
        };
        self.with_key(key, state)
    }

    #[must_use]
    fn reset_all_keys(mut self) -> Self {
        for key in BRAILLE_KEY_NAMES {
            self.map.insert(key, Key::Reset);
        }
        self
    }

    #[must_use]
    pub const fn visible(&self) -> bool {
        self.visible
    }

    #[must_use]
    pub fn invalid_key(&self) -> IString {
        self.invalid_key.clone()
    }

    #[must_use]
    pub fn is_error(&self) -> bool {
        !self.invalid_key.is_empty()
    }

    #[must_use]
    pub fn pressed_keys(&self) -> [(IString, bool); BRAILLE_DOT_COUNT] {
        BRAILLE_KEY_NAMES.map(|key| (key.into(), self.map[key].was_pressed()))
    }

    #[must_use]
    pub fn pressed_key_count(&self) -> usize {
        self.map.values().filter(|v| v.was_pressed()).count()
    }

    #[must_use]
    pub fn resolve_chord(&self) -> Option<char> {
        let pressed = self.map.values().any(|s| s == &Key::Pressed);
        let released = self.map.values().any(|s| s == &Key::Released);

        (!pressed && released).then(|| {
            let dots = BRAILLE_KEY_NAMES.map(|key| self.map[key].was_pressed());
            braille_char::from_dots(dots)
        })
    }
}
