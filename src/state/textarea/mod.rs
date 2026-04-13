use std::rc::Rc;

use implicit_clone::unsync::IString;
use itertools::Itertools;
use yew::prelude::*;

use crate::{core::is_braille_char, node};

#[derive(Clone, PartialEq)]
pub struct BrailleTextAreaState {
    pub node_ref: NodeRef,
    pub value: IString,
    pub caret_pos: usize,
    pub max_char_count: usize,
    pub update_caret: u32,
}

impl BrailleTextAreaState {
    pub fn new(value: &str, max_char_count: usize) -> Self {
        let caret_pos = value.chars().count();
        let filtered_value = value
            .chars()
            .filter(|ch| is_braille_char(*ch))
            .collect::<String>();
        Self {
            node_ref: NodeRef::default(),
            value: filtered_value.into(),
            caret_pos,
            max_char_count,
            update_caret: 0,
        }
    }

    #[must_use]
    fn updated(&self, value: IString, caret_pos: usize) -> Self {
        Self {
            value,
            caret_pos,
            update_caret: self.update_caret.wrapping_add(1),
            ..self.clone()
        }
    }

    #[must_use]
    fn inserted(&self, text: &str) -> Self {
        let node = self.node_ref.get().unwrap();
        let selections = || node::get_node_selection_ranges(&node);

        let selection_len: usize = selections().map(|range| range.len()).sum();
        let caret_pos = node::get_caret_position(&node).unwrap();
        let prev_value_len = self.value.chars().count();
        let tail_pos = selections().last().map_or(caret_pos, |range| range.end);

        let head = self.value.chars().take(caret_pos);
        let filtered_text = text.chars().filter(|ch| is_braille_char(*ch));
        let mid = selections().tuple_windows().flat_map(|(a, b)| {
            self.value.chars().skip(a.end).take(b.start - a.end)
        });
        let tail = self.value.chars().skip(tail_pos);

        let mut combined = head.chain(filtered_text).chain(mid).chain(tail);
        let new_value: String =
            combined.by_ref().take(self.max_char_count).collect();

        let new_value_len = new_value.chars().count();
        let overflow_len = combined.count();

        let offset =
            new_value_len + overflow_len + selection_len - prev_value_len;
        let new_caret_pos = (caret_pos + offset).min(self.max_char_count);

        self.updated(new_value.into(), new_caret_pos)
    }

    #[must_use]
    fn deleted(&self, offset: isize) -> Self {
        let node = self.node_ref.get().unwrap();
        let selections = || node::get_node_selection_ranges(&node);
        if selections().any(|range| !range.is_empty()) {
            return self.inserted("");
        }

        let caret_pos = node::get_caret_position(&node).unwrap();
        let offset_left = offset.min(0);
        let offset_right = offset.max(0) as usize;
        let new_caret_pos = caret_pos.saturating_add_signed(offset_left);

        let head = self.value.chars().take(new_caret_pos);
        let tail = self.value.chars().skip(caret_pos + offset_right);

        let new_value: String = head.chain(tail).collect();

        self.updated(new_value.into(), new_caret_pos)
    }
}

pub enum TextAreaAction {
    Insert(IString),
    Delete(isize),
}

impl Reducible for BrailleTextAreaState {
    type Action = TextAreaAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        match action {
            TextAreaAction::Insert(text) => Rc::new(self.inserted(&text)),
            TextAreaAction::Delete(offset) => Rc::new(self.deleted(offset)),
        }
    }
}
