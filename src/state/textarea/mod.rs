use crate::core::istring_serde;
use std::iter::ExactSizeIterator;
use std::rc::Rc;

use gloo::storage::{LocalStorage, Storage};
use implicit_clone::unsync::IString;
use serde::{Deserialize, Serialize};
use yew::prelude::*;

use crate::config::{MAX_CHAR_COUNT, TEXTAREA_KEY};
use crate::core::is_braille_char;
use crate::core::node::{caret_position, node_selections};
use crate::state::History;

use implicit_clone::ImplicitClone;

#[derive(Serialize, Deserialize, Default)]
pub struct TextAreaDef {
    entry: Entry,
    undo: Vec<Entry>,
    redo: Vec<Entry>,
}

#[derive(
    PartialEq, Default, Clone, ImplicitClone, Debug, Serialize, Deserialize,
)]
pub struct Entry {
    #[serde(with = "istring_serde")]
    pub text: IString,
    pub caret_pos: usize,
}

pub enum TextAreaAction {
    Insert(IString),
    Delete(isize),
    Undo,
    Redo,
}

impl<const MAX_CHAR_C: usize, const HISTORY_CAP: usize> Reducible
    for TextAreaState<MAX_CHAR_C, HISTORY_CAP>
{
    type Action = TextAreaAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let updated = match action {
            TextAreaAction::Insert(text) => self.inserted(&text),
            TextAreaAction::Delete(offset) => self.deleted(offset),
            TextAreaAction::Undo => self.undo(),
            TextAreaAction::Redo => self.redo(),
        };

        let state = TextAreaDef::from(self);
        LocalStorage::set(TEXTAREA_KEY, state).unwrap();
        Rc::new(updated)
    }
}

impl<const MAX_CHAR_C: usize, const HISTORY_CAP: usize> From<TextAreaDef>
    for TextAreaState<MAX_CHAR_C, HISTORY_CAP>
{
    fn from(value: TextAreaDef) -> Self {
        Self {
            node_ref: NodeRef::default(),
            text: value.entry.text,
            caret_pos: value.entry.caret_pos,
            update_caret: 0,
            history: History::new(value.undo, value.redo),
        }
    }
}

impl<const MAX_CHAR_C: usize, const HISTORY_CAP: usize>
    From<Rc<TextAreaState<MAX_CHAR_C, HISTORY_CAP>>> for TextAreaDef
{
    fn from(value: Rc<TextAreaState<MAX_CHAR_C, HISTORY_CAP>>) -> Self {
        let History { undo, redo } = value.history.clone();
        Self {
            entry: value.entry(),
            undo: undo.into_iter().collect(),
            redo: redo.into_iter().collect(),
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct TextAreaState<const MAX_CHAR_C: usize, const HISTORY_CAP: usize> {
    pub node_ref: NodeRef,
    pub text: IString,
    pub caret_pos: usize,
    pub update_caret: u32,
    history: History<Entry, HISTORY_CAP>,
}

impl<const MAX_CHAR_C: usize, const HISTORY_CAP: usize>
    TextAreaState<MAX_CHAR_C, HISTORY_CAP>
{
    pub fn new() -> Self {
        let saved: TextAreaDef =
            LocalStorage::get(TEXTAREA_KEY).unwrap_or_default();
        Self::from(saved)
    }

    #[must_use]
    fn entry(&self) -> Entry {
        Entry {
            text: self.text.clone(),
            caret_pos: self.caret_pos,
        }
    }

    #[must_use]
    fn value_updated(&self, text: IString, caret_pos: usize) -> Self {
        let entry = Entry { text, caret_pos };
        let mut history = self.history.clone();
        history.push_undo(self.entry());
        self.updated(entry, history)
    }

    fn updated(
        &self,
        entry: Entry,
        history: History<Entry, HISTORY_CAP>,
    ) -> Self {
        let Entry {
            text: value,
            caret_pos,
        } = entry;
        Self {
            text: value,
            caret_pos,
            update_caret: self.update_caret.wrapping_add(1),
            history,
            ..self.clone()
        }
    }

    #[must_use]
    fn undo(&self) -> Self {
        let mut history = self.history.clone();
        history
            .back(self.entry())
            .map_or_else(|| self.clone(), |entry| self.updated(entry, history))
    }

    #[must_use]
    fn redo(&self) -> Self {
        let mut history = self.history.clone();
        history
            .forward(self.entry())
            .map_or_else(|| self.clone(), |entry| self.updated(entry, history))
    }

    #[must_use]
    fn inserted(&self, text: &str) -> Self {
        let node = self.node_ref.get().unwrap();

        let selections: Vec<_> = node_selections(&node).collect();
        let selection_len: usize =
            selections.iter().map(ExactSizeIterator::len).sum();
        let caret_pos = caret_position(&node).unwrap();
        let prev_value_len = self.text.chars().count();
        let tail_pos = selections.last().map_or(caret_pos, |range| range.end);

        let chars: Vec<char> = self.text.chars().collect();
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
            combined.by_ref().take(MAX_CHAR_COUNT).collect();

        let new_value_len = new_value.chars().count();
        let overflow_len = combined.count();

        let offset =
            new_value_len + overflow_len + selection_len - prev_value_len;
        let new_caret_pos = (caret_pos + offset).min(MAX_CHAR_COUNT);

        self.value_updated(new_value.into(), new_caret_pos)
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

        let head = self.text.chars().take(new_caret_pos);
        let tail = self.text.chars().skip(caret_pos + offset_right);

        let new_value: String = head.chain(tail).collect();

        self.value_updated(new_value.into(), new_caret_pos)
    }
}
