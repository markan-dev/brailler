use web_sys::wasm_bindgen::prelude::*;
use web_sys::{HtmlElement, HtmlTextAreaElement};
use yew::KeyboardEvent;

use crate::config::SUPER_MODIFIERS;

pub fn focus(element: &HtmlElement) {
    element.focus().unwrap_throw();
}

#[must_use]
pub fn super_pressed(event: &KeyboardEvent) -> bool {
    SUPER_MODIFIERS
        .into_iter()
        .any(|modifier| event.get_modifier_state(modifier))
}

pub fn set_range_text(
    textarea: &HtmlTextAreaElement,
    text: &str,
    start: u32,
    end: u32,
    mode: &str,
) {
    textarea
        .set_range_text_with_start_and_end_and_mode(text, start, end, mode)
        .unwrap_throw();
}

pub fn set_selection_start(textarea: &HtmlTextAreaElement, start: u32) {
    textarea.set_selection_start(Some(start)).unwrap_throw();
}

pub fn set_selection_end(textarea: &HtmlTextAreaElement, end: u32) {
    textarea.set_selection_end(Some(end)).unwrap_throw();
}

pub fn set_caret_pos(textarea: &HtmlTextAreaElement, pos: u32) {
    textarea.set_selection_range(pos, pos).unwrap_throw();
}

#[must_use]
pub fn selection_start(textarea: &HtmlTextAreaElement) -> u32 {
    textarea.selection_start().unwrap_throw().unwrap_throw()
}

#[must_use]
pub fn selection_end(textarea: &HtmlTextAreaElement) -> u32 {
    textarea.selection_end().unwrap_throw().unwrap_throw()
}
