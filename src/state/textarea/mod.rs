use std::rc::Rc;

use gloo::storage::{LocalStorage, Storage};
use implicit_clone::ImplicitClone;
use implicit_clone::unsync::IString;
use serde::{Deserialize, Serialize};
use yew::prelude::*;

use crate::config::{HISTORY_CAP, MAX_CHAR_COUNT, TEXTAREA_KEY};
use crate::core::node::{caret_position, node_selections};
use crate::core::{is_braille_char, istring_serde};
use crate::state::History;

type EntryHistory = History<Entry, HISTORY_CAP>;

#[derive(
    PartialEq, Default, Clone, ImplicitClone, Debug, Serialize, Deserialize,
)]
pub struct Entry {
    #[serde(with = "istring_serde")]
    pub text: IString,
    pub caret_pos: usize,
}

#[derive(Serialize, Deserialize, Default)]
pub struct TextAreaDef {
    entry: Entry,
    undo: Vec<Entry>,
    redo: Vec<Entry>,
}

pub enum TextAreaAction {
    Insert(IString),
    Delete(isize),
    Undo,
    Redo,
}

#[derive(Clone, PartialEq)]
pub struct TextAreaState {
    pub node_ref: NodeRef,
    pub text: IString,
    pub caret_pos: usize,
    pub update_caret: u32,
    history: EntryHistory,
}

impl From<TextAreaDef> for TextAreaState {
    fn from(def: TextAreaDef) -> Self {
        Self {
            node_ref: NodeRef::default(),
            text: def.entry.text,
            caret_pos: def.entry.caret_pos,
            update_caret: 0,
            history: History::new(def.undo, def.redo),
        }
    }
}

impl From<&TextAreaState> for TextAreaDef {
    fn from(state: &TextAreaState) -> Self {
        Self {
            entry: state.entry(),
            undo: state.history.undo.iter().cloned().collect(),
            redo: state.history.redo.iter().cloned().collect(),
        }
    }
}

impl Reducible for TextAreaState {
    type Action = TextAreaAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let updated = match action {
            TextAreaAction::Insert(text) => self.inserted(&text),
            TextAreaAction::Delete(offset) => self.deleted(offset),
            TextAreaAction::Undo => self.undo(),
            TextAreaAction::Redo => self.redo(),
        };
        updated.persist();
        Rc::new(updated)
    }
}

impl TextAreaState {
    pub fn new() -> Self {
        let saved: TextAreaDef =
            LocalStorage::get(TEXTAREA_KEY).unwrap_or_default();
        Self::from(saved)
    }

    fn persist(&self) {
        _ = LocalStorage::set(TEXTAREA_KEY, TextAreaDef::from(self));
    }

    #[must_use]
    fn entry(&self) -> Entry {
        Entry {
            text: self.text.clone(),
            caret_pos: self.caret_pos,
        }
    }

    #[must_use]
    fn with_entry(
        &self,
        Entry { text, caret_pos }: Entry,
        history: EntryHistory,
    ) -> Self {
        Self {
            node_ref: self.node_ref.clone(),
            text,
            caret_pos,
            update_caret: self.update_caret.wrapping_add(1),
            history,
        }
    }

    #[must_use]
    fn edited(&self, text: IString, caret_pos: usize) -> Self {
        let mut history = self.history.clone();
        history.push_undo(self.entry());
        self.with_entry(Entry { text, caret_pos }, history)
    }

    #[must_use]
    fn step(
        &self,
        advance: impl FnOnce(&mut EntryHistory, Entry) -> Option<Entry>,
    ) -> Self {
        let mut history = self.history.clone();
        advance(&mut history, self.entry()).map_or_else(
            || self.clone(),
            |entry| self.with_entry(entry, history),
        )
    }

    #[must_use]
    fn undo(&self) -> Self {
        self.step(EntryHistory::back)
    }

    #[must_use]
    fn redo(&self) -> Self {
        self.step(EntryHistory::forward)
    }

    #[must_use]
    fn inserted(&self, text: &str) -> Self {
        let node = self.node_ref.get().unwrap();

        let selections: Vec<_> = node_selections(&node).collect();
        let caret_pos = caret_position(&node).unwrap();
        let tail_pos = selections.last().map_or(caret_pos, |range| range.end);

        let chars: Vec<char> = self.text.chars().collect();
        let inserted: Vec<char> =
            text.chars().filter(is_braille_char).collect();
        let head = chars.iter().take(caret_pos);
        let mid = selections
            .windows(2)
            .flat_map(|pair| chars[pair[0].end..pair[1].start].iter());
        let tail = chars.iter().skip(tail_pos);

        let mut combined = head.chain(inserted.iter()).chain(mid).chain(tail);
        let new_value: String =
            combined.by_ref().take(MAX_CHAR_COUNT).collect();

        let new_caret_pos = (caret_pos + inserted.len()).min(MAX_CHAR_COUNT);

        self.edited(new_value.into(), new_caret_pos)
    }

    #[must_use]
    fn deleted(&self, offset: isize) -> Self {
        let node = self.node_ref.get().unwrap();
        if node_selections(&node).any(|range| !range.is_empty()) {
            return self.inserted("");
        }

        let caret_pos = caret_position(&node).unwrap();
        let new_caret_pos = caret_pos.saturating_add_signed(offset.min(0));
        let right = offset.max(0) as usize;

        let head = self.text.chars().take(new_caret_pos);
        let tail = self.text.chars().skip(caret_pos + right);

        self.edited(head.chain(tail).collect::<String>().into(), new_caret_pos)
    }
}
