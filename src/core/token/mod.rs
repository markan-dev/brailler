use implicit_clone::ImplicitClone;
use implicit_clone::unsync::IString;
use strum::Display;

#[derive(Clone, ImplicitClone, PartialEq, Eq)]
pub struct Token {
    pub token_type: TokenType,
    pub value: IString,
}

impl Token {
    #[must_use]
    pub const fn new(token_type: TokenType, value: IString) -> Self {
        Self { token_type, value }
    }
}

#[derive(Clone, Display, ImplicitClone, Copy, PartialEq, Eq)]
pub enum TokenType {
    Word,
}
