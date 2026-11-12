use std::rc::Rc;

use braille_parser::braille_char;
use implicit_clone::ImplicitClone;
use implicit_clone::unsync::IString;
use wasm_bindgen::UnwrapThrowExt;
use web_sys::HtmlTextAreaElement;
use yew::prelude::*;

use crate::config::MAX_CHAR_COUNT;
use crate::core::node::{
    selection_end,
    selection_start,
    set_range_text,
    set_selection_end,
    set_selection_start,
};

pub fn validate_value(input: &str) -> String {
    input
        .chars()
        .filter(braille_char::is_valid)
        .take(MAX_CHAR_COUNT)
        .collect()
}

#[hook]
pub fn use_textarea(input: &str) -> UseTextAreaHandle {
    UseTextAreaHandle {
        inner: use_reducer_eq(|| TextAreaState::new(input)),
    }
}

#[derive(Clone, PartialEq, ImplicitClone)]
pub struct UseTextAreaHandle {
    inner: UseReducerHandle<TextAreaState>,
}

impl UseTextAreaHandle {
    pub fn insert(&self, text: &str) {
        self.inner.dispatch(TextAreaAction::Insert(text.into()));
    }

    pub fn validate(&self) {
        self.inner.dispatch(TextAreaAction::Validate);
    }

    pub fn value(&self) -> IString {
        self.inner.value.clone()
    }

    pub fn node_ref(&self) -> &NodeRef {
        &self.inner.node_ref
    }
}

pub enum TextAreaAction {
    Insert(IString),
    Validate,
}

#[derive(Clone, PartialEq)]
pub struct TextAreaState {
    pub node_ref: NodeRef,
    pub value: IString,
}

impl Reducible for TextAreaState {
    type Action = TextAreaAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let textarea = self.textarea_element();

        match action {
            TextAreaAction::Insert(text) => Self::insert(&textarea, &text),
            TextAreaAction::Validate => Self::validate(&textarea),
        }

        Rc::new(self.updated(&textarea))
    }
}

impl TextAreaState {
    pub fn new(value: &str) -> Self {
        Self {
            node_ref: NodeRef::default(),
            value: validate_value(value).into(),
        }
    }

    fn textarea_element(&self) -> HtmlTextAreaElement {
        self.node_ref.cast::<HtmlTextAreaElement>().unwrap_throw()
    }

    fn updated(&self, textarea: &HtmlTextAreaElement) -> Self {
        let value = textarea.value();

        Self {
            value: value.into(),
            node_ref: self.node_ref.clone(),
        }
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
        set_selection_start(textarea, caret_pos);
        set_selection_end(textarea, caret_pos);
    }
}
