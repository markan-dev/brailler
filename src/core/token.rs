use std::borrow::Cow;

use implicit_clone::ImplicitClone;

pub type TValue = Cow<'static, str>;

#[derive(Debug, Clone, ImplicitClone, PartialEq, Eq)]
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
        Self::new(position, "#", TType::Unknown, TStyle::Normal)
    }

    #[must_use]
    pub fn paren(position: usize, opened: bool, style: TStyle) -> Self {
        let value = if opened { "(" } else { ")" };
        Self::new(position, value, TType::Parenthesis, style)
    }

    #[must_use]
    pub fn whitespace(position: usize, ch: char) -> Self {
        let value = match ch {
            '\n' => "\n",
            _ => " ",
        };
        Self::new(position, value, TType::Whitespace, TStyle::Normal)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TType {
    Letter,
    Number,
    Parenthesis,
    Whitespace,
    Unknown,
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub enum TStyle {
    #[default]
    Normal,
    Italic,
}
