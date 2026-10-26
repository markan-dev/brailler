use std::rc::Rc;

use implicit_clone::ImplicitClone;
use implicit_clone::unsync::IString;
use serde::{Deserialize, Serialize};
use yew::prelude::*;

use crate::config::{CACHE, HISTORY_CAP, MAX_CHAR_COUNT};
use crate::core::is_braille_char;
use crate::core::node::{caret_position, node_selections};
use crate::state::History;

type EntryHistory = History<Entry, HISTORY_CAP>;

#[derive(PartialEq, Clone, ImplicitClone, Debug)]
pub struct Entry {
    pub text: IString,
    pub caret_pos: usize,
}

#[derive(Serialize, Deserialize, Default)]
pub struct EntryDef {
    pub text: String,
    pub caret_pos: usize,
}

impl From<EntryDef> for Entry {
    fn from(value: EntryDef) -> Self {
        Self {
            text: value.text.into(),
            caret_pos: value.caret_pos,
        }
    }
}

impl From<Entry> for EntryDef {
    fn from(value: Entry) -> Self {
        Self {
            text: value.text.to_string(),
            caret_pos: value.caret_pos,
        }
    }
}

#[derive(Serialize, Deserialize, Default)]
pub struct TextAreaDef {
    entry: EntryDef,
    undo: Vec<EntryDef>,
    redo: Vec<EntryDef>,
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
            text: def.entry.text.into(),
            caret_pos: def.entry.caret_pos,
            update_caret: 0,
            history: History::new(
                def.undo.into_iter().map(Entry::from),
                def.redo.into_iter().map(Entry::from),
            ),
        }
    }
}

impl From<TextAreaState> for TextAreaDef {
    fn from(state: TextAreaState) -> Self {
        Self {
            entry: state.entry().into(),
            undo: state.history.undo.into_iter().map(EntryDef::from).collect(),
            redo: state.history.redo.into_iter().map(EntryDef::from).collect(),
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
        CACHE.textarea.set(updated.clone().into());
        Rc::new(updated)
    }
}

impl TextAreaState {
    pub fn new() -> Self {
        let saved: TextAreaDef = CACHE.textarea.get();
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
