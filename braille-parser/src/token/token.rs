use crate::token::TValue;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub position: usize,
    pub value: TValue,
}

impl Token {
    #[must_use]
    pub const fn new(position: usize, value: TValue) -> Self {
        Self { position, value }
    }
}
