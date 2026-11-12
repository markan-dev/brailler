use std::borrow::Cow;

use crate::token::{TStyle, TType};

pub type TValue = Cow<'static, str>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub position: usize,
    pub value: TValue,
    pub type_: TType,
    pub style: TStyle,
}

impl Token {
    pub fn new(
        position: usize,
        value: impl Into<TValue>,
        type_: TType,
        style: TStyle,
    ) -> Self {
        Self {
            position,
            value: value.into(),
            type_,
            style,
        }
    }

    #[must_use]
    pub fn unknown(position: usize) -> Self {
        Self::new(position, "", TType::Unknown, TStyle::Normal)
    }

    #[must_use]
    pub fn paren(
        position: usize,
        value: impl Into<TValue>,
        style: TStyle,
    ) -> Self {
        Self::new(position, value, TType::Parenthesis, style)
    }

    #[must_use]
    pub fn whitespace(position: usize, value: impl Into<TValue>) -> Self {
        Self::new(position, value, TType::Whitespace, TStyle::Normal)
    }
}
