use std::iter;
use std::rc::Rc;

use im::OrdMap;
use implicit_clone::ImplicitClone;
use implicit_clone::unsync::IString;
use yew::prelude::*;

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
    pub keys: OrdMap<IString, KeyState>,
}

impl KeyboardState {
    pub fn new(keys: [&str; 6]) -> Self {
        let keys = keys
            .into_iter()
            .map(IString::from)
            .zip(iter::repeat_with(KeyState::default))
            .collect();
        Self { keys }
    }
}

impl Reducible for KeyboardState {
    type Action = KeyboardAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut new_keys = self.keys.clone();
        match action {
            KeyboardAction::KeyDown(key) => {
                new_keys.entry(key).and_modify(|v| *v = KeyState::Pressed);
            }
            KeyboardAction::KeyUp(key) => {
                new_keys.entry(key).and_modify(|v| *v = KeyState::Released);
            }
            KeyboardAction::Reset => {
                new_keys =
                    new_keys.keys().map(|k| (k, KeyState::Reset)).collect();
            }
        }
        let new = Self { keys: new_keys };
        Rc::new(new)
    }
}
