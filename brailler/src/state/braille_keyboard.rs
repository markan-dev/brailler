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

#[must_use]
fn key_index(key: &str) -> Option<usize> {
    BRAILLE_KEY_NAMES
        .into_iter()
        .enumerate()
        .find_map(|(i, name)| (name == key).then_some(i))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BKeyboardAction {
    Press(IString, bool),
    Release(IString),
    ToggleDot(usize),
    ResetAllKeys,
    Focus,
    Blur,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrailleKeyboardState {
    keys: [Key; BRAILLE_DOT_COUNT],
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
            BKeyboardAction::ToggleDot(index) => new.toggle_dot(index),
            BKeyboardAction::ResetAllKeys => new.reset_all_keys(),
            BKeyboardAction::Focus => new.with_visible(true),
            BKeyboardAction::Blur => new
                .reset_all_keys()
                .with_invalid_key("".into())
                .with_visible(false),
        };
        Rc::new(new)
    }
}
impl Default for BrailleKeyboardState {
    fn default() -> Self {
        Self {
            keys: [Key::Reset; _],
            visible: false,
            invalid_key: "".into(),
        }
    }
}

impl BrailleKeyboardState {
    #[must_use]
    fn with_key(mut self, key: &str, state: Key) -> Self {
        if let Some(i) = key_index(key) {
            self.keys[i] = state;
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
    fn toggle_dot(mut self, index: usize) -> Self {
        self.keys[index] = if self.keys[index].was_pressed() {
            Key::Reset
        } else {
            Key::Released
        };
        self
    }

    #[must_use]
    fn reset_all_keys(self) -> Self {
        Self {
            keys: [Key::Reset; _],
            ..self
        }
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
    pub fn pressed_keys(&self) -> [bool; BRAILLE_DOT_COUNT] {
        self.keys.map(Key::was_pressed)
    }

    #[must_use]
    pub fn pressed_key_count(&self) -> usize {
        self.keys.iter().filter(|v| v.was_pressed()).count()
    }

    #[must_use]
    pub fn resolve_chord(&self) -> Option<char> {
        let pressed = self.keys.iter().any(|s| s == &Key::Pressed);
        let released = self.keys.iter().any(|s| s == &Key::Released);

        (!pressed && released).then(|| {
            let dots = self.pressed_keys();
            braille_char::from_dots(dots)
        })
    }
}
