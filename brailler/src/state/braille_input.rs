use std::rc::Rc;

use braille_parser::braille_char;
use implicit_clone::unsync::IString;
use wasm_bindgen::UnwrapThrowExt;
use web_sys::HtmlTextAreaElement;
use yew::prelude::*;

use crate::config::MAX_CHAR_COUNT;
use crate::core::node::{
    selection_end,
    selection_start,
    set_caret_pos,
    set_range_text,
};

pub fn validate_value(input: &str) -> String {
    input
        .chars()
        .filter(braille_char::is_valid)
        .take(MAX_CHAR_COUNT)
        .collect()
}

fn insert(textarea: &HtmlTextAreaElement, text: &str) {
    let start = selection_start(textarea);
    let end = selection_end(textarea);

    let value_len = textarea.value().chars().count();
    let deleted = (end - start) as usize;

    let remaining_len = value_len - deleted;
    let max_insert_len = MAX_CHAR_COUNT - remaining_len;

    let insert_text: String = text.chars().take(max_insert_len).collect();

    set_range_text(textarea, &insert_text, start, end, "end");
}

fn move_caret(textarea: &HtmlTextAreaElement, offset: i32) {
    let end = selection_end(textarea);
    let caret_pos = end.saturating_add_signed(offset);
    set_caret_pos(textarea, caret_pos);
}

fn delete(textarea: &HtmlTextAreaElement, offset: i32) {
    let start = selection_start(textarea);
    let end = selection_end(textarea);

    if start != end {
        insert(textarea, "");
        return;
    }

    let value = textarea.value();
    let head_len = end.saturating_add_signed(offset.min(0));
    let tail_offset = end + offset.max(0) as u32;

    let head = value.chars().take(head_len as usize);
    let tail = value.chars().skip(tail_offset as usize);
    let new_value: String = head.chain(tail).collect();

    textarea.set_value(&new_value);
    set_caret_pos(textarea, head_len);
}

fn validate(textarea: &HtmlTextAreaElement) {
    let end = selection_end(textarea) as usize;
    let value = textarea.value();

    let caret_pos = value
        .chars()
        .filter(braille_char::is_valid)
        .take(end.min(MAX_CHAR_COUNT))
        .count() as u32;

    let filtered = validate_value(&value);

    textarea.set_value(&filtered);
    set_caret_pos(textarea, caret_pos);
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BInputAction {
    Insert(IString),
    Delete(i32),
    MoveCaret(i32),
    Validate,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BrailleInputState {
    node_ref: NodeRef,
    value: IString,
}

impl BrailleInputState {
    pub fn new(value: String) -> Self {
        Self {
            node_ref: NodeRef::default(),
            value: value.into(),
        }
    }

    fn textarea_element(&self) -> HtmlTextAreaElement {
        self.node_ref.cast::<HtmlTextAreaElement>().unwrap_throw()
    }

    pub fn value(&self) -> IString {
        self.value.clone()
    }

    pub const fn node_ref(&self) -> &NodeRef {
        &self.node_ref
    }
}

impl Reducible for BrailleInputState {
    type Action = BInputAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let textarea = self.textarea_element();
        match action {
            BInputAction::Insert(text) => insert(&textarea, &text),
            BInputAction::Delete(offset) => delete(&textarea, offset),
            BInputAction::MoveCaret(offset) => move_caret(&textarea, offset),
            BInputAction::Validate => validate(&textarea),
        }
        let new = Self {
            node_ref: self.node_ref.clone(),
            value: textarea.value().into(),
        };
        Rc::new(new)
    }
}
