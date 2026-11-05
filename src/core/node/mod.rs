use web_sys::wasm_bindgen::prelude::*;
use web_sys::{HtmlElement, HtmlTextAreaElement, Node};
use yew::KeyboardEvent;

use crate::config::SUPER_MODIFIERS;

pub fn focus(node: &Node) {
    node.dyn_ref::<HtmlElement>()
        .unwrap_throw()
        .focus()
        .unwrap_throw();
}

pub fn super_pressed(event: &KeyboardEvent) -> bool {
    SUPER_MODIFIERS
        .into_iter()
        .any(|modifier| event.get_modifier_state(modifier))
}

pub fn selection_start(textarea: &HtmlTextAreaElement) -> u32 {
    textarea.selection_start().unwrap_throw().unwrap_throw()
}

pub fn selection_end(textarea: &HtmlTextAreaElement) -> u32 {
    textarea.selection_end().unwrap_throw().unwrap_throw()
}
