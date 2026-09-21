use yew::prelude::*;

const KEY_MODIFIERS: [&str; 4] = ["Meta", "Shift", "Alt", "Control"];
const SUPER_MODIFIERS: [&str; 2] = ["Meta", "Control"];

pub fn modifier_pressed(event: &KeyboardEvent) -> bool {
    KEY_MODIFIERS
        .into_iter()
        .any(|modifier| event.get_modifier_state(modifier))
}

pub fn super_pressed(event: &KeyboardEvent) -> bool {
    let mut modifiers = KEY_MODIFIERS
        .into_iter()
        .filter(|modifier| event.get_modifier_state(modifier));
    let Some(modifier) = modifiers.next() else {
        return false;
    };
    if modifiers.next().is_some() {
        return false;
    }

    SUPER_MODIFIERS.contains(&modifier)
}
