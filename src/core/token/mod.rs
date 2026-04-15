use implicit_clone::ImplicitClone;
use implicit_clone::unsync::IString;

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

#[derive(Clone, ImplicitClone, Copy, PartialEq, Eq)]
pub enum TokenType {
    Word,
}

pub struct TokenTypeConfig {
    pub color: &'static str,
}

impl TokenType {
    const WORD: TokenTypeConfig = TokenTypeConfig { color: "#e5c07b" };

    pub const fn cfg(self) -> &'static TokenTypeConfig {
        match self {
            Self::Word => &Self::WORD,
        }
    }
}
