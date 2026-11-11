use crate::token::{TType, TValue};
use crate::translate::{digit, letter, punct, upper_letter};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ParserState {
    #[default]
    Normal,
    CapitalNext,
    CapsLock,
    Number,
    Verse,
}

impl ParserState {
    #[must_use]
    pub fn translate(self, ch: char) -> Option<TValue> {
        let sets = match self {
            Self::Normal => vec![letter, punct],
            Self::Number => vec![digit, punct],
            Self::CapitalNext => vec![upper_letter as _],
            Self::CapsLock => vec![upper_letter, punct],
            Self::Verse => vec![],
        };
        sets.into_iter().find_map(|t| t(ch))
    }
}

impl From<ParserState> for TType {
    fn from(value: ParserState) -> Self {
        match value {
            ParserState::Number => Self::Number,
            _ => Self::Letter,
        }
    }
}
