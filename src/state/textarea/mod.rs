use std::rc::Rc;

use implicit_clone::unsync::IString;
use wasm_bindgen::UnwrapThrowExt;
use web_sys::HtmlTextAreaElement;
use yew::prelude::*;

use crate::{
    config::{CACHE, MAX_CHAR_COUNT},
    core::{
        is_braille_char,
        node::{selection_end, selection_start},
    },
};

pub enum TextAreaAction {
    Insert(IString),
    Validate,
}

#[derive(Clone, PartialEq)]
pub struct TextAreaState {
    pub node_ref: NodeRef,
    pub text: IString,
}

impl Reducible for TextAreaState {
    type Action = TextAreaAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let updated = match action {
            TextAreaAction::Insert(text) => self.inserted(&text),
            TextAreaAction::Validate => self.validated(),
        };
        CACHE.input.set(updated.text.to_string());
        Rc::new(updated)
    }
}

impl TextAreaState {
    pub fn new() -> Self {
        let cached = CACHE.input.get();
        Self {
            node_ref: NodeRef::default(),
            text: cached.into(),
        }
    }

    #[must_use]
    fn inserted(&self, text: &str) -> Self {
        let textarea =
            self.node_ref.cast::<HtmlTextAreaElement>().unwrap_throw();

        let start = selection_start(&textarea);
        let end = selection_end(&textarea);

        let value_len = textarea.value().chars().count();
        let deleted = end.saturating_sub(start) as usize;
        let max_insert_len = MAX_CHAR_COUNT.saturating_sub(value_len + deleted);
        let insert_text: String = text.chars().take(max_insert_len).collect();

        textarea
            .set_range_text_with_start_and_end_and_mode(
                &insert_text,
                start,
                end,
                "end",
            )
            .unwrap_throw();

        Self {
            text: textarea.value().into(),
            node_ref: self.node_ref.clone(),
        }
    }

    #[must_use]
    fn validated(&self) -> Self {
        let textarea =
            self.node_ref.cast::<HtmlTextAreaElement>().unwrap_throw();

        let end = selection_end(&textarea);
        let value = textarea.value();

        let filtered: String = textarea
            .value()
            .chars()
            .filter(is_braille_char)
            .take(MAX_CHAR_COUNT)
            .collect();

        let offset =
            filtered.chars().count() as i32 - value.chars().count() as i32;

        let caret_pos = (end as i32 + offset) as u32;

        textarea.set_value(&filtered);
        textarea.set_selection_start(Some(caret_pos)).unwrap_throw();
        textarea.set_selection_end(Some(caret_pos)).unwrap_throw();

        Self {
            text: filtered.into(),
            node_ref: self.node_ref.clone(),
        }
    }
}
