use implicit_clone::ImplicitClone;

#[derive(Clone, ImplicitClone, PartialEq, Eq)]
pub struct Token {
    pub token_type: TokenType,
    pub value: String,
}

impl Token {
    #[must_use]
    pub const fn new(token_type: TokenType, value: String) -> Self {
        Self { token_type, value }
    }
}

#[derive(Clone, ImplicitClone, Copy, PartialEq, Eq)]
pub enum TokenType {
    Word,
    Space,
    Number,
    Punctuation,
    Unknown,
}
