use yew::prelude::*;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Token {
    pub value: String,
    pub type_: TType,
    pub style: TStyle,
}

impl Token {
    pub const fn new(value: String, type_: TType, style: TStyle) -> Self {
        Self {
            value,
            type_,
            style,
        }
    }

    #[must_use]
    pub fn unknown(c: char) -> Self {
        Self {
            value: c.to_string(),
            type_: TType::Unknown,
            style: TStyle::Normal,
        }
    }

    #[must_use]
    pub fn paren(opened: bool, style: TStyle) -> Self {
        Self {
            value: if opened { "(" } else { ")" }.into(),
            type_: TType::Parenthesis,
            style,
        }
    }

    #[must_use]
    pub fn verse() -> Self {
        Self {
            value: "\n".into(),
            type_: TType::Verse,
            style: TStyle::Normal,
        }
    }

    #[must_use]
    pub fn whitespace(c: char) -> Self {
        Self {
            value: c.to_string(),
            type_: TType::Whitespace,
            style: TStyle::Normal,
        }
    }

    pub fn into_html(self) -> Html {
        let err = classes!("text-red-600", "dark:text-red-400");

        match self.type_ {
            TType::Unknown => html! { <span class={err}>{ "#" }</span> },
            _ => match self.style {
                TStyle::Normal => html! { <span>{ self.value }</span> },
                TStyle::Italic => html! { <i>{ self.value }</i> },
            },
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
