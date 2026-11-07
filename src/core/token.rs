use implicit_clone::ImplicitClone;

#[derive(Debug, Clone, Default, ImplicitClone, PartialEq, Eq)]
pub struct Token {
    pub position: usize,
    pub value: char,
    pub type_: TType,
    pub style: TStyle,
}

impl Token {
    pub const fn new(
        position: usize,
        value: char,
        type_: TType,
        style: TStyle,
    ) -> Self {
        Self {
            position,
            value,
            type_,
            style,
        }
    }

    #[must_use]
    pub const fn unknown(position: usize) -> Self {
        Self {
            position,
            value: '#',
            type_: TType::Unknown,
            style: TStyle::Normal,
        }
    }

    #[must_use]
    pub const fn paren(position: usize, opened: bool, style: TStyle) -> Self {
        Self {
            position,
            value: if opened { '(' } else { ')' },
            type_: TType::Parenthesis,
            style,
        }
    }

    #[must_use]
    pub const fn verse(position: usize) -> Self {
        Self {
            position,
            value: '\n',
            type_: TType::Verse,
            style: TStyle::Normal,
        }
    }

    #[must_use]
    pub const fn whitespace(position: usize, value: char) -> Self {
        Self {
            position,
            value,
            type_: TType::Whitespace,
            style: TStyle::Normal,
        }
    }
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub enum TType {
    #[default]
    Word,
    Number,
    Parenthesis,
    Verse,
    Whitespace,
    Unknown,
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub enum TStyle {
    #[default]
    Normal,
    Italic,
}
