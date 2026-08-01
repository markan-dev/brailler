use std::iter::ExactSizeIterator;
use std::rc::Rc;

use implicit_clone::unsync::IString;
use yew::prelude::*;

use crate::core::is_braille_char;
use crate::core::node::{caret_position, node_selections};

#[derive(Clone, PartialEq)]
pub struct TextAreaState {
    pub node_ref: NodeRef,
    pub value: IString,
    pub caret_pos: usize,
    pub update_caret: u32,
    save_value: Callback<IString>,
    max_char_count: usize,
}

impl TextAreaState {
    pub fn new(
        value: &str,
        save_value: Callback<IString>,
        max_char_count: usize,
    ) -> Self {
        let caret_pos = value.chars().count();
        let filtered_value = value
            .chars()
            .filter(is_braille_char)
            .take(max_char_count)
            .collect::<String>();
        Self {
            node_ref: NodeRef::default(),
            value: filtered_value.into(),
            caret_pos,
            update_caret: 0,
            max_char_count,
            save_value,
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

        let selections: Vec<_> = node_selections(&node).collect();
        let selection_len: usize =
            selections.iter().map(ExactSizeIterator::len).sum();
        let caret_pos = caret_position(&node).unwrap();
        let prev_value_len = self.value.chars().count();
        let tail_pos = selections.last().map_or(caret_pos, |range| range.end);

        let chars: Vec<char> = self.value.chars().collect();
        let inserted: Vec<char> =
            text.chars().filter(is_braille_char).collect();
        let head = chars.iter().take(caret_pos);
        let mid = selections.windows(2).flat_map(|window| {
            let (a, b) = (&window[0], &window[1]);
            chars[a.end..b.start].iter()
        });
        let tail = chars.iter().skip(tail_pos);

        let mut combined = head.chain(inserted.iter()).chain(mid).chain(tail);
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
        if node_selections(&node).any(|range| !range.is_empty()) {
            return self.inserted("");
        }

        let caret_pos = caret_position(&node).unwrap();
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

impl Reducible for TextAreaState {
    type Action = TextAreaAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let updated = match action {
            TextAreaAction::Insert(text) => self.inserted(&text),
            TextAreaAction::Delete(offset) => self.deleted(offset),
        };
        self.save_value.emit(updated.value.clone());
        Rc::new(updated)
    }
}
