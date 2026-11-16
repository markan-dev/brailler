use std::iter::repeat_with;

use braille_parser::braille_char::{self, BRAILLE_DOT_COUNT};
use implicit_clone::ImplicitClone;
use implicit_clone::unsync::IString;
use yew::prelude::*;
use yew_hooks::{UseMapHandle, use_map};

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

#[derive(Clone, PartialEq, ImplicitClone)]
pub struct UseBrailleKeyboardHandle {
    map: UseMapHandle<&'static str, Key>,
}

#[hook]
pub fn use_braille_keyboard() -> UseBrailleKeyboardHandle {
    UseBrailleKeyboardHandle {
        map: use_map(
            BRAILLE_KEY_NAMES
                .into_iter()
                .zip(repeat_with(Key::default))
                .collect(),
        ),
    }
}

impl UseBrailleKeyboardHandle {
    fn set_key(&self, key: &str, state: Key) {
        if let Some(key) = BRAILLE_KEY_NAMES.iter().find(|&&k| k == key) {
            self.map.update(key, state);
        }
    }

    pub fn press(&self, key: &str) {
        self.set_key(key, Key::Pressed);
    }

    pub fn release(&self, key: &str) {
        self.set_key(key, Key::Released);
    }

    pub fn reset(&self, key: &str) {
        self.set_key(key, Key::Reset);
    }

    pub fn toggle(&self, key: &str) {
        if self.key_state(key).was_pressed() {
            self.reset(key);
        } else {
            self.release(key);
        }
    }

    pub fn key_state(&self, key: &str) -> Key {
        self.map.current()[key]
    }

    pub fn reset_all(&self) {
        for key in BRAILLE_KEY_NAMES {
            self.reset(key);
        }
    }

    pub fn pressed_keys(&self) -> [(IString, bool); BRAILLE_DOT_COUNT] {
        let map = self.map.current();
        BRAILLE_KEY_NAMES.map(|key| (key.into(), map[key].was_pressed()))
    }

    pub fn pressed_key_count(&self) -> usize {
        self.map
            .current()
            .values()
            .filter(|v| v.was_pressed())
            .count()
    }

    pub fn resolve_chord(&self) -> Option<char> {
        let map = self.map.current();

        let pressed = map.values().any(|s| s == &Key::Pressed);
        let released = map.values().any(|s| s == &Key::Released);

        (!pressed && released).then(|| {
            let dots = BRAILLE_KEY_NAMES.map(|key| map[key] == Key::Released);
            braille_char::from_dots(dots)
        })
    }
}
